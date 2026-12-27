//! Implementación de cada subcomando.

use std::path::Path;

use pendientes_core::avisos::{ntfy, push};
use pendientes_core::calendario::google::GoogleCalendar;
use pendientes_core::claude::Claude;
use pendientes_core::config::{AvisoResumen, Config};
use pendientes_core::correo::gmail::Gmail;
use pendientes_core::correo::google::ClienteGoogle;
use pendientes_core::corrida::CuentaFuente;
use pendientes_core::db::{Aviso, Db};
use pendientes_core::mcp::{es_de_acceso, sin_digitos};
use pendientes_core::modelo::NivelAviso;
use pendientes_core::raspberry::{self, Raspberry, fallas};
use pendientes_core::reglas::MotorReglas;
use pendientes_core::resumen_dia::{self, ResumenDia};
use pendientes_core::{
    Error, Resultado, corrida, horario, navegador, redactar, secretos, texto, tiempo,
};

use crate::{celular, cuentas, notificar, registro};

const CONFIG_EJEMPLO: &str = include_str!("../../../config.ejemplo.toml");
/// Hasta qué aviso se ha mostrado en esta pantalla; es de cada computadora.
const EN_PANTALLA: &str = "avisos_en_pantalla";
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

/// Con `[raspberry]` en config.toml, esta computadora solo se pone al día con ella; el correo lo
/// revisa aquí si no la encuentra.
pub fn run(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    match &cfg.raspberry {
        Some(r) if ponerse_al_dia(&cfg, r, false)? => resumen_en_pantalla(&cfg, true),
        _ => corrida_y_resumen(config, &cfg),
    }
}

/// `motor sincronizar`: igual, pero sin revisar el correo aquí si no la encuentra.
pub fn sincronizar(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    if let Some(r) = &cfg.raspberry
        && ponerse_al_dia(&cfg, r, false)?
    {
        // La app está abierta y espera a que esto termine: no hace falta atender el clic.
        resumen_en_pantalla(&cfg, false)?;
    }
    Ok(())
}

/// `motor revisar-ahora`: lo pide el usuario. La Raspberry revisa el correo en ese momento.
pub fn revisar_ahora(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    match &cfg.raspberry {
        Some(r) if ponerse_al_dia(&cfg, r, true)? => resumen_en_pantalla(&cfg, true),
        _ => corrida_y_resumen(config, &cfg),
    }
}

/// Revisa el correo y, si ya es una de las horas elegidas, hace el resumen y lo avisa.
fn corrida_y_resumen(config: &Path, cfg: &Config) -> Resultado<()> {
    let corrida = corrida_completa(config, true);
    copiar_fallas(&Db::abrir(&cfg.ruta_base_datos())?);
    resumen_si_toca(cfg)?;
    resumen_en_pantalla(cfg, true)?;
    corrida
}

fn resumen_si_toca(cfg: &Config) -> Resultado<()> {
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    let ahora = tiempo::ahora();
    let Some(momento) = horario::toca(&db, ahora)? else {
        return Ok(());
    };
    let r = redactar::hacer(cfg, &db, ahora)?;
    if let Some(nota) = &r.nota {
        registro::error(nota);
    }
    if let Err(e) = resumen_al_celular(cfg, &r, &momento) {
        registro::error(&e.to_string());
        if !horario::muy_tarde(&momento, ahora) {
            // Sin internet: se vuelve a intentar en la siguiente corrida.
            return Ok(());
        }
    }
    horario::hecho(&db, &momento)?;
    registro::info(&format!("{} listo.", horario::titulo(&momento)));
    Ok(())
}

/// Lo manda si no salió ya desde la otra computadora. El id es la hora que tocaba, igual en las dos.
fn resumen_al_celular(cfg: &Config, r: &ResumenDia, momento: &str) -> Resultado<()> {
    if cfg.avisos.resumen == AvisoResumen::No {
        return Ok(());
    }
    let id = ntfy::id_de(&["resumen", momento]);
    let en_la_app = celular::avisar(
        cfg,
        &push::Mensaje {
            id: &id,
            titulo: horario::titulo(momento),
            cuerpo: &redactar::para_la_app(r),
        },
    );
    por_cualquiera(en_la_app, resumen_por_ntfy(cfg, r, momento, &id))
}

/// Mientras conviven la app y ntfy basta con que salga por uno: repetirlo por el otro sobra.
fn por_cualquiera(app: Resultado<bool>, ntfy: Resultado<()>) -> Resultado<()> {
    match (app, ntfy) {
        (Ok(true), Err(e)) => {
            registro::error(&e.to_string());
            Ok(())
        }
        (Err(e), otro) => {
            registro::error(&e.to_string());
            otro
        }
        (Ok(_), otro) => otro,
    }
}

