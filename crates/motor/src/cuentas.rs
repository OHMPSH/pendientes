//! Cuentas de Gmail: conectar, listar, quitar y ver remitentes sin regla.

use std::io::{IsTerminal, Write};
use std::path::Path;

use pendientes_core::config::Config;
use pendientes_core::correo::gmail::Gmail;
use pendientes_core::correo::oauth;
use pendientes_core::corrida::clave_cursor;
use pendientes_core::db::{COLORES_CUENTA, Db};
use pendientes_core::{Error, Resultado, raspberry, secretos, tiempo};

use crate::comandos::abrir_navegador;
use crate::registro;

/// Remitentes que muestra `motor sin-regla`.
const REMITENTES_SIN_REGLA: usize = 20;

/// ¿Es la cuenta de trabajo (la de `[google].correo`)?
pub fn es_trabajo(cfg: &Config, correo: &str) -> bool {
    correo.eq_ignore_ascii_case(&cfg.google.correo)
}

/// Registra la cuenta de trabajo del config si aún no está (instalaciones de la Fase 1).
pub fn asegurar_trabajo(cfg: &Config, db: &Db) -> Resultado<()> {
    if !db.cuentas()?.iter().any(|c| es_trabajo(cfg, &c.correo)) {
        db.asegurar_cuenta("Trabajo", &cfg.google.correo, COLORES_CUENTA[0])?;
    }
    Ok(())
}

/// `motor login [--nombre TEXTO]`: conecta la cuenta que se elija en el navegador.
pub fn login(config: &Path, extra: &[String]) -> Resultado<()> {
    let nombre = match extra {
        [] => None,
        [bandera, valor] if bandera == "--nombre" && !valor.trim().is_empty() => {
            Some(valor.trim().to_string())
        }
        _ => {
            return Err(Error::Config {
                ruta: config.into(),
                detalle: "uso: motor login [--nombre TEXTO]".into(),
            });
        }
    };
    let cfg = Config::cargar(config)?;
    let refresh = oauth::iniciar_sesion(&cfg.google, |url| {
        println!(
            "Abriendo el navegador para iniciar sesión con Google…\nSi no se abre, copia esta dirección:\n{url}\n"
        );
        abrir_navegador(url);
    })?;
    let correo = Gmail::conectar(&cfg.google, refresh.clone(), false)?.perfil()?;
    secretos::guardar_token(&correo, &refresh)?;

    let trabajo = es_trabajo(&cfg, &correo);
    let puesto = raspberry::con_base(&cfg, |db| {
        let existe = db.cuentas()?.into_iter().find(|c| c.correo == correo);
        let por_defecto = match (&existe, trabajo) {
            (Some(c), _) => c.nombre.clone(),
            (None, true) => "Trabajo".into(),
            (None, false) => db.siguiente_nombre_personal()?,
        };
        let color = if trabajo {
            COLORES_CUENTA[0]
        } else {
            COLORES_CUENTA[db.cuentas()?.len() % COLORES_CUENTA.len()]
        };
        db.asegurar_cuenta(nombre.as_deref().unwrap_or(&por_defecto), &correo, color)?;
        db.marcar_sin_sesion(&correo, false)?;
        if let Some(n) = &nombre {
            db.renombrar_cuenta(&correo, n)?;
        }
        Ok(nombre.clone().unwrap_or(por_defecto))
    })?;
    registro::info(&format!("Cuenta conectada: {puesto} ({correo})."));
    accesos_a_la_raspberry(config, &cfg)
}

/// Los accesos cambiaron: se mandan ya, o en la siguiente conexión.
fn accesos_a_la_raspberry(config: &Path, cfg: &Config) -> Resultado<()> {
    if cfg.raspberry.is_none() {
        return Ok(());
    }
    raspberry::accesos_por_mandar(&Db::abrir(&cfg.ruta_base_datos())?)?;
    crate::comandos::sincronizar(config)
}

/// `motor cuentas`: una línea por cuenta con su sesión y su última revisión.
pub fn cuentas(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    asegurar_trabajo(&cfg, &db)?;
    for linea in lineas_cuentas(&db)? {
        println!("{linea}");
    }
    Ok(())
}

