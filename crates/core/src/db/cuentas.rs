//! Cuentas de Gmail conectadas.

use rusqlite::params;

use super::Db;
use crate::error::{Error, Resultado};

/// Colores de las cuentas en orden de alta; la de trabajo siempre usa el primero.
pub const COLORES_CUENTA: [&str; 5] = ["#b7a6d9", "#c9a9b4", "#9fb4c7", "#d8c3a5", "#8fa9c9"];

#[derive(Debug, Clone)]
pub struct Cuenta {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub color: String,
    /// false si se quitó: ya no se revisa, pero sus correos se quedan.
    pub activa: bool,
}

impl Db {
    pub fn cuentas(&self) -> Resultado<Vec<Cuenta>> {
        self.leer_cuentas("SELECT id, nombre, correo, color, activa FROM cuentas ORDER BY id")
    }

    /// Cuentas que se revisan en cada corrida.
    pub fn cuentas_activas(&self) -> Resultado<Vec<Cuenta>> {
        self.leer_cuentas(
            "SELECT id, nombre, correo, color, activa FROM cuentas WHERE activa = 1 ORDER BY id",
        )
    }

    fn leer_cuentas(&self, sql: &str) -> Resultado<Vec<Cuenta>> {
        let mut st = self.conn.prepare(sql)?;
        let filas = st.query_map([], |f| {
            Ok(Cuenta {
                id: f.get(0)?,
                nombre: f.get(1)?,
                correo: f.get(2)?,
                color: f.get(3)?,
                activa: f.get(4)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Registra la cuenta si no existe (por correo) y devuelve su id. Si ya existía la
    /// reactiva y conserva su nombre.
    pub fn asegurar_cuenta(&self, nombre: &str, correo: &str, color: &str) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO cuentas (nombre, correo, color) VALUES (?1, ?2, ?3)
             ON CONFLICT(correo) DO UPDATE SET activa = 1",
            params![nombre, correo, color],
        )?;
        Ok(self
            .conn
            .query_row("SELECT id FROM cuentas WHERE correo = ?1", [correo], |f| {
                f.get(0)
            })?)
    }

    pub fn renombrar_cuenta(&self, correo: &str, nombre: &str) -> Resultado<()> {
        self.cambiar_cuenta(
            "UPDATE cuentas SET nombre = ?2 WHERE correo = ?1",
            correo,
            nombre,
        )
    }

    /// Deja de revisar la cuenta; sus correos guardados se quedan.
    pub fn quitar_cuenta(&self, correo: &str) -> Resultado<()> {
        self.cambiar_cuenta(
            "UPDATE cuentas SET activa = 0 WHERE correo = ?1",
            correo,
            "",
        )
    }

    fn cambiar_cuenta(&self, sql: &str, correo: &str, valor: &str) -> Resultado<()> {
        // La consulta de quitar no usa ?2; rusqlite exige que cada parámetro aparezca.
        let n = if sql.contains("?2") {
            self.conn.execute(sql, params![correo, valor])?
        } else {
            self.conn.execute(sql, params![correo])?
        };
        if n == 0 {
            return Err(Error::NoExiste(format!("la cuenta {correo}")));
        }
        Ok(())
    }

    /// "Personal", "Personal 2", "Personal 3"… según cuántas haya ya.
    pub fn siguiente_nombre_personal(&self) -> Resultado<String> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM cuentas WHERE nombre LIKE 'Personal%'",
            [],
            |f| f.get(0),
        )?;
        Ok(if n == 0 {
            "Personal".into()
        } else {
            format!("Personal {}", n + 1)
        })
    }
}
