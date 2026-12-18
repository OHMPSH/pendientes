//! Eventos de calendario (la tabla se llena en la Fase 4 con los ICS).

use super::Db;
use crate::error::Resultado;

#[derive(Debug, Clone)]
pub struct EventoCalendario {
    pub id: i64,
    pub titulo: String,
    /// Inicio y fin ISO; sin fin se toma el inicio.
    pub inicio: String,
    pub fin: String,
    pub ubicacion: String,
}

impl Db {
    /// Eventos guardados, del más próximo al más lejano.
    pub fn eventos_calendario(&self) -> Resultado<Vec<EventoCalendario>> {
        let mut st = self.conn.prepare(
            "SELECT id, titulo, inicio, COALESCE(fin, inicio), COALESCE(ubicacion, '')
             FROM calendario ORDER BY inicio",
        )?;
        let filas = st.query_map([], |f| {
            Ok(EventoCalendario {
                id: f.get(0)?,
                titulo: f.get(1)?,
                inicio: f.get(2)?,
                fin: f.get(3)?,
                ubicacion: f.get(4)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }
}
