//! Vacantes: sincronización con la hoja Datos y cambios de estado.

use std::collections::HashMap;

use rusqlite::{OptionalExtension, Row, params};

use super::Db;
use crate::error::Resultado;
use crate::modelo::{Estado, FilaDatos, rango_texto};
use crate::texto::normalizar;
use crate::tiempo::iso;

#[derive(Debug, Clone)]
pub struct Vacante {
    pub id: i64,
    pub plataforma: String,
    pub puesto: String,
    pub empresa: String,
    pub puesto_norm: String,
    pub empresa_norm: String,
    pub estado: String,
    pub activa: bool,
    pub fila_excel: Option<u32>,
    /// Notas de la columna J del Excel.
    pub notas: String,
    /// Columna «Sueldo mensual» del Excel, como está escrita.
    pub sueldo: String,
    /// Fecha ISO del último cambio.
    pub actualizado_en: String,
}

#[derive(Debug, Clone)]
pub struct Historial {
    pub estado_anterior: Option<String>,
    pub estado_nuevo: String,
    pub origen: String,
    /// Fecha ISO del cambio.
    pub fecha: String,
    /// Asunto del correo que lo causó ("" si no vino de un correo).
    pub detalle: String,
}

/// El correo más reciente de una vacante.
#[derive(Debug, Clone)]
pub struct UltimoCorreo {
    pub id: i64,
    pub asunto: String,
    /// Fecha ISO del correo.
    pub fecha: String,
}

const COLUMNAS: &str = "id, plataforma, puesto, empresa, puesto_norm, empresa_norm, estado, activa, \
                        fila_excel, notas, actualizado_en, sueldo";

fn vacante_desde(f: &Row) -> rusqlite::Result<Vacante> {
    Ok(Vacante {
        id: f.get(0)?,
        plataforma: f.get(1)?,
        puesto: f.get(2)?,
        empresa: f.get(3)?,
        puesto_norm: f.get(4)?,
        empresa_norm: f.get(5)?,
        estado: f.get(6)?,
        activa: f.get(7)?,
        fila_excel: f.get(8)?,
        notas: f.get(9)?,
        actualizado_en: f.get(10)?,
        sueldo: f.get(11)?,
    })
}

