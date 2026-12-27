//! Junta en la base de la Raspberry lo que el usuario hizo en la laptop mientras no había
//! conexión. Los números de fila de las dos pudieron separarse, así que cada fila se busca por
//! lo que la identifica (el correo de Gmail, la clave de la vacante, el título…).

use std::collections::HashMap;

use rusqlite::types::Value as Sql;
use rusqlite::{OptionalExtension, params_from_iter};
use serde_json::Value;

use super::Db;
use super::copia::{Cambio, a_sql};
use crate::error::{Error, Resultado};

/// Columnas que dicen que dos filas son la misma cosa.
fn identidad(tabla: &str) -> &'static [&'static str] {
    match tabla {
        "eventos_correo" => &["gmail_id"],
        "vacantes" | "meta" => &["clave"],
        "cuentas" => &["correo"],
        "calendarios" => &["cuenta_id", "google_id"],
        "habito_hechos" => &["habito_id", "dia"],
        "pendientes" => &["titulo", "evento_id"],
        "deseos" | "habitos" => &["nombre", "creado_en"],
        "apartados" | "suscripciones" | "deudas" => &["nombre"],
        "movimientos" => &["dia", "concepto", "monto"],
        "historial_vacante" => &["vacante_id", "estado_nuevo", "fecha"],
        "cambios_excel" => &["vacante_id", "estado", "nota"],
        _ => &["id"],
    }
}

/// Tablas donde no caben dos filas con la misma identidad: agregar es actualizar.
fn unica(tabla: &str) -> bool {
    matches!(
        tabla,
        "eventos_correo"
            | "vacantes"
            | "meta"
            | "cuentas"
            | "calendarios"
            | "habito_hechos"
            | "presupuesto"
    )
}

/// Lo que se puede anotar igual en el teléfono y en la laptop sin querer dos. Los movimientos no:
/// dos gastos iguales el mismo día pueden ser de verdad.
fn sin_gemelas(tabla: &str) -> bool {
    matches!(
        tabla,
        "pendientes" | "deseos" | "habitos" | "apartados" | "suscripciones" | "deudas"
    )
}

/// Filas con los mismos datos, sin contar su número ni cuándo se crearon.
fn iguales(db: &Db, tabla: &str, cols: &[String], v: &[Value]) -> Resultado<Vec<i64>> {
    let (mut donde, mut valores) = (Vec::new(), Vec::new());
    for (c, x) in cols.iter().zip(v) {
        if !matches!(c.as_str(), "id" | "creado_en") {
            donde.push(format!("\"{c}\" IS ?"));
            valores.push(a_sql(x));
        }
    }
    let mut st = db.conn.prepare(&format!(
        "SELECT rowid FROM \"{tabla}\" WHERE {} ORDER BY rowid DESC",
        donde.join(" AND ")
    ))?;
    let f = st.query_map(params_from_iter(valores), |f| f.get(0))?;
    Ok(f.collect::<Result<_, _>>()?)
}

struct Junta<'a> {
    laptop: &'a Db,
    base: &'a Db,
    /// (tabla, fila en la laptop) → fila en la Raspberry.
    filas: HashMap<(String, i64), i64>,
}

fn columnas(db: &Db, tabla: &str) -> Resultado<Vec<String>> {
    let st = db.conn.prepare(&format!("SELECT * FROM \"{tabla}\""))?;
    Ok(st.column_names().map(Into::into).collect())
}

/// Columna → tabla a la que apunta.
fn referencias(db: &Db, tabla: &str) -> Resultado<HashMap<String, String>> {
    let mut st = db
        .conn
        .prepare("SELECT \"from\", \"table\" FROM pragma_foreign_key_list(?1)")?;
    let r = st.query_map([tabla], |f| Ok((f.get(0)?, f.get(1)?)))?;
    Ok(r.collect::<Result<_, _>>()?)
}

