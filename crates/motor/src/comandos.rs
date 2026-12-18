//! Implementación de cada subcomando.

use std::path::Path;

use pendientes_core::avisos::ntfy;
use pendientes_core::config::Config;
use pendientes_core::correo::gmail::Gmail;
use pendientes_core::correo::oauth;
use pendientes_core::db::Db;
use pendientes_core::modelo::NivelAviso;
use pendientes_core::reglas::MotorReglas;
use pendientes_core::{Error, Resultado, corrida, secretos, tiempo};

use crate::{notificar, registro};

const CONFIG_EJEMPLO: &str = include_str!("../../../config.ejemplo.toml");
const REGLAS: &str = include_str!("../../../reglas.toml");

/// Crea config.toml y reglas.toml junto a la ruta indicada si no existen.
pub fn init(config: &Path) -> Resultado<()> {
    let carpeta = config.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(carpeta).map_err(|e| Error::archivo(carpeta, e))?;
    for (ruta, contenido) in [
        (config.to_path_buf(), CONFIG_EJEMPLO),
        (carpeta.join("reglas.toml"), REGLAS),
    ] {
        if ruta.exists() {
            registro::info(&format!("ya existe, no se toca: {}", ruta.display()));
        } else {
            std::fs::write(&ruta, contenido).map_err(|e| Error::archivo(&ruta, e))?;
            registro::info(&format!("creado: {}", ruta.display()));
        }
    }
    registro::info(
        "Edita config.toml (datos de Google y ruta del Excel) y luego ejecuta: motor login",
    );
    Ok(())
}

pub fn login(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let refresh = oauth::iniciar_sesion(&cfg.google, |url| {
        println!(
            "Abriendo el navegador para iniciar sesión con Google…\nSi no se abre, copia esta dirección:\n{url}\n"
        );
        abrir_navegador(url);
    })?;
    secretos::guardar_token(&cfg.google.correo, &refresh)?;
    registro::info(&format!(
        "Sesión guardada para {}. Ya puedes ejecutar: motor run",
        cfg.google.correo
    ));
    Ok(())
}

pub fn logout(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    secretos::borrar_token(&cfg.google.correo)?;
    registro::info("Sesión de Google borrada.");
    Ok(())
}

pub fn run(config: &Path) -> Resultado<()> {
    corrida_completa(config, true)
}

/// Vuelve a revisar los últimos días con las reglas actuales: respalda la base,
/// empieza una nueva y no muestra notificaciones de correos viejos.
pub fn reprocesar(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let db = cfg.ruta_base_datos();
    if db.exists() {
        let respaldo = db.with_extension(format!("db.respaldo-{}", tiempo::ahora()));
        std::fs::rename(&db, &respaldo).map_err(|e| Error::archivo(&db, e))?;
        for extra in ["db-wal", "db-shm"] {
            let _ = std::fs::remove_file(db.with_extension(extra));
        }
        registro::info(&format!(
            "Base anterior respaldada en {}",
            respaldo.display()
        ));
    }
    corrida_completa(config, false)
}

/// Manda un aviso de prueba al celular por ntfy.
pub fn probar_aviso(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let Some(tema) = &cfg.avisos.ntfy_tema else {
        return Err(Error::Aviso(
            "falta ntfy_tema en la sección [avisos] de config.toml".into(),
        ));
    };
    ntfy::enviar(
        &cfg.avisos.ntfy_servidor,
        tema,
        "Pendientes: prueba",
        "Si ves esto, los avisos urgentes llegarán a tu celular.",
    )?;
    registro::info(&format!("Aviso de prueba enviado al tema «{tema}»."));
    Ok(())
}

/// Abre el Excel con el programa predeterminado.
pub fn excel(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    if !cfg.excel.ruta.exists() {
        return Err(Error::archivo(
            &cfg.excel.ruta,
            std::io::Error::from(std::io::ErrorKind::NotFound),
        ));
    }
    abrir_navegador(&cfg.excel.ruta.to_string_lossy());
    Ok(())
}

