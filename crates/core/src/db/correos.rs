//! Correo para la app: lista de correos procesados con su categoría y lo extraído.

use rusqlite::params;

use super::Db;
use crate::error::{Error, Resultado};

#[derive(Debug, Clone)]
pub struct Correo {
    pub id: i64,
    pub cuenta_id: Option<i64>,
    /// pago | paquete | cita | seguridad | postulacion
    pub categoria: String,
    pub remitente: String,
    pub asunto: String,
    /// Fecha ISO del correo.
    pub fecha: String,
    pub extracto: String,
    /// JSON `[{"etiqueta": "...", "valor": "..."}]`.
    pub datos: String,
    pub limite: Option<String>,
    pub importante: bool,
    pub leido: bool,
    pub atendido: bool,
    /// Ya se convirtió en un pendiente.
    pub con_pendiente: bool,
}

/// Resultados que no se muestran en Correo (no coincidió ninguna regla o se ignoró).
const OCULTOS: &str = "('sin_regla', 'ignorado')";

impl Db {
    /// Correos para el módulo Correo, del más reciente al más antiguo.
    pub fn correos(&self) -> Resultado<Vec<Correo>> {
        let sql = format!(
            "SELECT id, cuenta_id, categoria, remitente, asunto, fecha, extracto, datos, limite,
                    importante, leido, atendido,
                    EXISTS (SELECT 1 FROM pendientes p WHERE p.evento_id = eventos_correo.id)
             FROM eventos_correo WHERE resultado NOT IN {OCULTOS}
             ORDER BY fecha DESC, id DESC"
        );
        let mut st = self.conn.prepare(&sql)?;
        let filas = st.query_map([], |f| {
            Ok(Correo {
                id: f.get(0)?,
                cuenta_id: f.get(1)?,
                categoria: f.get(2)?,
                remitente: f.get(3)?,
                asunto: f.get(4)?,
                fecha: f.get(5)?,
                extracto: f.get(6)?,
                datos: f.get(7)?,
                limite: f.get(8)?,
                importante: f.get(9)?,
                leido: f.get(10)?,
                atendido: f.get(11)?,
                con_pendiente: f.get(12)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    fn cambiar_correo(&self, sql: &str, id: i64, valor: impl rusqlite::ToSql) -> Resultado<()> {
        if self.conn.execute(sql, params![id, valor])? == 0 {
            return Err(Error::NoExiste(format!("no existe el correo #{id}")));
        }
        Ok(())
    }

    pub fn atender_correo(&self, id: i64, atendido: bool) -> Resultado<()> {
        self.cambiar_correo(
            "UPDATE eventos_correo SET atendido = ?2, leido = 1 WHERE id = ?1",
            id,
            atendido,
        )
    }

    pub fn leer_correo(&self, id: i64) -> Resultado<()> {
        self.cambiar_correo(
            "UPDATE eventos_correo SET leido = ?2 WHERE id = ?1",
            id,
            true,
        )
    }

    /// Cuenta de la que llegó el correo (lo usa el motor al guardar).
    pub fn asignar_cuenta_correo(&self, id: i64, cuenta_id: i64) -> Resultado<()> {
        self.cambiar_correo(
            "UPDATE eventos_correo SET cuenta_id = ?2 WHERE id = ?1",
            id,
            cuenta_id,
        )
    }

    /// Categoría, día límite e importancia que las reglas dieron al correo.
    pub fn fijar_dato_correo(
        &self,
        id: i64,
        categoria: &str,
        limite: Option<&str>,
        importante: bool,
    ) -> Resultado<()> {
        let n = self.conn.execute(
            "UPDATE eventos_correo SET categoria = ?2, limite = ?3, importante = ?4 WHERE id = ?1",
            params![id, categoria, limite, importante],
        )?;
        if n == 0 {
            return Err(Error::NoExiste(format!("no existe el correo #{id}")));
        }
        Ok(())
    }
}
