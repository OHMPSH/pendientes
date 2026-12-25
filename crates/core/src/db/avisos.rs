//! Avisos para el usuario (notificación de Windows, más adelante la app).

use rusqlite::params;

use super::Db;
use crate::error::Resultado;
use crate::modelo::NivelAviso;
use crate::tiempo::iso;

#[derive(Debug, Clone)]
pub struct Aviso {
    pub id: i64,
    pub titulo: String,
    pub cuerpo: String,
    /// Correo que lo provocó.
    pub evento_id: Option<i64>,
    /// Identificador de ese correo en Gmail, igual en la laptop y en la Raspberry.
    pub gmail_id: Option<String>,
    pub creado_en: String,
}

impl Db {
    pub fn crear_aviso(
        &self,
        nivel: NivelAviso,
        titulo: &str,
        cuerpo: &str,
        vacante_id: Option<i64>,
        evento_id: Option<i64>,
        ahora: i64,
    ) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO avisos (nivel, titulo, cuerpo, vacante_id, evento_id, creado_en)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                nivel.como_texto(),
                titulo,
                cuerpo,
                vacante_id,
                evento_id,
                iso(ahora)
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn avisos_sin_notificar(&self, nivel: NivelAviso) -> Resultado<Vec<Aviso>> {
        self.leer_avisos("a.nivel = ?1 AND a.notificado = 0", &[nivel.como_texto()])
    }

    /// Avisos creados después de `desde` (fecha ISO), los haya mandado quien sea.
    pub fn avisos_desde(&self, nivel: NivelAviso, desde: &str) -> Resultado<Vec<Aviso>> {
        self.leer_avisos(
            "a.nivel = ?1 AND a.creado_en > ?2",
            &[nivel.como_texto(), desde],
        )
    }

    fn leer_avisos(&self, donde: &str, valores: &[&str]) -> Resultado<Vec<Aviso>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT a.id, a.titulo, a.cuerpo, a.evento_id, e.gmail_id, a.creado_en FROM avisos a
             LEFT JOIN eventos_correo e ON e.id = a.evento_id WHERE {donde} ORDER BY a.id"
        ))?;
        let filas = st.query_map(rusqlite::params_from_iter(valores), |f| {
            Ok(Aviso {
                id: f.get(0)?,
                titulo: f.get(1)?,
                cuerpo: f.get(2)?,
                evento_id: f.get(3)?,
                gmail_id: f.get(4)?,
                creado_en: f.get(5)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    pub fn marcar_avisos_notificados(&self, ids: &[i64]) -> Resultado<()> {
        let mut st = self
            .conn
            .prepare("UPDATE avisos SET notificado = 1 WHERE id = ?1")?;
        for id in ids {
            st.execute([id])?;
        }
        Ok(())
    }
}
