//! Qué teléfonos pueden entrar. Va en su propio archivo (`telefono.db`), fuera de la base que se
//! copia a la laptop. De cada teléfono solo se guarda la huella de su llave, nunca la llave.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use crate::avisos::push::{self, Canal, Destino};
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

/// Cuánto sirve un código y cuántas veces se puede fallar antes de que se anule.
pub const MINUTOS: i64 = 10;
const INTENTOS: i64 = 5;
/// Cada cuánto se anota que un teléfono entró, para no escribir en la tarjeta en cada visita.
const ANOTAR_CADA: i64 = 3600;
/// Los cambios ya recibidos se recuerdan 60 días.
const RECORDAR: i64 = 60 * 86_400;
/// Teléfonos a los que se avisa: los que entraron más recientemente. Así la copia de la laptop cabe
/// en el Credential Manager.
const CON_AVISOS: i64 = 2;

pub struct Accesos {
    conn: Connection,
}

/// Un teléfono vinculado.
#[derive(Debug, Clone, PartialEq)]
pub struct Telefono {
    pub id: i64,
    pub nombre: String,
    pub vinculado: String,
    pub visto: String,
}

fn azar<const N: usize>() -> Resultado<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| Error::Secretos(e.to_string()))?;
    Ok(b)
}

pub(super) fn hexa(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn huella(llave: &str) -> String {
    hexa(&Sha256::digest(llave.as_bytes()))
}

/// Compara sin detenerse en la primera diferencia, para no dar pistas con el tiempo.
fn iguales(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (a, b)| x | (a ^ b)) == 0
}

