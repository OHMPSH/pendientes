//! Lee los calendarios de una cuenta y deja la base igual que Google.

use super::FuenteCalendario;
use crate::db::{Cuenta, Db};
use crate::error::{Error, Resultado};
use crate::reglas::MotorReglas;

const DIA: i64 = 86_400;
/// Días que se leen hacia atrás y hacia adelante.
const DIAS_ANTES: i64 = 60;
const DIAS_DESPUES: i64 = 180;

/// Actualiza los calendarios y eventos de `cuenta`; devuelve cuántos eventos leyó.
/// Si un calendario falla conserva lo que tenía, siguen los demás y al final se devuelve
/// el primer error.
pub fn sincronizar(
    db: &Db,
    reglas: &MotorReglas,
    cuenta: &Cuenta,
    trabajo: bool,
    fuente: &mut dyn FuenteCalendario,
    ahora: i64,
) -> Resultado<usize> {
    let grupo = if trabajo { "trabajo" } else { "personal" };
    let calendarios = db.guardar_calendarios(cuenta.id, grupo, &fuente.calendarios()?)?;
    let (desde, hasta) = (ahora - DIAS_ANTES * DIA, ahora + DIAS_DESPUES * DIA);
    let mut leidos = 0;
    let mut primer_error = None;
    for c in calendarios.iter().filter(|c| c.visible) {
        match fuente.eventos(&c.google_id, desde, hasta) {
            Ok(eventos) => {
                leidos += eventos.len();
                let marcados: Vec<_> = eventos
                    .into_iter()
                    .map(|e| {
                        let postulacion = reglas.es_postulacion_en_calendario(&e.titulo);
                        (e, postulacion)
                    })
                    .collect();
                db.reemplazar_eventos(c.id, &marcados, ahora)?;
            }
            // Estos fallarían igual en los demás calendarios.
            Err(
                e @ (Error::SinSesion | Error::CalendarioSinPermiso | Error::CalendarioApagado),
            ) => return Err(e),
            Err(e) => primer_error = primer_error.or(Some(e)),
        }
    }
    primer_error.map_or(Ok(leidos), Err)
}