fn resumen_por_ntfy(cfg: &Config, r: &ResumenDia, momento: &str, id: &str) -> Resultado<()> {
    let Some(tema) = &cfg.avisos.ntfy_tema else {
        return Ok(());
    };
    let servidor = &cfg.avisos.ntfy_servidor;
    if ntfy::recientes(servidor, tema).is_ok_and(|ya| ya.iter().any(|x| x == id)) {
        return Ok(());
    }
    let texto = redactar::para_celular(r, cfg.avisos.resumen == AvisoResumen::Completo);
    let titulo = horario::titulo(momento);
    ntfy::publicar(servidor, &ntfy::mensaje_resumen(tema, id, titulo, &texto))
}

/// Avisa en la laptop del último resumen automático, lo haya hecho ella o la Raspberry.
/// El clic abre la app.
fn resumen_en_pantalla(cfg: &Config, atender: bool) -> Resultado<()> {
    if !cfg!(windows) {
        return Ok(());
    }
    let ahora = tiempo::ahora();
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    let Some(momento) = horario::por_mostrar(&db, ahora)? else {
        return Ok(());
    };
    let Some(r) = resumen_dia::guardado(&db, ahora)? else {
        return Ok(());
    };
    drop(db);
    let en_pantalla = notificar::urgentes(&[notificar::Aviso {
        titulo: horario::titulo(&momento).into(),
        cuerpo: redactar::para_celular(&r, false),
        enlace: "app".into(),
    }]);
    if atender {
        en_pantalla.atender_clics(|_| {
            let app = std::env::current_exe().map(|e| e.with_file_name("pendientes-app.exe"));
            if let Err(e) = app.and_then(|a| std::process::Command::new(a).spawn()) {
                registro::error(&format!("no se pudo abrir la app: {e}"));
            }
        });
    }
    Ok(())
}

/// Devuelve false si la Raspberry no contestó y toca que trabaje esta computadora.
fn ponerse_al_dia(cfg: &Config, r: &Raspberry, revisar: bool) -> Resultado<bool> {
    let ahora = tiempo::ahora();
    // Lo que ya se mostró aquí mientras trabajó sola.
    let vistos: Vec<_> = {
        let db = Db::abrir(&cfg.ruta_base_datos())?;
        if raspberry::trabaja_sola(&db)? {
            let avisos = db.avisos_desde(NivelAviso::Urgente, "")?;
            avisos.into_iter().map(que_es).collect()
        } else {
            Vec::new()
        }
    };
    let hecho = raspberry::revisar(cfg, r, revisar, ahora, |e| registro::error(&e.to_string()))?;
    let Some(x) = hecho else {
        registro::info("Sin conexión con la Raspberry: trabaja esta computadora.");
        return Ok(false);
    };
    registro::info(&format!(
        "Al día con la Raspberry; {} cierres escritos en el Excel.",
        x.cambios_excel_aplicados
    ));
    for e in &x.errores {
        registro::error(e);
    }
    celular::refrescar(r);
    mostrar_los_de_la_raspberry(cfg, &vistos, ahora)?;
    Ok(true)
}

/// Correo, título y texto: iguales en las dos computadoras.
type QueEs = (Option<String>, String, String);

fn que_es(a: Aviso) -> QueEs {
    (a.gmail_id, a.titulo, a.cuerpo)
}

/// Los avisos urgentes que creó la Raspberry también salen en esta pantalla, una vez.
fn mostrar_los_de_la_raspberry(cfg: &Config, vistos: &[QueEs], ahora: i64) -> Resultado<()> {
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    let Some(desde) = db.meta_leer(EN_PANTALLA)? else {
        // La primera vez solo se anota desde cuándo.
        return db.meta_escribir(EN_PANTALLA, &tiempo::iso(ahora));
    };
    let avisos = db.avisos_desde(NivelAviso::Urgente, &desde)?;
    let Some(ultimo) = avisos.iter().map(|a| &a.creado_en).max() else {
        return Ok(());
    };
    db.meta_escribir(EN_PANTALLA, ultimo)?;
    let avisos: Vec<_> = avisos
        .into_iter()
        .filter(|a| !vistos.contains(&que_es(a.clone())))
        .collect();
    let en_pantalla = notificar::urgentes(&para_mostrar(&db, &avisos));
    drop(db);
    abrir_los_pulsados(cfg, en_pantalla);
    Ok(())
}

fn para_mostrar(db: &Db, avisos: &[Aviso]) -> Vec<notificar::Aviso> {
    avisos
        .iter()
        .map(|a| notificar::Aviso {
            titulo: a.titulo.clone(),
            cuerpo: a.cuerpo.clone(),
            enlace: a
                .evento_id
                .and_then(|id| db.enlace_gmail(id).ok())
                .unwrap_or_default(),
        })
        .collect()
}

