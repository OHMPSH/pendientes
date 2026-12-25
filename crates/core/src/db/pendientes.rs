//! Pendientes (tareas tipo Recordatorios).

use rusqlite::{OptionalExtension, params};

use super::Db;
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

/// Un pendiente tal como está en la base.
#[derive(Debug, Clone)]
pub struct Pendiente {
    pub id: i64,
    pub titulo: String,
    pub notas: String,
    /// Día límite AAAA-MM-DD.
    pub fecha_limite: Option<String>,
    /// 0 ninguna … 3 alta.
    pub prioridad: u8,
    pub hecho: bool,
    pub lista: String,
    /// manual | correo
    pub origen: String,
    pub vacante_id: Option<i64>,
    /// Correo del que salió.
    pub evento_id: Option<i64>,
}

/// Datos para crear (`id` = None) o actualizar un pendiente desde la app.
#[derive(Debug, Clone)]
pub struct PendienteGuardar {
    pub id: Option<i64>,
    pub titulo: String,
    pub notas: String,
    pub fecha_limite: Option<String>,
    pub prioridad: u8,
    pub hecho: bool,
    pub lista: String,
}

/// Pendiente que crea una regla a partir de un correo.
#[derive(Debug, Clone)]
pub struct PendienteCorreo<'a> {
    pub titulo: &'a str,
    pub notas: &'a str,
    pub vacante_id: Option<i64>,
    pub evento_id: Option<i64>,
    /// 1 baja … 3 alta.
    pub prioridad: u8,
    /// Trabajo (postulaciones) o Personal.
    pub lista: &'a str,
    /// "AAAA-MM-DD".
    pub fecha_limite: Option<String>,
}

impl Db {
    /// Crea un pendiente originado por un correo. Prioridad: 0 ninguna … 3 alta.
    pub fn crear_pendiente(&self, p: &PendienteCorreo, ahora: i64) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO pendientes (titulo, notas, prioridad, origen, vacante_id, evento_id, creado_en,
                    lista, fecha_limite)
             VALUES (?1, ?2, ?3, 'correo', ?4, ?5, ?6, ?7, ?8)",
            params![
                p.titulo,
                p.notas,
                p.prioridad,
                p.vacante_id,
                p.evento_id,
                iso(ahora),
                p.lista,
                p.fecha_limite
            ],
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

    /// Todos los pendientes: primero los abiertos por fecha límite, luego los hechos.
    pub fn pendientes(&self) -> Resultado<Vec<Pendiente>> {
        let mut st = self.conn.prepare(
            "SELECT id, titulo, notas, fecha_limite, prioridad, hecho, lista, origen, vacante_id,
                    evento_id
             FROM pendientes
             ORDER BY hecho, fecha_limite IS NULL, fecha_limite, prioridad DESC, id",
        )?;
        let filas = st.query_map([], |f| {
            Ok(Pendiente {
                id: f.get(0)?,
                titulo: f.get(1)?,
                notas: f.get(2)?,
                fecha_limite: f.get(3)?,
                prioridad: f.get(4)?,
                hecho: f.get(5)?,
                lista: f.get(6)?,
                origen: f.get(7)?,
                vacante_id: f.get(8)?,
                evento_id: f.get(9)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Crea o actualiza un pendiente hecho a mano en la app. Devuelve su id.
    pub fn guardar_pendiente(&self, p: &PendienteGuardar, ahora: i64) -> Resultado<i64> {
        let hecho_en = p.hecho.then(|| iso(ahora));
        match p.id {
            None => {
                self.conn.execute(
                    "INSERT INTO pendientes (titulo, notas, fecha_limite, prioridad, hecho, hecho_en,
                            origen, lista, creado_en)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'manual', ?7, ?8)",
                    params![
                        p.titulo,
                        p.notas,
                        p.fecha_limite,
                        p.prioridad,
                        p.hecho,
                        hecho_en,
                        p.lista,
                        iso(ahora)
                    ],
                )?;
                Ok(self.conn.last_insert_rowid())
            }
            Some(id) => {
                // hecho_en solo cambia cuando cambia "hecho".
                let n = self.conn.execute(
                    "UPDATE pendientes SET titulo=?2, notas=?3, fecha_limite=?4, prioridad=?5,
                            hecho_en = CASE WHEN hecho = ?6 THEN hecho_en ELSE ?7 END,
                            hecho=?6, lista=?8
                     WHERE id=?1",
                    params![
                        id,
                        p.titulo,
                        p.notas,
                        p.fecha_limite,
                        p.prioridad,
                        p.hecho,
                        hecho_en,
                        p.lista
                    ],
                )?;
                if n == 0 {
                    return Err(Error::NoExiste(format!("no existe el pendiente #{id}")));
                }
                Ok(id)
            }
        }
    }

    /// Convierte un correo en pendiente: título = asunto, límite del correo. Si ya tiene
    /// uno, devuelve ese en vez de duplicarlo.
    pub fn pendiente_de_correo(&self, evento_id: i64, ahora: i64) -> Resultado<i64> {
        let previo = self
            .conn
            .query_row(
                "SELECT id FROM pendientes WHERE evento_id = ?1 ORDER BY id LIMIT 1",
                [evento_id],
                |f| f.get(0),
            )
            .optional()?;
        if let Some(id) = previo {
            return Ok(id);
        }
        let (asunto, limite, categoria, vacante): (String, Option<String>, String, Option<i64>) =
            self.conn
                .query_row(
                    "SELECT asunto, limite,
                        CASE resultado WHEN 'sin_regla' THEN '' ELSE categoria END, vacante_id
                 FROM eventos_correo WHERE id = ?1",
                    [evento_id],
                    |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
                )
                .optional()?
                .ok_or_else(|| Error::NoExiste(format!("no existe el correo #{evento_id}")))?;
        let lista = if categoria == "postulacion" {
            "Trabajo"
        } else {
            "Personal"
        };
        self.conn.execute(
            "INSERT INTO pendientes (titulo, fecha_limite, prioridad, origen, lista, vacante_id,
                    evento_id, creado_en)
             VALUES (?1, ?2, 2, 'correo', ?3, ?4, ?5, ?6)",
            params![asunto, limite, lista, vacante, evento_id, iso(ahora)],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Elimina un pendiente.
    pub fn eliminar_pendiente(&self, id: i64) -> Resultado<()> {
        let n = self
            .conn
            .execute("DELETE FROM pendientes WHERE id = ?1", [id])?;
        if n == 0 {
            return Err(Error::NoExiste(format!("no existe el pendiente #{id}")));
        }
        Ok(())
    }
}
