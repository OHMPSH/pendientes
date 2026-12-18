//! Correos procesados.

use rusqlite::params;

use super::Db;
use crate::error::Resultado;
use crate::tiempo::iso;

/// Datos de un correo ya clasificado, listo para guardarse.
#[derive(Debug, Clone)]
pub struct NuevoEvento {
    pub gmail_id: String,
    pub remitente: String,
    pub asunto: String,
    /// Fecha del correo (segundos Unix).
    pub fecha: i64,
    pub extracto: String,
    /// Ids de las reglas que coincidieron, separados por coma.
    pub reglas: String,
    /// ok | revisar | sin_coincidencia | ignorado | sin_regla
    pub resultado: String,
    pub vacante_id: Option<i64>,
}

impl Db {
    pub fn existe_evento(&self, gmail_id: &str) -> Resultado<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM eventos_correo WHERE gmail_id = ?1)",
            [gmail_id],
            |f| f.get(0),
        )?)
    }

    pub fn insertar_evento(&self, e: &NuevoEvento, ahora: i64) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO eventos_correo (gmail_id, remitente, asunto, fecha, extracto, reglas,
                    resultado, vacante_id, procesado_en)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                e.gmail_id,
                e.remitente,
                e.asunto,
                iso(e.fecha),
                e.extracto,
                e.reglas,
                e.resultado,
                e.vacante_id,
                iso(ahora)
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Completa el resultado y la vacante una vez decididas las acciones.
    pub fn actualizar_evento(
        &self,
        id: i64,
        resultado: &str,
        vacante_id: Option<i64>,
    ) -> Resultado<()> {
        self.conn.execute(
            "UPDATE eventos_correo SET resultado = ?2, vacante_id = ?3 WHERE id = ?1",
            params![id, resultado, vacante_id],
        )?;
        Ok(())
    }

    /// Cuántos eventos hay por resultado (para `motor estado`).
    pub fn conteo_eventos(&self) -> Resultado<Vec<(String, i64)>> {
        let mut st = self.conn.prepare(
            "SELECT resultado, COUNT(*) FROM eventos_correo GROUP BY resultado ORDER BY 2 DESC",
        )?;
        let filas = st.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?;
        Ok(filas.collect::<Result<_, _>>()?)
    }
}
