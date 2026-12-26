//! Copias completas de la base y diferencias entre dos copias. Con esto la laptop trabaja sobre
//! una copia y le manda a la Raspberry solo lo que cambió.

use std::collections::BTreeMap;

use rusqlite::backup::Backup;
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, TransactionBehavior, params_from_iter};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Db, MIGRACIONES};
use crate::error::{Error, Resultado};

/// Ajustes de cada computadora: no viajan y se conservan al recibir otra copia.
const LOCALES: [&str; 11] = [
    "app.ultima_apertura",
    "app.arranque",
    "app.respaldo_laptop",
    "excel_visto",
    "resumen_avisado",
    "trabajo_sola",
    BITACORA,
    "accesos_por_mandar",
    "avisos_en_pantalla",
    "sin_juntar",
    "resumen_en_pantalla",
];
/// Lo que el usuario hizo en la laptop mientras no había Raspberry.
pub const BITACORA: &str = "cambios_laptop";

/// Una fila que cambió: cómo estaba (None si es nueva) y cómo queda (None si se borró).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cambio {
    pub tabla: String,
    pub fila: i64,
    pub antes: Option<Vec<Value>>,
    pub despues: Option<Vec<Value>>,
}

type Filas = BTreeMap<i64, Vec<Value>>;

fn tablas(c: &Connection) -> Resultado<Vec<String>> {
    let mut st = c.prepare(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
    )?;
    let t = st.query_map([], |f| f.get(0))?;
    Ok(t.collect::<Result<_, _>>()?)
}

fn a_json(v: Sql) -> Resultado<Value> {
    Ok(match v {
        Sql::Null => Value::Null,
        Sql::Integer(n) => n.into(),
        Sql::Real(x) => x.into(),
        Sql::Text(t) => t.into(),
        Sql::Blob(_) => {
            return Err(Error::Raspberry(
                "la base tiene un dato que no se copia".into(),
            ));
        }
    })
}

pub(super) fn a_sql(v: &Value) -> Sql {
    match v {
        Value::Null => Sql::Null,
        Value::String(t) => Sql::Text(t.clone()),
        v => match v.as_i64() {
            Some(n) => Sql::Integer(n),
            None => Sql::Real(v.as_f64().unwrap_or_default()),
        },
    }
}

/// Filas de una tabla por su rowid; `solo` lee una nada más.
fn filas(c: &Connection, tabla: &str, solo: Option<i64>) -> Resultado<Filas> {
    let mut st = c.prepare_cached(&format!(
        "SELECT rowid, * FROM \"{tabla}\" WHERE ?1 IS NULL OR rowid = ?1"
    ))?;
    let n = st.column_count();
    let mut r = st.query([solo])?;
    let mut salida = Filas::new();
    while let Some(f) = r.next()? {
        let mut valores = Vec::with_capacity(n - 1);
        for i in 1..n {
            valores.push(a_json(f.get(i)?)?);
        }
        if tabla == "meta" && LOCALES.iter().any(|l| valores[0] == *l) {
            continue;
        }
        salida.insert(f.get(0)?, valores);
    }
    Ok(salida)
}

fn referencias_rotas(c: &Connection) -> Resultado<usize> {
    let mut st = c.prepare("PRAGMA foreign_key_check")?;
    let mut r = st.query([])?;
    let mut n = 0;
    while r.next()?.is_some() {
        n += 1;
    }
    Ok(n)
}

impl Db {
    /// La base entera, tal como está guardada.
    pub fn a_bytes(&self) -> Resultado<Vec<u8>> {
        // `serialize` pide la conexión en exclusiva: se saca de una copia en memoria.
        let mut copia = self.clon()?;
        Ok(copia.conn.serialize("main")?.to_vec())
    }

    /// Una base en memoria a partir de `a_bytes`, sin migrarla.
    pub fn de_bytes(bytes: &[u8]) -> Resultado<Db> {
        let mut conn = Connection::open_in_memory()?;
        conn.deserialize_read_exact("main", bytes, bytes.len(), false)?;
        let db = Db { conn };
        if db.version()? as usize != MIGRACIONES.len() {
            return Err(Error::Raspberry(
                "tiene otra versión de Pendientes; actualiza las dos".into(),
            ));
        }
        Ok(db)
    }

    /// Copia en memoria.
    pub fn clon(&self) -> Resultado<Db> {
        let mut conn = Connection::open_in_memory()?;
        Backup::new(&self.conn, &mut conn)?.step(-1)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        Ok(Db { conn })
    }

    /// Cambia todo el contenido por el de `otra`, menos los ajustes de esta computadora.
    pub fn reemplazar(&mut self, otra: &Db) -> Resultado<()> {
        let nueva = otra.clon()?;
        for clave in LOCALES {
            match self.meta_leer(clave)? {
                Some(v) => nueva.meta_escribir(clave, &v)?,
                None => {
                    nueva
                        .conn
                        .execute("DELETE FROM meta WHERE clave = ?1", [clave])?;
                }
            }
        }
        let espera = std::time::Duration::from_millis(50);
        Backup::new(&nueva.conn, &mut self.conn)?.run_to_completion(1_000, espera, None)?;
        // Que lo recién copiado se lea desde el principio.
        nueva.conn.flush_prepared_statement_cache();
        Ok(())
    }

