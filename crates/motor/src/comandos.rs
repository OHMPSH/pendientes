//! Implementación de cada subcomando.

use std::path::Path;

use pendientes_core::avisos::ntfy;
use pendientes_core::calendario::google::GoogleCalendar;
use pendientes_core::config::{AvisoResumen, Config};
use pendientes_core::correo::gmail::Gmail;
use pendientes_core::correo::google::ClienteGoogle;
use pendientes_core::corrida::CuentaFuente;
use pendientes_core::db::Db;
use pendientes_core::modelo::NivelAviso;
use pendientes_core::reglas::MotorReglas;
use pendientes_core::{Error, Resultado, corrida, navegador, redactar, secretos, texto, tiempo};

use crate::{cuentas, notificar, registro};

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

pub fn run(config: &Path) -> Resultado<()> {
    corrida_completa(config, true)
}

/// Una corrida, el resumen del día y su aviso al celular. Lo llama systemd en la Raspberry a la
/// hora fijada. Si el correo falla, el resumen se hace con lo que ya hay.
pub fn resumen(config: &Path) -> Resultado<()> {
    if let Err(e) = corrida_completa(config, true) {
        registro::error(&format!("{e}"));
    }
    let cfg = Config::cargar(config)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    let r = redactar::hacer(&cfg, &db, tiempo::ahora())?;
    if let Some(nota) = &r.nota {
        registro::error(nota);
    }
    registro::info("Resumen del día listo.");
    let Some(tema) = &cfg.avisos.ntfy_tema else {
        return Ok(());
    };
    if cfg.avisos.resumen == AvisoResumen::No {
        return Ok(());
    }
    let completo = cfg.avisos.resumen == AvisoResumen::Completo;
    let mensaje = ntfy::mensaje_resumen(tema, &redactar::para_celular(&r, completo));
    ntfy::publicar(&cfg.avisos.ntfy_servidor, &mensaje)
}

/// Vuelve a revisar los últimos días con las reglas actuales: respalda la base,
/// empieza una nueva y no muestra notificaciones de correos viejos.
pub fn reprocesar(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let db = cfg.ruta_base_datos();
    // Las cuentas conectadas y lo elegido en sus calendarios pasan a la base nueva.
    let (cuentas_previas, calendarios_previos) = if db.exists() {
        let anterior = Db::abrir(&db)?;
        (anterior.cuentas()?, anterior.todos_los_calendarios()?)
    } else {
        Default::default()
    };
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
    let nueva = Db::abrir(&db)?;
    nueva.copiar_cuentas(&cuentas_previas)?;
    nueva.copiar_calendarios(&calendarios_previos)?;
    drop(nueva);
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
    cuentas::asegurar_trabajo(&cfg, &db)?;

    // Antes de conectar: los cobros no dependen del correo.
    let hoy = tiempo::dia_local();
    db.registrar_cobros(&hoy)?;
    db.avisar_cobros(&hoy, tiempo::ahora())?;

    // Conectar cada cuenta activa; las que no tienen sesión se anotan y se avisa.
    let mut errores_previos = Vec::new();
    let mut fallos = Vec::new();
    let mut conectadas = Vec::new();
    for c in db.cuentas_activas()? {
        let trabajo = cuentas::es_trabajo(&cfg, &c.correo);
        let cliente = secretos::leer_token(&c.correo)
            .and_then(|refresh| ClienteGoogle::conectar(&cfg.google, refresh));
        match cliente {
            Ok(g) => conectadas.push((
                c,
                trabajo,
                Gmail::nuevo(g.clone(), !trabajo),
                GoogleCalendar::nuevo(g),
            )),
            Err(Error::SinSesion) => {
                avisar_sin_sesion(&c.nombre);
                db.marcar_sin_sesion(&c.correo, true)?;
                errores_previos.push(format!("{}: sin sesión", c.nombre));
                fallos.push(Error::SinSesion);
            }
            Err(e) => {
                errores_previos.push(format!("{}: {e}", c.nombre));
                fallos.push(e);
            }
        }
    }
    if conectadas.is_empty() {
        for e in &errores_previos {
            registro::error(e);
        }
        return Err(cuentas::error_sin_cuentas(fallos));
    }
    let mut lista: Vec<CuentaFuente> = conectadas
        .iter_mut()
        .map(|(c, trabajo, gmail, agenda)| CuentaFuente {
            cuenta: c.clone(),
            trabajo: *trabajo,
            fuente: gmail,
            calendario: Some(agenda),
        })
        .collect();

    let r = corrida::ejecutar(
        &cfg,
        &db,
        &reglas,
        &mut lista,
        errores_previos,
        tiempo::ahora(),
    )?;
    for nombre in &r.sin_sesion {
        avisar_sin_sesion(nombre);
    }
    registro::info(&format!(
        "Corrida: {} correos nuevos, {} acciones, {} cierres escritos en el Excel, {} por revisar, {} sin coincidencia, {} eventos de calendario{}",
        r.correos_nuevos,
        r.acciones,
        r.cambios_excel_aplicados,
        r.revisar,
        r.sin_coincidencia,
        r.eventos_calendario,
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
        .map(|a| notificar::Aviso {
            titulo: a.titulo.clone(),
            cuerpo: a.cuerpo.clone(),
            enlace: a
                .evento_id
                .and_then(|id| db.enlace_gmail(id).ok())
                .unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    let en_pantalla = notificar::urgentes(&pares);
    // Al celular: un fallo de red solo se registra, la corrida sigue.
    if let Some(tema) = &cfg.avisos.ntfy_tema {
        for a in &pares {
            // Los montos del presupuesto no salen de la computadora.
            let cuerpo = if a.enlace.is_empty() {
                "Los detalles están en Pendientes."
            } else {
                &texto::sin_montos(&a.cuerpo)
            };
            let titulo = texto::sin_montos(&a.titulo);
            if let Err(e) = ntfy::enviar(&cfg.avisos.ntfy_servidor, tema, &titulo, cuerpo) {
                registro::error(&format!("{e}"));
            }
        }
    }
    db.marcar_avisos_notificados(&avisos.iter().map(|a| a.id).collect::<Vec<_>>())?;
    // Al final, para no retrasar nada: el clic en una notificación abre su correo.
    en_pantalla.atender_clics(|url| {
        if let Err(e) = navegador::abrir(url, cfg.enlaces.navegador.as_deref()) {
            registro::error(&format!("no se pudo abrir el correo: {e}"));
        }
    });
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
    println!("Cuentas de Gmail:");
    for linea in cuentas::lineas_cuentas(&db)? {
        println!("  {linea}");
    }
    Ok(())
}

/// Aviso de Windows cuando una cuenta perdió la sesión.
fn avisar_sin_sesion(nombre: &str) {
    notificar::mostrar(
        "Pendientes",
        &format!("La sesión de {nombre} caducó. Conéctala de nuevo en Ajustes."),
    );
}

/// Abre una URL o un archivo con el programa predeterminado.
pub fn abrir_navegador(url: &str) {
    let r = navegador::abrir(url, None);
    if let Err(e) = r {
        registro::error(&format!("no se pudo abrir el navegador: {e}"));
    }
}
