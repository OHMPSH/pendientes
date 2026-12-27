//! Suscripciones y deudas: lo que se cobra cada cierto tiempo, y sus avisos.

use chrono::{Datelike, NaiveDate};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use super::Db;
use super::presupuesto::{Movimiento, exigir, existia, invalido};
use crate::error::Resultado;
use crate::modelo::NivelAviso;
use crate::tiempo;

/// Días antes en que se avisa del pago de una deuda.
const AVISOS_DEUDA: [i64; 3] = [7, 3, 1];

/// `id` = None al crear.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Suscripcion {
    pub id: Option<i64>,
    pub nombre: String,
    pub monto: i64,
    pub cada: u32,
    /// semana | mes | anio
    pub unidad: String,
    /// Próximo cobro, AAAA-MM-DD.
    pub proximo: String,
    /// Días antes en que se avisa.
    pub avisar: Vec<i64>,
    /// Quiere cancelarla antes del próximo cobro: no se registra sola.
    pub cancelar: bool,
}

/// `id` = None al crear.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Deuda {
    pub id: Option<i64>,
    pub nombre: String,
    /// Lo que se debía al empezar; el saldo es esto menos los abonos.
    pub total: i64,
    /// Lo que se paga al mes.
    pub pago: i64,
    /// Día del mes en que vence.
    pub dia: Option<u32>,
}

/// Un cobro o pago que viene.
#[derive(Debug, Clone, PartialEq)]
pub struct Cobro {
    pub nombre: String,
    pub dia: String,
    /// En centavos: el precio, o el abono de la deuda sin pasarse de lo que falta.
    pub monto: i64,
    pub cancelar: bool,
}

fn fecha(dia: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(dia, "%Y-%m-%d").ok()
}

/// Ese día del mes o, si el mes es más corto, el último.
fn dia_del_mes(anio: i32, mes: u32, dia: u32) -> Option<NaiveDate> {
    (28..=dia.max(28))
        .rev()
        .chain([dia])
        .filter(|d| *d <= dia)
        .find_map(|d| NaiveDate::from_ymd_opt(anio, mes, d))
}

/// Cobro que sigue a `actual`. `dia` es el día original del cobro.
fn siguiente(actual: NaiveDate, cada: u32, unidad: &str, dia: u32) -> Option<NaiveDate> {
    let meses = match unidad {
        "semana" => return actual.checked_add_days(chrono::Days::new(7 * u64::from(cada))),
        "mes" => cada,
        _ => cada * 12,
    };
    let f = actual.checked_add_months(chrono::Months::new(meses))?;
    dia_del_mes(f.year(), f.month(), dia)
}

/// El aviso más cercano que ya toca: con 7, 3 y 1, a 5 días toca el de 7.
fn toca(avisos: &[i64], faltan: i64) -> Option<i64> {
    avisos
        .iter()
        .copied()
        .filter(|a| (0..=*a).contains(&faltan))
        .min()
}

fn cuando(faltan: i64) -> String {
    match faltan {
        0 => "hoy".into(),
        1 => "mañana".into(),
        n => format!("en {n} días"),
    }
}

/// "$350" o "$99.50".
pub(crate) fn pesos(centavos: i64) -> String {
    match centavos % 100 {
        0 => format!("${}", centavos / 100),
        c => format!("${}.{c:02}", centavos / 100),
    }
}