/// El clic en una notificación abre su correo.
fn abrir_los_pulsados(cfg: &Config, en_pantalla: notificar::EnPantalla) {
    en_pantalla.atender_clics(|url| {
        if let Err(e) = navegador::abrir(url, cfg.enlaces.navegador.as_deref()) {
            registro::error(&format!("no se pudo abrir el correo: {e}"));
        }
    });
}

/// Manda al celular los que no hayan salido ya desde la otra computadora. Un fallo de red solo
/// se registra; si no se puede comprobar, se mandan: es peor perder un aviso que repetirlo.
fn al_celular(cfg: &Config, avisos: &[Aviso]) {
    for a in avisos {
        // A la app va completo; los códigos de acceso, nunca.
        let limpio = |t: &str| {
            if es_de_acceso(&a.titulo) || es_de_acceso(&a.cuerpo) {
                sin_digitos(t)
            } else {
                t.to_string()
            }
        };
        let m = push::Mensaje {
            id: &id_aviso(a),
            titulo: &limpio(&a.titulo),
            cuerpo: &limpio(&a.cuerpo),
        };
        if let Err(e) = celular::avisar(cfg, &m) {
            registro::error(&e.to_string());
        }
    }
    por_ntfy(cfg, avisos);
}

/// Igual en la laptop y en la Raspberry.
fn id_aviso(a: &Aviso) -> String {
    let clave = match &a.gmail_id {
        Some(g) => g.as_str(),
        None => a.creado_en.get(..10).unwrap_or_default(),
    };
    ntfy::id_de(&[clave, &a.titulo, &a.cuerpo])
}

fn por_ntfy(cfg: &Config, avisos: &[Aviso]) {
    let Some(tema) = cfg.avisos.ntfy_tema.as_ref().filter(|_| !avisos.is_empty()) else {
        return;
    };
    let servidor = &cfg.avisos.ntfy_servidor;
    let ya = ntfy::recientes(servidor, tema).unwrap_or_else(|e| {
        registro::error(&format!("no se pudo ver qué avisos ya salieron: {e}"));
        Vec::new()
    });
    for a in avisos {
        // Los montos no salen por ntfy.
        let cuerpo = match &a.gmail_id {
            Some(_) => texto::sin_montos(&a.cuerpo),
            None => "Los detalles están en Pendientes.".into(),
        };
        let id = id_aviso(a);
        if ya.contains(&id) {
            continue;
        }
        let titulo = texto::sin_montos(&a.titulo);
        if let Err(e) = ntfy::enviar(servidor, tema, &id, &titulo, &cuerpo) {
            registro::error(&format!("{e}"));
        }
    }
}

/// `motor redactar`: revisa el correo y rehace el resumen, sin mandarlo al celular. Lo pide la
/// app de la laptop.
pub fn redactar(config: &Path) -> Resultado<()> {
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
    Ok(())
}

/// `motor claude`: si Claude tiene sesión en esta computadora, para la app de la laptop.
pub fn claude(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    println!(
        "{}",
        match Claude::buscar(cfg.resumen.programa.as_deref()) {
            Some(c) if c.con_sesion() => "conectado",
            Some(_) => "desconectado",
            None => "no_instalado",
        }
    );
    Ok(())
}

/// `motor estrenar-raspberry`: pasa los datos de esta computadora a la de `[raspberry]`.
pub fn estrenar_raspberry(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let Some(r) = &cfg.raspberry else {
        return Err(Error::Raspberry(
            "falta la sección [raspberry] en config.toml".into(),
        ));
    };
    r.estrenar(config, &cfg)?;
    registro::info("Base, reglas y accesos copiados a la Raspberry. Sus relojes siguen igual.");
    Ok(())
}

/// `motor intercambiar`: aplica los cambios que manda la laptop y le contesta con la base.
pub fn intercambiar(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let mut db = Db::abrir(&cfg.ruta_base_datos())?;
    copiar_fallas(&db);
    raspberry::atender(&mut db, std::io::stdin().lock(), std::io::stdout().lock())
}

/// En la Raspberry, pasa a la base las fallas que anotó su monitoreo. Un error no detiene lo demás.
fn copiar_fallas(db: &Db) {
    let Some(ruta) = fallas::archivo() else {
        return;
    };
    let r = std::fs::read_to_string(&ruta)
        .map_err(|e| Error::archivo(&ruta, e))
        .and_then(|t| fallas::copiar(db, &t, tiempo::ahora()));
    if let Err(e) = r {
        registro::error(&e.to_string());
    }
}

