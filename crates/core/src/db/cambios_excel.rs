//! Cola de cambios al Excel (se aplican cuando el archivo está libre).

use rusqlite::params;

use super::Db;
use crate::error::Resultado;
use crate::tiempo::iso;

#[derive(Debug, Clone)]
pub struct CambioExcel {
    pub id: i64,
    pub vacante_id: i64,
    pub estado: String,
    pub nota: String,
}

impl Db {
    pub fn encolar_cambio_excel(
        &self,
        vacante_id: i64,
        estado: &str,
        nota: &str,
        ahora: i64,
    ) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO cambios_excel (vacante_id, estado, nota, creado_en) VALUES (?1, ?2, ?3, ?4)",
            params![vacante_id, estado, nota, iso(ahora)],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn cambios_excel_pendientes(&self) -> Resultado<Vec<CambioExcel>> {
        let mut st = self.conn.prepare(
            "SELECT id, vacante_id, estado, nota FROM cambios_excel WHERE aplicado_en IS NULL ORDER BY id",
        )?;
        let filas = st.query_map([], |f| {
            Ok(CambioExcel {
                id: f.get(0)?,
                vacante_id: f.get(1)?,
                estado: f.get(2)?,
                nota: f.get(3)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    pub fn marcar_cambio_aplicado(&self, id: i64, ahora: i64) -> Resultado<()> {
        self.conn.execute(
            "UPDATE cambios_excel SET aplicado_en = ?2 WHERE id = ?1",
            params![id, iso(ahora)],
        )?;
        Ok(())
    }
}
