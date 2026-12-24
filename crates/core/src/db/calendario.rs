//! Calendarios de Google por cuenta y sus eventos.

use rusqlite::params;

use super::Db;
use crate::calendario::{CalendarioRemoto, EventoRemoto};
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

/// Grupos en que la app reparte los calendarios.
pub const GRUPOS: [&str; 3] = ["personal", "trabajo", "postulaciones"];

#[derive(Debug, Clone)]
pub struct Calendario {
    pub id: i64,
    pub cuenta_id: i64,
    /// Nombre y correo de su cuenta.
    pub cuenta: String,
    pub correo: String,
    pub google_id: String,
    pub nombre: String,
    pub grupo: String,
    pub visible: bool,
}

#[derive(Debug, Clone)]
pub struct EventoCalendario {
    pub id: i64,
    pub titulo: String,
    /// Inicio y fin ISO en hora local.
    pub inicio: String,
    pub fin: String,
    pub todo_el_dia: bool,
    pub ubicacion: String,
    pub enlace: String,
    /// El de su calendario, o "postulaciones" si el título lo dice.
    pub grupo: String,
}

impl Db {
    /// Refleja la lista de calendarios de una cuenta y la devuelve. Los nuevos entran con
    /// `grupo_inicial` y visibles si están marcados en Google; de los demás solo cambia el
    /// nombre. Los que ya no están en Google se borran con sus eventos.
    pub fn guardar_calendarios(
        &self,
        cuenta_id: i64,
        grupo_inicial: &str,
        remotos: &[CalendarioRemoto],
    ) -> Resultado<Vec<Calendario>> {
        let tx = self.conn.unchecked_transaction()?;
        for r in remotos {
            tx.execute(
                "INSERT INTO calendarios (cuenta_id, google_id, nombre, grupo, visible)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(cuenta_id, google_id) DO UPDATE SET nombre = excluded.nombre",
                params![cuenta_id, r.google_id, r.nombre, grupo_inicial, r.elegido],
            )?;
        }
        let guardados = self.leer_calendarios("k.cuenta_id = ?1", params![cuenta_id])?;
        let (siguen, sobran): (Vec<_>, Vec<_>) = guardados
            .into_iter()
            .partition(|c| remotos.iter().any(|r| r.google_id == c.google_id));
        for c in sobran {
            tx.execute("DELETE FROM calendarios WHERE id = ?1", [c.id])?;
        }
        tx.commit()?;
        Ok(siguen)
    }

