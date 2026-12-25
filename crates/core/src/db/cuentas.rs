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
    /// Lugar entre las sesiones de Google del navegador (0 = la primera); sin él, se pregunta.
    pub posicion: Option<i64>,
}

impl Db {
    pub fn cuentas(&self) -> Resultado<Vec<Cuenta>> {
        self.leer_cuentas(
            "SELECT id, nombre, correo, color, activa, posicion FROM cuentas ORDER BY id",
        )
    }

    /// Cuentas que se revisan en cada corrida.
    pub fn cuentas_activas(&self) -> Resultado<Vec<Cuenta>> {
        self.leer_cuentas(
            "SELECT id, nombre, correo, color, activa, posicion FROM cuentas
             WHERE activa = 1 ORDER BY id",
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
                posicion: f.get(5)?,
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

    /// En qué lugar está la cuenta en el navegador, para abrir sus correos sin el selector.
    pub fn fijar_posicion_gmail(&self, correo: &str, posicion: Option<i64>) -> Resultado<()> {
        // Google admite hasta 10 sesiones a la vez.
        if let Some(p) = posicion.filter(|p| !(0..10).contains(p)) {
            return Err(Error::NoExiste(format!("la posición {p}")));
        }
        let n = self.conn.execute(
            "UPDATE cuentas SET posicion = ?2 WHERE correo = ?1",
            params![correo, posicion],
        )?;
        if n == 0 {
            return Err(Error::NoExiste(format!("la cuenta {correo}")));
        }
        Ok(())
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

    /// ¿La última vez que se intentó, Google rechazó la sesión de esta cuenta?
    pub fn sin_sesion(&self, correo: &str) -> Resultado<bool> {
        Ok(self.meta_leer(&clave_sin_sesion(correo))?.as_deref() == Some("1"))
    }

    /// Marca o limpia la sesión caducada (la app muestra "Sin sesión" mientras esté).
    pub fn marcar_sin_sesion(&self, correo: &str, caducada: bool) -> Resultado<()> {
        self.meta_escribir(&clave_sin_sesion(correo), if caducada { "1" } else { "0" })
    }

    /// Copia las cuentas de otra base (p. ej. al reprocesar), con nombre, color y estado.
    pub fn copiar_cuentas(&self, cuentas: &[Cuenta]) -> Resultado<()> {
        for c in cuentas {
            self.conn.execute(
                "INSERT INTO cuentas (nombre, correo, color, activa, posicion) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(correo) DO UPDATE
                    SET nombre = ?1, color = ?3, activa = ?4, posicion = ?5",
                params![c.nombre, c.correo, c.color, c.activa, c.posicion],
            )?;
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

fn clave_sin_sesion(correo: &str) -> String {
    format!("sin_sesion:{correo}")
}
