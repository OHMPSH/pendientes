//! Bitácora de corridas.

use rusqlite::params;

use super::Db;
use crate::error::Resultado;
use crate::tiempo::iso;

impl Db {
    pub fn iniciar_ejecucion(&self, modo: &str, ahora: i64) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO ejecuciones (modo, inicio, estado) VALUES (?1, ?2, 'en_curso')",
            params![modo, iso(ahora)],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn terminar_ejecucion(
        &self,
        id: i64,
        correos_nuevos: usize,
        acciones: usize,
        errores: usize,
        estado: &str,
        detalle: &str,
        ahora: i64,
    ) -> Resultado<()> {
        self.conn.execute(
            "UPDATE ejecuciones SET fin=?2, correos_nuevos=?3, acciones=?4, errores=?5,
                    estado=?6, detalle=?7 WHERE id=?1",
            params![
                id,
                iso(ahora),
                correos_nuevos as i64,
                acciones as i64,
                errores as i64,
                estado,
                detalle
            ],
        )?;
        Ok(())
    }

    /// Última corrida: (inicio, estado, detalle).
    pub fn ultima_ejecucion(&self) -> Resultado<Option<(String, String, String)>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .conn
            .query_row(
                "SELECT inicio, estado, detalle FROM ejecuciones ORDER BY id DESC LIMIT 1",
                [],
                |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
            )
            .optional()?)
    }
}