/// Resumen de las cuentas (también lo usa `motor estado`).
pub fn lineas_cuentas(db: &Db) -> Resultado<Vec<String>> {
    let mut lineas = Vec::new();
    for c in db.cuentas()? {
        let sesion = if secretos::leer_token(&c.correo).is_ok() && !db.sin_sesion(&c.correo)? {
            "con sesión"
        } else {
            "sin sesión (motor login)"
        };
        let ultima = db
            .meta_leer(&clave_cursor(&c.correo))?
            .and_then(|v| v.parse::<i64>().ok())
            .map(|t| format!(", revisada {}", tiempo::iso(t).replace('T', " ")))
            .unwrap_or_default();
        let quitada = if c.activa { "" } else { ", quitada" };
        lineas.push(format!(
            "{} <{}>: {sesion}{quitada}{ultima}",
            c.nombre, c.correo
        ));
    }
    Ok(lineas)
}

/// `motor logout [correo]`: borra la sesión y deja de revisar la cuenta.
pub fn logout(config: &Path, extra: &[String]) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let correo = extra
        .first()
        .cloned()
        .unwrap_or_else(|| cfg.google.correo.clone());
    secretos::borrar_token(&correo)?;
    match raspberry::con_base(&cfg, |db| db.quitar_cuenta(&correo)) {
        Ok(()) => registro::info(&format!(
            "Cuenta {correo} quitada; sus correos guardados se quedan."
        )),
        Err(Error::NoExiste(_)) => registro::info(&format!(
            "{correo} no estaba en las cuentas; se borró su sesión."
        )),
        Err(e) => return Err(e),
    }
    accesos_a_la_raspberry(config, &cfg)
}

/// `motor exportar-sesiones`: los accesos de las cuentas activas, en el formato que lee la
/// Raspberry. Solo hacia otro programa (`| ssh … systemd-creds encrypt`), nunca a la pantalla.
pub fn exportar_sesiones(config: &Path) -> Resultado<()> {
    let mut salida = std::io::stdout();
    if salida.is_terminal() {
        return Err(Error::Secretos(
            "los accesos no se muestran en pantalla; mándalos a otro programa con «|»".into(),
        ));
    }
    let cfg = Config::cargar(config)?;
    let db = Db::abrir_lectura(&cfg.ruta_base_datos())?;
    let correos: Vec<String> = db
        .cuentas_activas()?
        .into_iter()
        .map(|c| c.correo)
        .collect();
    salida.write_all(secretos::exportar(&correos)?.as_bytes())?;
    Ok(())
}

/// `motor sin-regla [días]`: remitentes frecuentes sin regla, para escribir reglas nuevas.
pub fn sin_regla(config: &Path, extra: &[String]) -> Resultado<()> {
    let dias: i64 = match extra.first() {
        None => 30,
        Some(t) => t
            .parse()
            .ok()
            .filter(|d| *d > 0)
            .ok_or_else(|| Error::Config {
                ruta: config.into(),
                detalle: format!("«{t}» no es un número de días"),
            })?,
    };
    let cfg = Config::cargar(config)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    let lista =
        db.remitentes_sin_regla(tiempo::ahora() - dias * 24 * 3600, REMITENTES_SIN_REGLA)?;
    if lista.is_empty() {
        println!("No hay correos sin regla en los últimos {dias} días.");
        return Ok(());
    }
    println!("Remitentes sin regla en los últimos {dias} días:");
    for (remitente, n) in lista {
        println!("{n:>4}  {remitente}");
    }
    println!("Agrega reglas para los que te interesen en reglas.toml.");
    Ok(())
}

/// Error de una corrida en la que ninguna cuenta se conectó: el primero que no sea de
/// sesión (p. ej. sin red), para no pedir un inicio de sesión que no hace falta.
pub fn error_sin_cuentas(fallos: Vec<Error>) -> Error {
    fallos
        .into_iter()
        .find(|e| !matches!(e, Error::SinSesion))
        .unwrap_or(Error::SinSesion)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sin_red_no_se_reporta_como_sin_sesion() {
        let e = error_sin_cuentas(vec![Error::SinSesion, Error::Google("sin red".into())]);
        assert!(matches!(e, Error::Google(m) if m == "sin red"));
    }

    #[test]
    fn todas_sin_sesion_es_sin_sesion() {
        assert!(matches!(
            error_sin_cuentas(vec![Error::SinSesion, Error::SinSesion]),
            Error::SinSesion
        ));
    }
}