    /// Qué cambió de `self` a `nueva`.
    pub fn diferencias(&self, nueva: &Db) -> Resultado<Vec<Cambio>> {
        let mut cambios = Vec::new();
        for tabla in tablas(&self.conn)? {
            let mut antes = filas(&self.conn, &tabla, None)?;
            for (fila, despues) in filas(&nueva.conn, &tabla, None)? {
                let previa = antes.remove(&fila);
                if previa.as_ref() != Some(&despues) {
                    cambios.push(Cambio {
                        tabla: tabla.clone(),
                        fila,
                        antes: previa,
                        despues: Some(despues),
                    });
                }
            }
            cambios.extend(antes.into_iter().map(|(fila, v)| Cambio {
                tabla: tabla.clone(),
                fila,
                antes: Some(v),
                despues: None,
            }));
        }
        Ok(cambios)
    }

    /// Aplica los cambios, todos o ninguno. Devuelve false, sin tocar nada, si alguna de esas
    /// filas ya no está como se esperaba.
    pub fn aplicar_cambios(&mut self, cambios: &[Cambio]) -> Resultado<bool> {
        self.aplicar_y_anotar(cambios, None)
    }

    /// Igual, y en la misma transacción deja escrita la bitácora.
    pub fn aplicar_y_anotar(
        &mut self,
        cambios: &[Cambio],
        bitacora: Option<&str>,
    ) -> Resultado<bool> {
        // Los borrados en cascada ya vienen en la lista; las referencias se revisan al final.
        self.conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
        let r = aplicar(&mut self.conn, cambios, bitacora);
        self.conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        r
    }
}

fn aplicar(conn: &mut Connection, cambios: &[Cambio], bitacora: Option<&str>) -> Resultado<bool> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let conocidas = tablas(&tx)?;
    let rotas = referencias_rotas(&tx)?;
    for c in cambios {
        if !conocidas.contains(&c.tabla) {
            return Err(Error::Raspberry("ese cambio no se entiende".into()));
        }
        let actual = filas(&tx, &c.tabla, Some(c.fila))?.remove(&c.fila);
        if actual != c.antes {
            return Ok(false);
        }
    }
    // Primero lo que se borra, para dejar libres los valores únicos.
    for c in cambios.iter().filter(|c| c.antes.is_some()) {
        if c.despues.is_none() {
            let sql = format!("DELETE FROM \"{}\" WHERE rowid = ?1", c.tabla);
            tx.execute(&sql, [c.fila])?;
        }
    }
    for c in cambios {
        let Some(valores) = &c.despues else { continue };
        let columnas: Vec<String> = {
            let st = tx.prepare_cached(&format!("SELECT * FROM \"{}\"", c.tabla))?;
            st.column_names().map(|n| format!("\"{n}\"")).collect()
        };
        if columnas.len() != valores.len() {
            return Err(Error::Raspberry("ese cambio no se entiende".into()));
        }
        let sql = if c.antes.is_some() {
            let pares: Vec<String> = columnas.iter().map(|n| format!("{n} = ?")).collect();
            format!(
                "UPDATE \"{}\" SET {} WHERE rowid = {}",
                c.tabla,
                pares.join(", "),
                c.fila
            )
        } else if columnas[0] == "\"id\"" {
            format!(
                "INSERT INTO \"{}\" ({}) VALUES ({})",
                c.tabla,
                columnas.join(", "),
                vec!["?"; columnas.len()].join(", ")
            )
        } else {
            // Sin columna id, el número de fila se fija aparte para que las copias coincidan.
            format!(
                "INSERT INTO \"{}\" (rowid, {}) VALUES ({}, {})",
                c.tabla,
                columnas.join(", "),
                c.fila,
                vec!["?"; columnas.len()].join(", ")
            )
        };
        match tx.execute(&sql, params_from_iter(valores.iter().map(a_sql))) {
            Ok(_) => {}
            // Un valor único que ya usó otra fila.
            Err(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) => {
                return Ok(false);
            }
            Err(e) => return Err(e.into()),
        }
    }
    if referencias_rotas(&tx)? > rotas {
        return Ok(false);
    }
    if let Some(texto) = bitacora {
        tx.execute(
            "INSERT INTO meta (clave, valor) VALUES (?1, ?2)
             ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
            [BITACORA, texto],
        )?;
    }
    tx.commit()?;
    Ok(true)
}

/// Una fila por su número.
pub(super) fn fila(db: &Db, tabla: &str, id: i64) -> Resultado<Option<Vec<Value>>> {
    Ok(filas(&db.conn, tabla, Some(id))?.remove(&id))
}
