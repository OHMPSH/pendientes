//! Horas del resumen automático. Las revisa cada corrida: el motor corre a cada hora en punto y
//! media, así que solo se pueden elegir esas. Una hora que se pasó (computadora apagada) se hace
//! en la siguiente corrida del mismo día, y solo la más reciente.

use crate::db::Db;
use crate::error::Resultado;
use crate::tiempo::iso;

const AJUSTE: &str = "horas_resumen";
const POR_DEFECTO: &str = "07:00,13:00,21:00";
/// Última hora con resumen automático ("2026-12-25T13:00").
const HECHO: &str = "resumen_auto";
/// Cuándo se cambiaron las horas: las anteriores a ese momento ya no cuentan.
const DESDE: &str = "resumen_auto_desde";
/// Última hora que se avisó en esta pantalla; es de cada computadora.
const EN_PANTALLA: &str = "resumen_en_pantalla";

fn minuto(epoch: i64) -> String {
    iso(epoch).chars().take(16).collect()
}

/// En punto o y media, de 7:00 a 23:00, que es cuando corre el motor.
pub fn valida(hora: &str) -> bool {
    matches!(hora.split_once(':'), Some((h, "00" | "30")) if h.len() == 2
        && h.parse::<u8>().is_ok_and(|h| (7..=23).contains(&h)))
        && hora != "23:30"
}

/// Horas elegidas, en orden; vacío si se apagó.
pub fn horas(db: &Db) -> Resultado<Vec<String>> {
    let texto = db.ajuste(AJUSTE)?.unwrap_or_else(|| POR_DEFECTO.into());
    let horas = texto.split(',').filter(|h| valida(h));
    Ok(horas.map(str::to_string).collect())
}

/// Guarda las horas. Las que ya pasaron hoy no disparan un resumen atrasado.
pub fn fijar(db: &Db, nuevas: &[String], ahora: i64) -> Resultado<()> {
    let mut nuevas = nuevas.to_vec();
    nuevas.sort();
    nuevas.dedup();
    if nuevas == horas(db)? {
        return Ok(());
    }
    db.fijar_ajuste(AJUSTE, &nuevas.join(","))?;
    db.meta_escribir(DESDE, &minuto(ahora))
}

/// La hora de hoy que ya llegó y todavía no tiene resumen.
pub fn toca(db: &Db, ahora: i64) -> Resultado<Option<String>> {
    let ahora = minuto(ahora);
    let ultima = horas(db)?
        .into_iter()
        .map(|h| format!("{}T{h}", &ahora[..10]))
        .rfind(|m| *m <= ahora);
    let Some(momento) = ultima else {
        return Ok(None);
    };
    for clave in [HECHO, DESDE] {
        if db.meta_leer(clave)?.is_some_and(|m| m >= momento) {
            return Ok(None);
        }
    }
    Ok(Some(momento))
}

pub fn hecho(db: &Db, momento: &str) -> Resultado<()> {
    db.meta_escribir(HECHO, momento)
}

/// ¿Ya pasaron dos horas? Entonces no se sigue intentando mandarlo al celular.
pub fn muy_tarde(momento: &str, ahora: i64) -> bool {
    minuto(ahora - 2 * 3_600).as_str() >= momento
}

/// El resumen automático de hoy que falta avisar en esta pantalla, y lo da por avisado.
pub fn por_mostrar(db: &Db, ahora: i64) -> Resultado<Option<String>> {
    let Some(momento) = db.meta_leer(HECHO)? else {
        return Ok(None);
    };
    if momento[..10] != minuto(ahora)[..10] || db.meta_leer(EN_PANTALLA)?.as_ref() == Some(&momento)
    {
        return Ok(None);
    }
    db.meta_escribir(EN_PANTALLA, &momento)?;
    Ok(Some(momento))
}

/// Título del aviso según la hora ("2026-12-25T13:00").
pub fn titulo(momento: &str) -> &'static str {
    match momento.get(11..13).and_then(|h| h.parse::<u8>().ok()) {
        Some(..12) => "Resumen de la mañana",
        Some(12..19) => "Resumen de la tarde",
        _ => "Resumen de la noche",
    }
}
