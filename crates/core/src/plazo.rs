//! Postulaciones sin respuesta: pasado el plazo elegido en Ajustes sin ningún correo, se dan
//! por rechazadas y se anotan en el Excel igual que un cierre que llega por correo.

use crate::db::Db;
use crate::error::Resultado;
use crate::modelo::Estado;
use crate::tiempo::{dia_mes, iso};
use crate::trabajo::preferencias;

/// Plazo si no se ha elegido otro.
pub const DIAS: u32 = 30;

/// Cuántas llevan más de `dias` sin respuesta (0 días = plazo apagado).
pub fn vencidas(db: &Db, dias: u32, ahora: i64) -> Resultado<Vec<i64>> {
    if dias == 0 {
        return Ok(Vec::new());
    }
    db.sin_respuesta_desde(&iso(ahora - i64::from(dias) * 24 * 3600))
}

/// Rechaza las vencidas y deja su cambio en espera para el Excel. Devuelve cuántas fueron.
pub fn rechazar_vencidas(db: &Db, ahora: i64) -> Resultado<usize> {
    let dias = preferencias(db)?.dias_sin_respuesta;
    let nota = format!("[{}] Sin respuesta en {dias} días", dia_mes(ahora));
    let mut n = 0;
    for id in vencidas(db, dias, ahora)? {
        if db.aplicar_estado(id, Estado::Rechazado, "plazo", None, ahora)? {
            db.encolar_cambio_excel(id, Estado::Rechazado.como_texto(), &nota, ahora)?;
            n += 1;
        }
    }
    Ok(n)
}
