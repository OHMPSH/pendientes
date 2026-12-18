//! Pendientes (tareas tipo Recordatorios).

use rusqlite::params;

use super::Db;
use crate::error::Resultado;
use crate::tiempo::iso;

impl Db {
    /// Crea un pendiente originado por un correo. Prioridad: 0 ninguna … 3 alta.
    pub fn crear_pendiente(
        &self,
        titulo: &str,
        notas: &str,
        vacante_id: Option<i64>,
        evento_id: Option<i64>,
        prioridad: u8,
        ahora: i64,
    ) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO pendientes (titulo, notas, prioridad, origen, vacante_id, evento_id, creado_en)
             VALUES (?1, ?2, ?3, 'correo', ?4, ?5, ?6)",
            params![titulo, notas, prioridad, vacante_id, evento_id, iso(ahora)],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Cuántos pendientes siguen sin hacer.
    pub fn pendientes_abiertos(&self) -> Resultado<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM pendientes WHERE hecho = 0", [], |f| {
                f.get(0)
            })?)
    }
}