fn corrida_completa(config: &Path, notificar_urgentes: bool) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let ruta_reglas = cfg.ruta_reglas();
    let texto =
        std::fs::read_to_string(&ruta_reglas).map_err(|e| Error::archivo(&ruta_reglas, e))?;
    let reglas = MotorReglas::desde_toml(&texto)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;

    let refresh = match secretos::leer_token(&cfg.google.correo) {
        Err(Error::SinSesion) => {
            notificar::mostrar(
                "Pendientes",
                "No hay sesión de Google. Ejecuta: motor login",
            );
            return Err(Error::SinSesion);
        }
        otro => otro?,
    };
    let mut gmail = match Gmail::conectar(&cfg.google, refresh) {
        Err(Error::SinSesion) => {
            notificar::mostrar(
                "Pendientes",
                "La sesión de Google caducó. Ejecuta: motor login",
            );
            return Err(Error::SinSesion);
        }
        otro => otro?,
    };

    let r = corrida::ejecutar(&cfg, &db, &reglas, &mut gmail, tiempo::ahora())?;
    registro::info(&format!(
        "Corrida: {} correos nuevos, {} acciones, {} cierres escritos en el Excel, {} por revisar, {} sin coincidencia{}",
        r.correos_nuevos,
        r.acciones,
        r.cambios_excel_aplicados,
        r.revisar,
        r.sin_coincidencia,
        if r.excel_bloqueado {
            "; Excel abierto: cambios en espera"
        } else {
            ""
        }
    ));
    for e in &r.errores {
        registro::error(e);
    }

    let avisos = db.avisos_sin_notificar(NivelAviso::Urgente)?;
    if !notificar_urgentes {
        db.marcar_avisos_notificados(&avisos.iter().map(|a| a.id).collect::<Vec<_>>())?;
        return Ok(());
    }
    let pares = avisos
        .iter()
        .map(|a| (a.titulo.clone(), a.cuerpo.clone()))
        .collect::<Vec<_>>();
    notificar::urgentes(&pares);
    // Al celular: un fallo de red solo se registra, la corrida sigue.
    if let Some(tema) = &cfg.avisos.ntfy_tema {
        for (titulo, cuerpo) in &pares {
            if let Err(e) = ntfy::enviar(&cfg.avisos.ntfy_servidor, tema, titulo, cuerpo) {
                registro::error(&format!("{e}"));
            }
        }
    }
    db.marcar_avisos_notificados(&avisos.iter().map(|a| a.id).collect::<Vec<_>>())?;
    Ok(())
}

pub fn estado(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    match db.ultima_ejecucion()? {
        Some((inicio, estado, detalle)) => {
            println!("Última corrida: {inicio} — {estado}");
            if !detalle.is_empty() {
                println!("  {detalle}");
            }
        }
        None => println!("Todavía no hay corridas."),
    }
    let vacantes = db.vacantes()?;
    let activas = vacantes
        .iter()
        .filter(|v| v.activa && v.fila_excel.is_some())
        .count();
    println!(
        "Vacantes en el Excel: {} ({activas} activas)",
        vacantes.iter().filter(|v| v.fila_excel.is_some()).count()
    );
    println!("Pendientes abiertos: {}", db.pendientes_abiertos()?);
    println!(
        "Cambios al Excel en espera: {}",
        db.cambios_excel_pendientes()?.len()
    );
    for (resultado, n) in db.conteo_eventos()? {
        println!("Correos {resultado}: {n}");
    }
    let sesion = secretos::leer_token(&cfg.google.correo).is_ok();
    println!(
        "Sesión de Google: {}",
        if sesion {
            "guardada"
        } else {
            "no (ejecuta motor login)"
        }
    );
    Ok(())
}

/// Abre una URL o un archivo con el programa predeterminado.
fn abrir_navegador(url: &str) {
    #[cfg(windows)]
    let r = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    if let Err(e) = r {
        registro::error(&format!("no se pudo abrir el navegador: {e}"));
    }
}
