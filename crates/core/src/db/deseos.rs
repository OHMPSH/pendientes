//! Deseos: cosas por comprar, viajes, cursos y metas.

use rusqlite::params;

use super::Db;
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

#[derive(Debug, Clone)]
pub struct Deseo {
    pub id: i64,
    pub nombre: String,
    /// comprar | viaje | aprender | meta
    pub tipo: String,
    /// Pesos aproximados; None si no aplica.
    pub precio: Option<i64>,
    pub enlace: String,
    /// 1 baja … 3 alta.
    pub prioridad: u8,
    pub nota: String,
    pub cumplido: bool,
}

/// Datos para crear (`id` = None) o actualizar un deseo.
#[derive(Debug, Clone)]
pub struct DeseoGuardar {
    pub id: Option<i64>,
    pub nombre: String,
    pub tipo: String,
    pub precio: Option<i64>,
    pub enlace: String,
    pub prioridad: u8,
    pub nota: String,
    pub cumplido: bool,
}

impl Db {
    /// Todos los deseos, los de mayor prioridad primero.
    pub fn deseos(&self) -> Resultado<Vec<Deseo>> {
        let mut st = self.conn.prepare(
            "SELECT id, nombre, tipo, precio, enlace, prioridad, nota, cumplido
             FROM deseos ORDER BY cumplido, prioridad DESC, id",
        )?;
        let filas = st.query_map([], |f| {
            Ok(Deseo {
                id: f.get(0)?,
                nombre: f.get(1)?,
                tipo: f.get(2)?,
                precio: f.get(3)?,
                enlace: f.get(4)?,
                prioridad: f.get(5)?,
                nota: f.get(6)?,
                cumplido: f.get(7)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Crea o actualiza un deseo. Devuelve su id.
    pub fn guardar_deseo(&self, d: &DeseoGuardar, ahora: i64) -> Resultado<i64> {
        match d.id {
            None => {
                self.conn.execute(
                    "INSERT INTO deseos (nombre, tipo, precio, enlace, prioridad, nota, cumplido, creado_en)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![d.nombre, d.tipo, d.precio, d.enlace, d.prioridad, d.nota, d.cumplido, iso(ahora)],
                )?;
                Ok(self.conn.last_insert_rowid())
            }
            Some(id) => {
                let n = self.conn.execute(
                    "UPDATE deseos SET nombre=?2, tipo=?3, precio=?4, enlace=?5, prioridad=?6,
                            nota=?7, cumplido=?8 WHERE id=?1",
                    params![
                        id,
                        d.nombre,
                        d.tipo,
                        d.precio,
                        d.enlace,
                        d.prioridad,
                        d.nota,
                        d.cumplido
                    ],
                )?;
                if n == 0 {
                    return Err(Error::NoExiste(format!("no existe el deseo #{id}")));
                }
                Ok(id)
            }
        }
    }

    /// Elimina un deseo.
    pub fn eliminar_deseo(&self, id: i64) -> Resultado<()> {
        let n = self
            .conn
            .execute("DELETE FROM deseos WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NoExiste(format!("no existe el deseo #{id}")));
        }
        Ok(())
    }
}