impl Junta<'_> {
    /// Los valores con sus referencias cambiadas a las filas de la Raspberry. Una referencia que
    /// allá no existe queda vacía.
    fn traducir(&mut self, tabla: &str, cols: &[String], v: &[Value]) -> Resultado<Vec<Value>> {
        let refs = referencias(self.base, tabla)?;
        let mut salida = v.to_vec();
        for (col, valor) in cols.iter().zip(&mut salida) {
            if let (Some(otra), Some(id)) = (refs.get(col), valor.as_i64()) {
                *valor = self.fila_de(otra, id)?.map_or(Value::Null, Into::into);
            }
        }
        Ok(salida)
    }

    /// Fila de la Raspberry que corresponde a una de la laptop.
    fn fila_de(&mut self, tabla: &str, id: i64) -> Resultado<Option<i64>> {
        if let Some(f) = self.filas.get(&(tabla.to_string(), id)) {
            return Ok(Some(*f));
        }
        let Some(v) = super::copia::fila(self.laptop, tabla, id)? else {
            return Ok(None);
        };
        self.buscar(tabla, id, &v)
    }

    /// La busca por su identidad; si hay varias iguales, prefiere la del mismo número.
    fn buscar(&mut self, tabla: &str, id: i64, v: &[Value]) -> Resultado<Option<i64>> {
        let clave = (tabla.to_string(), id);
        if let Some(f) = self.filas.get(&clave) {
            return Ok(Some(*f));
        }
        let cols = columnas(self.base, tabla)?;
        let v = self.traducir(tabla, &cols, v)?;
        let mut donde = Vec::new();
        let mut valores: Vec<Sql> = Vec::new();
        for c in identidad(tabla) {
            let i = cols
                .iter()
                .position(|x| x == c)
                .ok_or_else(|| Error::Raspberry(format!("falta la columna {c} en {tabla}")))?;
            donde.push(format!("\"{c}\" IS ?"));
            valores.push(a_sql(&v[i]));
        }
        valores.push(Sql::Integer(id));
        let sql = format!(
            "SELECT rowid FROM \"{tabla}\" WHERE {} ORDER BY rowid <> ? LIMIT 1",
            donde.join(" AND ")
        );
        let hallada: Option<i64> = self
            .base
            .conn
            .query_row(&sql, params_from_iter(valores), |f| f.get(0))
            .optional()?;
        if let Some(f) = hallada {
            self.filas.insert(clave, f);
        }
        Ok(hallada)
    }

    /// La misma cosa ya anotada en la Raspberry mientras no había conexión. Si la laptop tiene otras
    /// iguales, esas ya estaban o son a propósito: tiene que haber más allá que aquí.
    fn gemela(&mut self, tabla: &str, id: i64, v: &[Value]) -> Resultado<bool> {
        if !sin_gemelas(tabla) {
            return Ok(false);
        }
        let cols = columnas(self.base, tabla)?;
        let alla = iguales(self.base, tabla, &cols, &self.traducir(tabla, &cols, v)?)?;
        let otras = iguales(self.laptop, tabla, &cols, v)?
            .into_iter()
            .filter(|f| *f != id)
            .count();
        if alla.len() <= otras {
            return Ok(false);
        }
        let usadas: Vec<i64> = self
            .filas
            .iter()
            .filter(|((t, _), _)| t == tabla)
            .map(|(_, f)| *f)
            .collect();
        let Some(f) = alla.into_iter().find(|f| !usadas.contains(f)) else {
            return Ok(false);
        };
        self.filas.insert((tabla.to_string(), id), f);
        Ok(true)
    }

    fn agregar(&mut self, tabla: &str, fila: i64, v: &[Value]) -> Resultado<()> {
        let cols = columnas(self.base, tabla)?;
        let v = self.traducir(tabla, &cols, v)?;
        let (mut nombres, mut valores) = (Vec::new(), Vec::new());
        for (c, x) in cols.iter().zip(&v) {
            // El número lo pone la Raspberry.
            if c != "id" || tabla == "presupuesto" {
                nombres.push(format!("\"{c}\""));
                valores.push(a_sql(x));
            }
        }
        let sql = format!(
            "INSERT INTO \"{tabla}\" ({}) VALUES ({})",
            nombres.join(", "),
            vec!["?"; nombres.len()].join(", ")
        );
        self.base.conn.execute(&sql, params_from_iter(valores))?;
        let nueva = self.base.conn.last_insert_rowid();
        self.filas.insert((tabla.to_string(), fila), nueva);
        Ok(())
    }

    /// Cambia solo las columnas que el usuario tocó: lo demás pudo avanzar en la Raspberry.
    fn actualizar(
        &mut self,
        tabla: &str,
        aqui: i64,
        antes: Option<&[Value]>,
        v: &[Value],
    ) -> Resultado<()> {
        let cols = columnas(self.base, tabla)?;
        let nuevos = self.traducir(tabla, &cols, v)?;
        let (mut pares, mut valores) = (Vec::new(), Vec::new());
        for (i, c) in cols.iter().enumerate() {
            if c != "id" && antes.is_none_or(|a| a[i] != v[i]) {
                pares.push(format!("\"{c}\" = ?"));
                valores.push(a_sql(&nuevos[i]));
            }
        }
        if pares.is_empty() {
            return Ok(());
        }
        valores.push(Sql::Integer(aqui));
        let sql = format!(
            "UPDATE \"{tabla}\" SET {} WHERE rowid = ?",
            pares.join(", ")
        );
        self.base.conn.execute(&sql, params_from_iter(valores))?;
        Ok(())
    }

    /// Devuelve false si no hubo dónde ponerlo.
    fn uno(&mut self, c: &Cambio) -> Resultado<bool> {
        let t = c.tabla.as_str();
        match (&c.antes, &c.despues) {
            (None, Some(v)) => {
                let igual = if unica(t) {
                    self.buscar(t, c.fila, v)?
                } else {
                    None
                };
                match igual {
                    Some(f) => self.actualizar(t, f, None, v)?,
                    None if self.gemela(t, c.fila, v)? => {}
                    None => self.agregar(t, c.fila, v)?,
                }
            }
            (Some(antes), Some(v)) => match self.buscar(t, c.fila, antes)? {
                Some(f) => self.actualizar(t, f, Some(antes), v)?,
                // Un correo o una vacante solo los crea quien los lee.
                None if matches!(t, "eventos_correo" | "vacantes" | "cuentas" | "calendarios") => {
                    return Ok(false);
                }
                None => self.agregar(t, c.fila, v)?,
            },
            (Some(antes), None) => {
                if let Some(f) = self.buscar(t, c.fila, antes)? {
                    let sql = format!("DELETE FROM \"{t}\" WHERE rowid = ?1");
                    self.base.conn.execute(&sql, [f])?;
                }
            }
            (None, None) => {}
        }
        Ok(true)
    }
}

