//! Arma el resumen del día de principio a fin: lo pide a Claude si está conectado, lo completa
//! por reglas y lo guarda. Lo usan la app y `motor run`.

use std::path::Path;
use std::time::Duration;

use crate::claude::Claude;
use crate::config::Config;
use crate::db::Db;
use crate::error::Resultado;
use crate::resumen_dia::{self, ResumenDia};
use crate::texto::sin_montos;
use crate::tiempo;

/// Ajuste con "1" si el usuario conectó Claude.
pub const AJUSTE: &str = "resumen_claude";
const ESPERA: Duration = Duration::from_secs(90);
/// ntfy corta los mensajes de más de 4096 bytes.
const MAX_CELULAR: usize = 3_000;

/// Le pide el resumen a Claude; el error es el motivo que se le dice al usuario.
pub fn con_claude(
    programa: Option<&Path>,
    modelo: &str,
    datos: &str,
) -> Result<ResumenDia, String> {
    let claude = Claude::buscar(programa).ok_or("No encontré Claude en esta computadora.")?;
    let texto = claude
        .preguntar(modelo, resumen_dia::INSTRUCCIONES, datos, ESPERA)
        .map_err(|e| {
            if claude.con_sesion() {
                format!("{e}.")
            } else {
                "La sesión de Claude caducó. Conéctala de nuevo en Ajustes.".into()
            }
        })?;
    resumen_dia::interpretar(&texto, tiempo::ahora())
        .ok_or_else(|| "Claude contestó algo que no se pudo leer.".into())
}

/// Completa y guarda lo que redactó Claude; sin él, o si falló, sale de las reglas.
pub fn terminar(
    db: &Db,
    redactado: Option<Result<ResumenDia, String>>,
    ahora: i64,
) -> Resultado<ResumenDia> {
    let r = match redactado {
        Some(Ok(r)) => r,
        otro => ResumenDia {
            nota: otro.and_then(Result::err),
            ..resumen_dia::por_reglas(db, ahora)?
        },
    };
    let r = resumen_dia::ligar(db, r)?;
    let r = resumen_dia::con_pagos(db, r, ahora)?;
    let r = resumen_dia::sin_postulaciones(db, r)?;
    resumen_dia::guardar(db, &r, ahora)?;
    Ok(r)
}

/// Todo lo anterior de una vez, para el motor.
pub fn hacer(cfg: &Config, db: &Db, ahora: i64) -> Resultado<ResumenDia> {
    let redactado = if db.ajuste(AJUSTE)?.as_deref() == Some("1") {
        let datos = resumen_dia::datos(db, ahora)?.to_string();
        let r = &cfg.resumen;
        Some(con_claude(r.programa.as_deref(), &r.modelo, &datos))
    } else {
        None
    };
    terminar(db, redactado, ahora)
}

/// Lo que lleva la notificación de la app del teléfono: todo y con montos, porque va cifrada hasta
/// él. Primero lo importante.
pub fn para_la_app(r: &ResumenDia) -> String {
    let mut texto = r.frase.clone();
    let (importante, resto): (Vec<_>, Vec<_>) = r.explicacion.iter().partition(|x| x.importante);
    for x in importante.into_iter().chain(resto) {
        texto.push_str("\n• ");
        texto.push_str(&x.texto);
    }
    texto
}

/// Lo que se manda por ntfy. El corto solo dice cuántas cosas hay; el completo agrega la
/// explicación. Ninguno lleva montos.
pub fn para_celular(r: &ResumenDia, completo: bool) -> String {
    let mut texto = r.frase.clone();
    if completo {
        for x in &r.explicacion {
            texto.push_str("\n• ");
            texto.push_str(&x.texto);
        }
    }
    sin_montos(&texto).chars().take(MAX_CELULAR).collect()
}