impl Db {
    pub(super) fn suscripciones(&self) -> Resultado<Vec<Suscripcion>> {
        let mut st = self.conn.prepare(
            "SELECT id, nombre, monto, cada, unidad, proximo, avisar, cancelar
             FROM suscripciones ORDER BY proximo, id",
        )?;
        let filas = st.query_map([], |f| {
            Ok(Suscripcion {
                id: f.get(0)?,
                nombre: f.get(1)?,
                monto: f.get(2)?,
                cada: f.get(3)?,
                unidad: f.get(4)?,
                proximo: f.get(5)?,
                avisar: f
                    .get::<_, String>(6)?
                    .split(',')
                    .filter_map(|d| d.parse().ok())
                    .collect(),
                cancelar: f.get(7)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    pub fn guardar_suscripcion(&self, s: &Suscripcion) -> Resultado<i64> {
        let nombre = s.nombre.trim();
        exigir(!nombre.is_empty(), "Escribe el nombre de la suscripción.")?;
        exigir(s.monto > 0, "Escribe cuánto cuesta.")?;
        exigir(
            (1..=60).contains(&s.cada) && ["semana", "mes", "anio"].contains(&s.unidad.as_str()),
            "Elige cada cuánto se paga.",
        )?;
        let proximo =
            fecha(&s.proximo).ok_or_else(|| invalido("Elige la fecha del próximo cobro."))?;
        let avisar = s
            .avisar
            .iter()
            .filter(|d| (0..=90).contains(*d))
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let Some(id) = s.id else {
            self.conn.execute(
                "INSERT INTO suscripciones (nombre, monto, cada, unidad, proximo, dia, avisar, cancelar)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![nombre, s.monto, s.cada, s.unidad, s.proximo, proximo.day(), avisar, s.cancelar],
            )?;
            return Ok(self.conn.last_insert_rowid());
        };
        // Si no cambia la fecha se conserva el día original (31 en un mes de 30).
        let n = self.conn.execute(
            "UPDATE suscripciones SET nombre = ?2, monto = ?3, cada = ?4, unidad = ?5,
                    dia = CASE proximo WHEN ?6 THEN dia ELSE ?7 END, proximo = ?6,
                    avisar = ?8, cancelar = ?9 WHERE id = ?1",
            params![
                id,
                nombre,
                s.monto,
                s.cada,
                s.unidad,
                s.proximo,
                proximo.day(),
                avisar,
                s.cancelar
            ],
        )?;
        existia(n, "Esa suscripción ya no existe.")?;
        Ok(id)
    }

    /// Elimina una suscripción; lo que ya se pagó se queda en el historial.
    pub fn eliminar_suscripcion(&self, id: i64) -> Resultado<()> {
        let n = self
            .conn
            .execute("DELETE FROM suscripciones WHERE id = ?1", [id])?;
        existia(n, "Esa suscripción ya no existe.")
    }

    pub(super) fn deudas(&self) -> Resultado<Vec<Deuda>> {
        let mut st = self
            .conn
            .prepare("SELECT id, nombre, total, pago, dia FROM deudas ORDER BY id")?;
        let filas = st.query_map([], |f| {
            Ok(Deuda {
                id: f.get(0)?,
                nombre: f.get(1)?,
                total: f.get(2)?,
                pago: f.get(3)?,
                dia: f.get(4)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    pub fn guardar_deuda(&self, d: &Deuda) -> Resultado<i64> {
        let nombre = d.nombre.trim();
        exigir(!nombre.is_empty(), "Escribe el nombre de la deuda.")?;
        exigir(d.total > 0, "Escribe cuánto debes.")?;
        exigir(d.pago >= 0, "El pago no puede ser negativo.")?;
        exigir(
            d.dia.is_none_or(|x| (1..=31).contains(&x)),
            "El día de pago va del 1 al 31.",
        )?;
        let Some(id) = d.id else {
            self.conn.execute(
                "INSERT INTO deudas (nombre, total, pago, dia) VALUES (?1, ?2, ?3, ?4)",
                params![nombre, d.total, d.pago, d.dia],
            )?;
            return Ok(self.conn.last_insert_rowid());
        };
        let n = self.conn.execute(
            "UPDATE deudas SET nombre = ?2, total = ?3, pago = ?4, dia = ?5 WHERE id = ?1",
            params![id, nombre, d.total, d.pago, d.dia],
        )?;
        existia(n, "Esa deuda ya no existe.")?;
        Ok(id)
    }

    /// Elimina una deuda; sus abonos se quedan en el historial.
    pub fn eliminar_deuda(&self, id: i64) -> Resultado<()> {
        let n = self
            .conn
            .execute("DELETE FROM deudas WHERE id = ?1", [id])?;
        existia(n, "Esa deuda ya no existe.")
    }

    /// Pasa al historial los cobros de suscripciones que ya ocurrieron y deja lista la
    /// siguiente fecha. Las marcadas para cancelar no se tocan: quizá ya no se cobraron.
    pub fn registrar_cobros(&self, hoy: &str) -> Resultado<usize> {
        let mut registrados = 0;
        let tx = self.conn.unchecked_transaction()?;
        let apartado = self.apartado_de("suscripciones")?;
        for s in self.suscripciones()?.into_iter().filter(|s| !s.cancelar) {
            let (Some(id), Some(mut proximo)) = (s.id, fecha(&s.proximo)) else {
                continue;
            };
            let dia: u32 =
                tx.query_row("SELECT dia FROM suscripciones WHERE id = ?1", [id], |f| {
                    f.get(0)
                })?;
            while proximo.to_string().as_str() <= hoy {
                self.guardar_movimiento(&Movimiento {
                    id: None,
                    dia: proximo.to_string(),
                    tipo: "egreso".into(),
                    monto: s.monto,
                    concepto: s.nombre.clone(),
                    apartado_id: Some(apartado),
                    deuda_id: None,
                    suscripcion_id: Some(id),
                })?;
                registrados += 1;
                let Some(f) = siguiente(proximo, s.cada, &s.unidad, dia) else {
                    break;
                };
                proximo = f;
            }
            tx.execute(
                "UPDATE suscripciones SET proximo = ?2 WHERE id = ?1",
                params![id, proximo.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(registrados)
    }

    /// Crea los avisos de cobros y pagos cercanos, una sola vez por cada plazo.
    pub fn avisar_cobros(&self, hoy: &str, ahora: i64) -> Resultado<()> {
        let Some(dia_hoy) = fecha(hoy) else {
            return Ok(());
        };
        for s in self.suscripciones()? {
            let (Some(id), Some(f)) = (s.id, fecha(&s.proximo)) else {
                continue;
            };
            let faltan = (f - dia_hoy).num_days();
            let Some(plazo) = toca(&s.avisar, faltan) else {
                continue;
            };
            let titulo = if s.cancelar {
                format!("Cancela {}: se cobra {}", s.nombre, cuando(faltan))
            } else {
                format!("{} se cobra {}", s.nombre, cuando(faltan))
            };
            self.avisar_una_vez("suscripciones", id, f, plazo, &titulo, s.monto, ahora)?;
        }
        for d in self.deudas()? {
            let (Some(id), Some(dia)) = (d.id, d.dia) else {
                continue;
            };
            let Some(f) = proximo_pago(dia_hoy, dia) else {
                continue;
            };
            let faltan = (f - dia_hoy).num_days();
            let Some(plazo) = toca(&AVISOS_DEUDA, faltan) else {
                continue;
            };
            let Some(abonado) = self.abonado_si_falta(id, d.total, f)? else {
                continue;
            };
            let titulo = format!("{}: el pago vence {}", d.nombre, cuando(faltan));
            let monto = if d.pago > 0 {
                d.pago.min(d.total - abonado)
            } else {
                d.total - abonado
            };
            self.avisar_una_vez("deudas", id, f, plazo, &titulo, monto, ahora)?;
        }
        Ok(())
    }

    /// Lo abonado a una deuda, o `None` si ya se pagó completa o ya hay un abono en ese mes.
    fn abonado_si_falta(&self, id: i64, total: i64, pago: NaiveDate) -> Resultado<Option<i64>> {
        let (abonado, del_mes): (i64, i64) = self.conn.query_row(
            "SELECT coalesce(sum(monto), 0), coalesce(sum(substr(dia, 1, 7) = ?2), 0)
             FROM movimientos WHERE deuda_id = ?1",
            params![id, pago.format("%Y-%m").to_string()],
            |x| Ok((x.get(0)?, x.get(1)?)),
        )?;
        Ok((abonado < total && del_mes == 0).then_some(abonado))
    }

    /// Suscripciones y pagos de deudas de hoy a `dias` días, en orden de fecha.
    pub fn cobros_proximos(&self, hoy: &str, dias: i64) -> Resultado<Vec<Cobro>> {
        let Some(dia_hoy) = fecha(hoy) else {
            return Ok(Vec::new());
        };
        let cerca = |f: NaiveDate| (0..=dias).contains(&(f - dia_hoy).num_days());
        let mut lista: Vec<Cobro> = self
            .suscripciones()?
            .into_iter()
            .filter(|s| fecha(&s.proximo).is_some_and(cerca))
            .map(|s| Cobro {
                nombre: s.nombre,
                dia: s.proximo,
                monto: s.monto,
                cancelar: s.cancelar,
            })
            .collect();
        for d in self.deudas()? {
            let (Some(id), Some(f)) = (d.id, d.dia.and_then(|x| proximo_pago(dia_hoy, x))) else {
                continue;
            };
            if !cerca(f) {
                continue;
            }
            if let Some(abonado) = self.abonado_si_falta(id, d.total, f)? {
                lista.push(Cobro {
                    nombre: d.nombre,
                    dia: f.to_string(),
                    monto: d.pago.min(d.total - abonado),
                    cancelar: false,
                });
            }
        }
        lista.sort_by(|a, b| a.dia.cmp(&b.dia));
        Ok(lista)
    }

    #[allow(clippy::too_many_arguments)]
    fn avisar_una_vez(
        &self,
        tabla: &str,
        id: i64,
        cobro: NaiveDate,
        plazo: i64,
        titulo: &str,
        monto: i64,
        ahora: i64,
    ) -> Resultado<()> {
        let clave = format!("{cobro}/{plazo}");
        let n = self.conn.execute(
            &format!("UPDATE {tabla} SET ultimo_aviso = ?2 WHERE id = ?1 AND ultimo_aviso <> ?2"),
            params![id, clave],
        )?;
        if n > 0 {
            let cuerpo = format!(
                "{} el {}.",
                pesos(monto),
                tiempo::dia_mes_iso(&cobro.to_string())
            );
            self.crear_aviso(NivelAviso::Urgente, titulo, &cuerpo, None, None, ahora)?;
        }
        Ok(())
    }
}

/// Próxima vez que cae ese día del mes, contando hoy.
fn proximo_pago(hoy: NaiveDate, dia: u32) -> Option<NaiveDate> {
    let este = dia_del_mes(hoy.year(), hoy.month(), dia)?;
    if este >= hoy {
        return Some(este);
    }
    let f = hoy.checked_add_months(chrono::Months::new(1))?;
    dia_del_mes(f.year(), f.month(), dia)
}