/// Qué es una fila, para decírselo al usuario.
fn nombre(db: &Db, c: &Cambio) -> String {
    let v = c.antes.as_ref().or(c.despues.as_ref());
    let cols = columnas(db, &c.tabla).unwrap_or_default();
    let texto = ["asunto", "puesto", "titulo", "nombre", "concepto"]
        .iter()
        .find_map(|n| {
            let i = cols.iter().position(|x| x == n)?;
            v?.get(i)?.as_str().map(str::to_string)
        });
    texto.unwrap_or_else(|| c.tabla.replace('_', " "))
}

impl Db {
    /// Aplica aquí los cambios hechos en `laptop`. Devuelve los que no se pudieron juntar.
    pub fn juntar(&self, laptop: &Db, cambios: &[Cambio]) -> Resultado<Vec<String>> {
        let mut junta = Junta {
            laptop,
            base: self,
            filas: HashMap::new(),
        };
        let mut fuera = Vec::new();
        for c in cambios {
            let bien = match junta.uno(c) {
                Ok(b) => b,
                Err(Error::Db(e))
                    if e.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) =>
                {
                    false
                }
                Err(e) => return Err(e),
            };
            if !bien {
                fuera.push(nombre(self, c));
            }
        }
        fuera.dedup();
        Ok(fuera)
    }
}