impl Accesos {
    pub fn abrir(ruta: &Path) -> Resultado<Accesos> {
        if let Some(carpeta) = ruta.parent() {
            std::fs::create_dir_all(carpeta).map_err(|e| Error::archivo(carpeta, e))?;
        }
        let conn = Connection::open(ruta)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| Error::archivo(ruta, e))?;
        }
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS codigo (codigo TEXT NOT NULL, vence INTEGER NOT NULL,
                                                intentos INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS telefonos (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL,
                 huella TEXT NOT NULL UNIQUE, vinculado INTEGER NOT NULL, visto INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS recibidos (id TEXT PRIMARY KEY, cuando INTEGER NOT NULL)
                 WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS avisos (telefono INTEGER PRIMARY KEY,
                 direccion TEXT NOT NULL, llave TEXT NOT NULL, secreto TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS firma_avisos (id INTEGER PRIMARY KEY CHECK (id = 1),
                 clave TEXT NOT NULL);",
        )?;
        Ok(Accesos { conn })
    }

    /// Un código nuevo de 8 números; anula el anterior.
    pub fn nuevo_codigo(&self, ahora: i64) -> Resultado<String> {
        let codigo = format!("{:08}", u64::from_le_bytes(azar()?) % 100_000_000);
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM codigo", [])?;
        tx.execute(
            "INSERT INTO codigo VALUES (?1, ?2, 0)",
            params![codigo, ahora + MINUTOS * 60],
        )?;
        tx.commit()?;
        Ok(codigo)
    }

    /// Cambia un código por la llave del teléfono. `None` si no es, ya venció o se agotó.
    pub fn vincular(&self, codigo: &str, nombre: &str, ahora: i64) -> Resultado<Option<String>> {
        let tx = Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
        let vigente: Option<String> = tx
            .query_row(
                "SELECT codigo FROM codigo WHERE vence > ?1 AND intentos < ?2",
                params![ahora, INTENTOS],
                |f| f.get(0),
            )
            .optional()?;
        let Some(bueno) = vigente else {
            return Ok(None);
        };
        if !iguales(&bueno, codigo) {
            tx.execute("UPDATE codigo SET intentos = intentos + 1", [])?;
            tx.commit()?;
            return Ok(None);
        }
        let llave = hexa(&azar::<32>()?);
        tx.execute("DELETE FROM codigo", [])?;
        tx.execute(
            "INSERT INTO telefonos (nombre, huella, vinculado, visto) VALUES (?1, ?2, ?3, ?3)",
            params![nombre, huella(&llave), ahora],
        )?;
        tx.commit()?;
        Ok(Some(llave))
    }

    /// ¿Esa llave es de un teléfono vinculado?
    pub fn validar(&self, llave: &str, ahora: i64) -> Resultado<bool> {
        let fila: Option<(i64, i64)> = self
            .conn
            .query_row(
                "SELECT id, visto FROM telefonos WHERE huella = ?1",
                [huella(llave)],
                |f| Ok((f.get(0)?, f.get(1)?)),
            )
            .optional()?;
        let Some((id, visto)) = fila else {
            return Ok(false);
        };
        if ahora - visto > ANOTAR_CADA {
            self.conn.execute(
                "UPDATE telefonos SET visto = ?2 WHERE id = ?1",
                params![id, ahora],
            )?;
        }
        Ok(true)
    }

    pub fn telefonos(&self) -> Resultado<Vec<Telefono>> {
        let mut st = self
            .conn
            .prepare("SELECT id, nombre, vinculado, visto FROM telefonos ORDER BY id")?;
        let filas = st.query_map([], |f| {
            Ok(Telefono {
                id: f.get(0)?,
                nombre: f.get(1)?,
                vinculado: iso(f.get(2)?),
                visto: iso(f.get(3)?),
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Quita un teléfono, o todos. Su llave deja de servir en ese momento.
    pub fn desvincular(&self, id: Option<i64>) -> Resultado<usize> {
        self.conn.execute("DELETE FROM codigo", [])?;
        self.conn.execute(
            "DELETE FROM avisos WHERE ?1 IS NULL OR telefono = ?1",
            params![id],
        )?;
        Ok(self.conn.execute(
            "DELETE FROM telefonos WHERE ?1 IS NULL OR id = ?1",
            params![id],
        )?)
    }

    /// Clave con la que se firman los avisos. Se crea la primera vez.
    fn firma(&self) -> Resultado<String> {
        let leer = || {
            self.conn
                .query_row("SELECT clave FROM firma_avisos", [], |f| f.get(0))
                .optional()
        };
        if let Some(c) = leer()? {
            return Ok(c);
        }
        // Si otra visita la creó al mismo tiempo, vale la suya.
        self.conn.execute(
            "INSERT OR IGNORE INTO firma_avisos VALUES (1, ?1)",
            [push::nueva_firma()?],
        )?;
        leer()?.ok_or_else(|| Error::Secretos("no se guardó la clave de avisos".into()))
    }

    /// Para la página: la clave pública y la dirección con la que este teléfono recibe avisos.
    pub(super) fn avisos_de(&self, llave: &str) -> Resultado<(String, String)> {
        let activo: Option<String> = self
            .conn
            .query_row(
                "SELECT direccion FROM avisos JOIN telefonos ON id = telefono WHERE huella = ?1",
                [huella(llave)],
                |f| f.get(0),
            )
            .optional()?;
        Ok((push::publica(&self.firma()?)?, activo.unwrap_or_default()))
    }

    /// Activa los avisos de un teléfono, o los quita con `None`.
    pub(super) fn guardar_avisos(&self, llave: &str, d: Option<&Destino>) -> Resultado<()> {
        let de = huella(llave);
        match d {
            Some(d) => self.conn.execute(
                "INSERT OR REPLACE INTO avisos
                 SELECT id, ?2, ?3, ?4 FROM telefonos WHERE huella = ?1",
                params![de, d.direccion, d.llave, d.secreto],
            )?,
            None => self.conn.execute(
                "DELETE FROM avisos WHERE telefono IN (SELECT id FROM telefonos WHERE huella = ?1)",
                [de],
            )?,
        };
        Ok(())
    }

    /// Lo necesario para avisar a los teléfonos. Lleva una clave secreta.
    pub fn canal(&self) -> Resultado<Canal> {
        let mut st = self.conn.prepare(
            "SELECT direccion, llave, secreto FROM avisos JOIN telefonos ON id = telefono
             ORDER BY visto DESC, id DESC LIMIT ?1",
        )?;
        let filas = st.query_map([CON_AVISOS], |f| {
            Ok(Destino {
                direccion: f.get(0)?,
                llave: f.get(1)?,
                secreto: f.get(2)?,
            })
        })?;
        Ok(Canal {
            firma: self.firma()?,
            destinos: filas.collect::<Result<_, _>>()?,
        })
    }

    /// Esa dirección ya no existe para el servicio de avisos.
    pub fn quitar_destino(&self, direccion: &str) -> Resultado<()> {
        self.conn
            .execute("DELETE FROM avisos WHERE direccion = ?1", [direccion])?;
        Ok(())
    }

    /// Un cambio puede llegar dos veces si se perdió la respuesta.
    pub(super) fn recibido(&self, id: &str) -> Resultado<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM recibidos WHERE id = ?1)",
            [id],
            |f| f.get(0),
        )?)
    }

    pub(super) fn anotar(&self, id: &str, ahora: i64) -> Resultado<()> {
        self.conn.execute(
            "DELETE FROM recibidos WHERE cuando < ?1",
            [ahora - RECORDAR],
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO recibidos VALUES (?1, ?2)",
            params![id, ahora],
        )?;
        Ok(())
    }
}