impl Db {
    /// Refleja la hoja Datos en la tabla vacantes. El Excel manda, salvo un cierre
    /// detectado por correo que todavía no se ha podido escribir en el archivo.
    pub fn sincronizar_vacantes(&self, filas: &[FilaDatos], ahora: i64) -> Resultado<usize> {
        let tx = self.conn.unchecked_transaction()?;
        let fecha = iso(ahora);
        tx.execute("UPDATE vacantes SET fila_excel = NULL", [])?;
        // Un mismo puesto puede repetirse: la ocurrencia lo distingue.
        let mut ocurrencias: HashMap<String, u32> = HashMap::new();
        for f in filas {
            let (pn, en) = (normalizar(&f.puesto), normalizar(&f.empresa));
            let base = format!("{}|{pn}|{en}", normalizar(&f.plataforma));
            let n = ocurrencias.entry(base.clone()).or_insert(0);
            *n += 1;
            let clave = format!("{base}|{n}");

            let previo: Option<(i64, String, bool, bool)> = tx
                .query_row(
                    "SELECT v.id, v.estado, v.activa,
                            EXISTS(SELECT 1 FROM cambios_excel c
                                   WHERE c.vacante_id = v.id AND c.aplicado_en IS NULL)
                     FROM vacantes v WHERE v.clave = ?1",
                    [&clave],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .ok();

            let (estado, activa) = match &previo {
                // Cierre por correo pendiente de escribir: se respeta.
                Some((_, est, false, true)) => (est.clone(), false),
                // El Excel dice cerrada: manda.
                _ if !f.activa => (f.estado.clone(), false),
                // Activa en ambos: se queda el estado más avanzado.
                Some((_, est, true, _)) if rango_texto(est) > rango_texto(&f.estado) => {
                    (est.clone(), true)
                }
                _ => (f.estado.clone(), true),
            };

            match previo {
                Some((id, ..)) => tx.execute(
                    "UPDATE vacantes SET puesto=?2, empresa=?3, estado=?4, activa=?5,
                            fila_excel=?6, actualizado_en=?7, notas=?8, sueldo=?9,
                            desde = CASE WHEN activa = 0 OR estado <> ?4 THEN ?7 ELSE desde END
                     WHERE id=?1",
                    params![
                        id, f.puesto, f.empresa, estado, activa, f.fila, fecha, f.notas, f.sueldo
                    ],
                )?,
                None => tx.execute(
                    "INSERT INTO vacantes (clave, plataforma, puesto, empresa, puesto_norm,
                            empresa_norm, estado, activa, fila_excel, actualizado_en, notas, sueldo,
                            desde)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?10)",
                    params![
                        clave,
                        f.plataforma,
                        f.puesto,
                        f.empresa,
                        pn,
                        en,
                        estado,
                        activa,
                        f.fila,
                        fecha,
                        f.notas,
                        f.sueldo
                    ],
                )?,
            };
        }
        tx.commit()?;
        Ok(filas.len())
    }

    /// Todas las vacantes, en el orden en que se registraron.
    pub fn vacantes(&self) -> Resultado<Vec<Vacante>> {
        let mut st = self
            .conn
            .prepare(&format!("SELECT {COLUMNAS} FROM vacantes ORDER BY id"))?;
        let filas = st.query_map([], vacante_desde)?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    pub fn vacante(&self, id: i64) -> Resultado<Vacante> {
        Ok(self.conn.query_row(
            &format!("SELECT {COLUMNAS} FROM vacantes WHERE id = ?1"),
            [id],
            vacante_desde,
        )?)
    }

    /// Aplica un estado si avanza (o cierra). Devuelve true si hubo cambio.
    /// Una vacante cerrada no se reabre por correo.
    pub fn aplicar_estado(
        &self,
        vacante_id: i64,
        nuevo: Estado,
        origen: &str,
        evento_id: Option<i64>,
        ahora: i64,
    ) -> Resultado<bool> {
        let actual = self.vacante(vacante_id)?;
        let avanza = nuevo.es_cierre() || nuevo.rango() > rango_texto(&actual.estado);
        if !actual.activa || !avanza {
            return Ok(false);
        }
        let fecha = iso(ahora);
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE vacantes SET estado=?2, activa=?3, actualizado_en=?4 WHERE id=?1",
            params![vacante_id, nuevo.como_texto(), !nuevo.es_cierre(), fecha],
        )?;
        tx.execute(
            "INSERT INTO historial_vacante (vacante_id, estado_anterior, estado_nuevo, origen, evento_id, fecha)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![vacante_id, actual.estado, nuevo.como_texto(), origen, evento_id, fecha],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Activas sin señales desde `limite` (ISO): ni correos, ni cambios de estado, ni recién
    /// agregadas al Excel. Un correo que no se supo de cuál era cuenta para todas las del mismo
    /// puesto: ante la duda no se dan por perdidas.
    pub fn sin_respuesta_desde(&self, limite: &str) -> Resultado<Vec<i64>> {
        let mut st = self.conn.prepare(
            "SELECT v.id FROM vacantes v
             WHERE v.activa = 1 AND v.fila_excel IS NOT NULL AND v.desde < ?1
               AND NOT EXISTS (
                   SELECT 1 FROM eventos_correo e
                   WHERE e.fecha >= ?1 AND (e.vacante_id = v.id
                      OR (e.vacante_id IS NULL AND e.puesto <> '' AND e.puesto = v.puesto_norm)))
             ORDER BY v.id",
        )?;
        let filas = st.query_map([limite], |f| f.get(0))?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// El último correo que llegó de esta postulación, si hay.
    pub fn ultimo_correo(&self, vacante_id: i64) -> Resultado<Option<UltimoCorreo>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, asunto, fecha FROM eventos_correo WHERE vacante_id = ?1
                 ORDER BY fecha DESC, id DESC LIMIT 1",
                [vacante_id],
                |f| {
                    Ok(UltimoCorreo {
                        id: f.get(0)?,
                        asunto: f.get(1)?,
                        fecha: f.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    /// Cambios de estado de una vacante, del más antiguo al más reciente.
    pub fn historial(&self, vacante_id: i64) -> Resultado<Vec<Historial>> {
        let mut st = self.conn.prepare(
            "SELECT h.estado_anterior, h.estado_nuevo, h.origen, h.fecha, COALESCE(e.asunto, '')
             FROM historial_vacante h LEFT JOIN eventos_correo e ON e.id = h.evento_id
             WHERE h.vacante_id = ?1 ORDER BY h.id",
        )?;
        let filas = st.query_map([vacante_id], |f| {
            Ok(Historial {
                estado_anterior: f.get(0)?,
                estado_nuevo: f.get(1)?,
                origen: f.get(2)?,
                fecha: f.get(3)?,
                detalle: f.get(4)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Los cambios de estado de cualquier vacante, del más nuevo al más viejo.
    /// Con `limite` negativo, todos.
    pub fn cambios_recientes(
        &self,
        limite: i64,
    ) -> Resultado<Vec<crate::consultas::CambioReciente>> {
        let mut st = self.conn.prepare(
            "SELECT v.puesto, v.empresa, h.estado_anterior, h.estado_nuevo, h.fecha, v.id
             FROM historial_vacante h JOIN vacantes v ON v.id = h.vacante_id
             WHERE h.estado_anterior IS NOT NULL
             ORDER BY h.fecha DESC, h.id DESC LIMIT ?1",
        )?;
        let filas = st.query_map([limite], |f| {
            Ok(crate::consultas::CambioReciente {
                puesto: f.get(0)?,
                empresa: f.get(1)?,
                anterior: f.get(2)?,
                nuevo: f.get(3)?,
                fecha: f.get(4)?,
                vacante_id: f.get(5)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }
}