/// `motor aviso-falla <id>`: termina bien solo si la falla quedó guardada y salió al celular; si
/// no, el monitoreo la manda por su cuenta. Repetirlo no manda otra. Responde en unos 25 segundos
/// a lo más: puede ser el aviso de que se va a apagar por calor.
pub fn aviso_falla(config: &Path, extra: &[String]) -> Resultado<()> {
    let [id] = extra else {
        return Err(Error::Raspberry("falta el id de la falla".into()));
    };
    let cfg = Config::cargar(config)?;
    let ruta = fallas::archivo()
        .ok_or_else(|| Error::Raspberry("no hay ~/monitoreo/fallas.json".into()))?;
    let texto = std::fs::read_to_string(&ruta).map_err(|e| Error::archivo(&ruta, e))?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    fallas::copiar(&db, &texto, tiempo::ahora())?;
    let falla = fallas::todas(&db)?
        .into_iter()
        .find(|f| f.id == *id)
        .ok_or_else(|| Error::Raspberry(format!("no hay una falla con el id {id}")))?;
    if falla.avisada {
        return Ok(());
    }
    let clave = ntfy::id_de(&["falla", id]);
    let (titulo, cuerpo) = (falla.titulo(), falla.cuerpo());
    let en_la_app = celular::avisar(
        &cfg,
        &push::Mensaje {
            id: &clave,
            titulo: &titulo,
            cuerpo: &cuerpo,
        },
    );
    let por_ntfy = match &cfg.avisos.ntfy_tema {
        Some(tema) => ntfy::publicar_en(
            &cfg.avisos.ntfy_servidor,
            &ntfy::mensaje_falla(tema, &clave, &titulo, &cuerpo),
            std::time::Duration::from_secs(10),
        ),
        None if matches!(en_la_app, Ok(true)) => Ok(()),
        None => Err(Error::Aviso("no hay a dónde avisar".into())),
    };
    por_cualquiera(en_la_app, por_ntfy)?;
    fallas::marcar_avisada(&db, id)
}

/// `motor aviso-directo <id> <título> <cuerpo>`: el último recurso del monitoreo cuando
/// `aviso-falla` no pudo. No abre la base principal, solo la de los teléfonos. Lleva el mismo id
/// que `aviso-falla`: si salieron los dos, en el teléfono queda uno. Falla si a nadie le llegó.
pub fn aviso_directo(config: &Path, extra: &[String]) -> Resultado<()> {
    let [id, titulo, cuerpo] = extra else {
        return Err(Error::Aviso(
            "uso: motor aviso-directo <id> <título> <cuerpo>".into(),
        ));
    };
    let m = push::Mensaje {
        id: &ntfy::id_de(&["falla", id]),
        titulo,
        cuerpo,
    };
    if celular::avisar(&Config::cargar(config)?, &m)? {
        Ok(())
    } else {
        Err(Error::Aviso(
            "ningún teléfono tiene activadas las notificaciones".into(),
        ))
    }
}

/// Vuelve a revisar los últimos días con las reglas actuales: respalda la base,
/// empieza una nueva y no muestra notificaciones de correos viejos.
pub fn reprocesar(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    if cfg.raspberry.is_some() {
        return Err(Error::Raspberry(
            "la base principal está allá; corre ahí «motor reprocesar»".into(),
        ));
    }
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

/// Manda un aviso de prueba al celular: a la app y, si está configurado, por ntfy.
pub fn probar_aviso(config: &Path) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    let en_la_app = celular::avisar(
        &cfg,
        &push::Mensaje {
            id: "pendientes-prueba",
            titulo: "Pendientes: prueba",
            cuerpo: "Si ves esto, las notificaciones funcionan. Tócala para abrir tu resumen.",
        },
    )?;
    registro::info(if en_la_app {
        "Aviso de prueba enviado a la app del teléfono."
    } else {
        "Ningún teléfono tiene activadas las notificaciones."
    });
    let Some(tema) = &cfg.avisos.ntfy_tema else {
        return Ok(());
    };
    ntfy::enviar(
        &cfg.avisos.ntfy_servidor,
        tema,
        "pendientes-prueba",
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
    let en_pantalla = notificar::urgentes(&para_mostrar(&db, &avisos));
    if let Some(ultimo) = avisos.iter().map(|a| &a.creado_en).max() {
        db.meta_escribir(EN_PANTALLA, ultimo)?;
    }
    al_celular(&cfg, &avisos);
    db.marcar_avisos_notificados(&avisos.iter().map(|a| a.id).collect::<Vec<_>>())?;
    // Al final, para no retrasar nada.
    abrir_los_pulsados(&cfg, en_pantalla);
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