    /// Cambia todos los eventos de un calendario por los dados. El `bool` de cada uno dice
    /// si es de postulaciones.
    pub fn reemplazar_eventos(
        &self,
        calendario_id: i64,
        eventos: &[(EventoRemoto, bool)],
        ahora: i64,
    ) -> Resultado<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM calendario WHERE calendario_id = ?1",
            [calendario_id],
        )?;
        {
            let mut st = tx.prepare(
                "INSERT OR REPLACE INTO calendario (calendario_id, uid, titulo, inicio, fin,
                    todo_el_dia, ubicacion, enlace, postulacion, actualizado_en)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for (e, postulacion) in eventos {
                st.execute(params![
                    calendario_id,
                    e.uid,
                    e.titulo,
                    e.inicio,
                    e.fin,
                    e.todo_el_dia,
                    e.ubicacion,
                    e.enlace,
                    postulacion,
                    iso(ahora)
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Calendarios de las cuentas activas.
    pub fn calendarios(&self) -> Resultado<Vec<Calendario>> {
        self.leer_calendarios("c.activa = 1", [])
    }

    /// También los de cuentas quitadas, que conservan su grupo por si se reconectan.
    pub fn todos_los_calendarios(&self) -> Resultado<Vec<Calendario>> {
        self.leer_calendarios("1 = 1", [])
    }

    fn leer_calendarios(
        &self,
        condicion: &str,
        parametros: impl rusqlite::Params,
    ) -> Resultado<Vec<Calendario>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT k.id, k.cuenta_id, c.nombre, c.correo, k.google_id, k.nombre, k.grupo, k.visible
             FROM calendarios k JOIN cuentas c ON c.id = k.cuenta_id
             WHERE {condicion} ORDER BY k.cuenta_id, k.id"
        ))?;
        let filas = st.query_map(parametros, |f| {
            Ok(Calendario {
                id: f.get(0)?,
                cuenta_id: f.get(1)?,
                cuenta: f.get(2)?,
                correo: f.get(3)?,
                google_id: f.get(4)?,
                nombre: f.get(5)?,
                grupo: f.get(6)?,
                visible: f.get(7)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Grupo y visibilidad que elige el usuario; ninguna corrida los cambia.
    pub fn configurar_calendario(&self, id: i64, grupo: &str, visible: bool) -> Resultado<()> {
        if !GRUPOS.contains(&grupo) {
            return Err(Error::Revision(format!("grupo desconocido: {grupo}")));
        }
        let n = self.conn.execute(
            "UPDATE calendarios SET grupo = ?2, visible = ?3 WHERE id = ?1",
            params![id, grupo, visible],
        )?;
        if n == 0 {
            return Err(Error::NoExiste("Ese calendario ya no está.".into()));
        }
        Ok(())
    }

    /// Copia los calendarios de otra base (al reprocesar). Las cuentas se buscan por correo
    /// porque sus ids cambian.
    pub fn copiar_calendarios(&self, calendarios: &[Calendario]) -> Resultado<()> {
        for c in calendarios {
            self.conn.execute(
                "INSERT INTO calendarios (cuenta_id, google_id, nombre, grupo, visible)
                 SELECT id, ?2, ?3, ?4, ?5 FROM cuentas WHERE correo = ?1
                 ON CONFLICT(cuenta_id, google_id) DO UPDATE
                    SET nombre = excluded.nombre, grupo = excluded.grupo, visible = excluded.visible",
                params![c.correo, c.google_id, c.nombre, c.grupo, c.visible],
            )?;
        }
        Ok(())
    }

    /// ¿Es la página de un evento guardado? La app solo abre direcciones que vengan de la base.
    pub fn es_enlace_de_evento(&self, enlace: &str) -> Resultado<bool> {
        Ok(self.conn.query_row(
            "SELECT ?1 <> '' AND EXISTS (SELECT 1 FROM calendario WHERE enlace = ?1)",
            [enlace],
            |f| f.get(0),
        )?)
    }

    /// Eventos de los calendarios visibles de cuentas activas, en orden de inicio. Una misma
    /// invitación en dos calendarios sale una vez; gana la del grupo de trabajo.
    pub fn eventos_calendario(&self) -> Resultado<Vec<EventoCalendario>> {
        let mut st = self.conn.prepare(
            "SELECT id, titulo, inicio, fin, todo_el_dia, ubicacion, enlace, grupo FROM (
                SELECT e.id, e.titulo, e.inicio, e.fin, e.todo_el_dia, e.ubicacion, e.enlace,
                       CASE WHEN e.postulacion THEN 'postulaciones' ELSE k.grupo END AS grupo,
                       ROW_NUMBER() OVER (
                           PARTITION BY e.uid, e.inicio ORDER BY k.grupo <> 'trabajo', k.id
                       ) AS copia
                FROM calendario e
                JOIN calendarios k ON k.id = e.calendario_id
                JOIN cuentas c ON c.id = k.cuenta_id
                WHERE k.visible = 1 AND c.activa = 1
             ) WHERE copia = 1 ORDER BY inicio, id",
        )?;
        let filas = st.query_map([], |f| {
            Ok(EventoCalendario {
                id: f.get(0)?,
                titulo: f.get(1)?,
                inicio: f.get(2)?,
                fin: f.get(3)?,
                todo_el_dia: f.get(4)?,
                ubicacion: f.get(5)?,
                enlace: f.get(6)?,
                grupo: f.get(7)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }
}
