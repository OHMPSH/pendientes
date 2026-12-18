//! Cuentas de Gmail conectadas.

use rusqlite::params;

use super::Db;
use crate::error::Resultado;

#[derive(Debug, Clone)]
pub struct Cuenta {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub color: String,
}

impl Db {
    pub fn cuentas(&self) -> Resultado<Vec<Cuenta>> {
        let mut st = self
            .conn
            .prepare("SELECT id, nombre, correo, color FROM cuentas ORDER BY id")?;
        let filas = st.query_map([], |f| {
            Ok(Cuenta {
                id: f.get(0)?,
                nombre: f.get(1)?,
                correo: f.get(2)?,
                color: f.get(3)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Registra la cuenta si no existe (por correo) y devuelve su id.
    pub fn asegurar_cuenta(&self, nombre: &str, correo: &str, color: &str) -> Resultado<i64> {
        self.conn.execute(
            "INSERT OR IGNORE INTO cuentas (nombre, correo, color) VALUES (?1, ?2, ?3)",
            params![nombre, correo, color],
        )?;
        Ok(self
            .conn
            .query_row("SELECT id FROM cuentas WHERE correo = ?1", [correo], |f| {
                f.get(0)
            })?)
    }
}
