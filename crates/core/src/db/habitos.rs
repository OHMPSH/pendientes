//! Rutina: hábitos con sus días de la semana y los días cumplidos.

use std::collections::HashMap;

use rusqlite::params;

use super::Db;
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

#[derive(Debug, Clone)]
pub struct Habito {
    pub id: i64,
    pub nombre: String,
    /// Días en que toca (0 = domingo).
    pub dias: Vec<u8>,
    pub hora: Option<String>,
    pub color: String,
    /// Días cumplidos AAAA-MM-DD, en orden.
    pub hechos: Vec<String>,
}

/// Datos para crear (`id` = None) o actualizar un hábito.
#[derive(Debug, Clone)]
pub struct HabitoGuardar {
    pub id: Option<i64>,
    pub nombre: String,
    pub dias: Vec<u8>,
    pub hora: Option<String>,
    pub color: String,
}

fn dias_a_texto(dias: &[u8]) -> String {
    dias.iter().map(u8::to_string).collect::<Vec<_>>().join(",")
}

fn dias_de_texto(texto: &str) -> Vec<u8> {
    texto
        .split(',')
        .filter_map(|d| d.trim().parse().ok())
        .collect()
}

impl Db {
    /// Todos los hábitos con su historial de días cumplidos.
    pub fn habitos(&self) -> Resultado<Vec<Habito>> {
        let mut hechos: HashMap<i64, Vec<String>> = HashMap::new();
        let mut st = self
            .conn
            .prepare("SELECT habito_id, dia FROM habito_hechos ORDER BY dia")?;
        for f in st.query_map([], |f| Ok((f.get::<_, i64>(0)?, f.get::<_, String>(1)?)))? {
            let (id, dia) = f?;
            hechos.entry(id).or_default().push(dia);
        }
        let mut st = self.conn.prepare(
            "SELECT id, nombre, dias, hora, color FROM habitos ORDER BY hora IS NULL, hora, id",
        )?;
        let filas = st.query_map([], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, String>(2)?,
                f.get::<_, Option<String>>(3)?,
                f.get::<_, String>(4)?,
            ))
        })?;
        let mut lista = Vec::new();
        for f in filas {
            let (id, nombre, dias, hora, color) = f?;
            lista.push(Habito {
                id,
                nombre,
                dias: dias_de_texto(&dias),
                hora,
                color,
                hechos: hechos.remove(&id).unwrap_or_default(),
            });
        }
        Ok(lista)
    }

    /// Crea o actualiza un hábito. Devuelve su id.
    pub fn guardar_habito(&self, h: &HabitoGuardar, ahora: i64) -> Resultado<i64> {
        let dias = dias_a_texto(&h.dias);
        match h.id {
            None => {
                self.conn.execute(
                    "INSERT INTO habitos (nombre, dias, hora, color, creado_en) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![h.nombre, dias, h.hora, h.color, iso(ahora)],
                )?;
                Ok(self.conn.last_insert_rowid())
            }
            Some(id) => {
                let n = self.conn.execute(
                    "UPDATE habitos SET nombre=?2, dias=?3, hora=?4, color=?5 WHERE id=?1",
                    params![id, h.nombre, dias, h.hora, h.color],
                )?;
                if n == 0 {
                    return Err(Error::NoExiste(format!("no existe el hábito #{id}")));
                }
                Ok(id)
            }
        }
    }

    /// Marca o desmarca el hábito en `dia`. Devuelve true si quedó cumplido.
    pub fn marcar_habito(&self, id: i64, dia: &str) -> Resultado<bool> {
        let quitados = self.conn.execute(
            "DELETE FROM habito_hechos WHERE habito_id = ?1 AND dia = ?2",
            params![id, dia],
        )?;
        if quitados > 0 {
            return Ok(false);
        }
        self.conn.execute(
            "INSERT INTO habito_hechos (habito_id, dia) VALUES (?1, ?2)",
            params![id, dia],
        )?;
        Ok(true)
    }

    /// Elimina un hábito y sus días cumplidos.
    pub fn eliminar_habito(&self, id: i64) -> Resultado<()> {
        let n = self
            .conn
            .execute("DELETE FROM habitos WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NoExiste(format!("no existe el hábito #{id}")));
        }
        Ok(())
    }
}
