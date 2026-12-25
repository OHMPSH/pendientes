//! Una corrida completa: sincronizar el Excel, procesar correos nuevos y aplicar
//! al Excel los cierres pendientes.

use std::collections::HashMap;

use crate::calendario::{FuenteCalendario, sincronizar};
use crate::config::Config;
use crate::correo::{CorreoEntrante, FuenteCorreo};
use crate::db::{Cuenta, Db, EventoRevisar, NuevoEvento, PendienteCorreo, Vacante};
use crate::emparejar::{Emparejamiento, emparejar};
use crate::error::{Error, Resultado};
use crate::excel::{CambioCelda, escribir_celdas, leer_hoja};
use crate::modelo::{Categoria, Estado, NivelAviso, Plataforma};
use crate::plazo::rechazar_vencidas;
use crate::reglas::{Coincidencia, MotorReglas};
use crate::texto::{normalizar, remitente_corto};
use crate::tiempo::dia_mes;
use crate::trabajo::{Criterio, es_bolsa_de_trabajo, es_recomendacion};

/// Clave vieja en `meta` con el inicio de la última corrida exitosa (segundos Unix), de
/// cuando había una sola cuenta. Solo la usa la cuenta de trabajo la primera vez.
const ULTIMA_OK: &str = "ultima_corrida_ok";
/// Días que se revisan la primera vez en una cuenta personal (por el volumen).
const DIAS_PERSONAL: i64 = 30;
/// Traslape entre corridas para no perder correos que tardan en indexarse.
const TRASLAPE: i64 = 24 * 3600;
/// Hasta cuándo atrás se pregunta qué correos ya se abrieron en Gmail.
const LEIDOS: i64 = 30 * 24 * 3600;
/// Marca en `meta`: falta releer los cierres que se guardaron sin vacante.
const RELEER: &str = "releer_cierres";
/// Caracteres del cuerpo que se guardan como extracto.
const EXTRACTO: usize = 400;

#[derive(Debug, Default, Clone)]
pub struct ResumenCorrida {
    pub correos_nuevos: usize,
    pub acciones: usize,
    pub revisar: usize,
    pub sin_coincidencia: usize,
    pub cambios_excel_aplicados: usize,
    pub excel_bloqueado: bool,
    pub errores: Vec<String>,
    /// Cuentas cuya sesión caducó durante la corrida.
    pub sin_sesion: Vec<String>,
    pub eventos_calendario: usize,
}

/// Una cuenta de Gmail con su fuente de correo, lista para revisarse.
pub struct CuentaFuente<'a> {
    pub cuenta: Cuenta,
    /// La de `[google].correo` en config.toml.
    pub trabajo: bool,
    pub fuente: &'a mut dyn FuenteCorreo,
    pub calendario: Option<&'a mut dyn FuenteCalendario>,
}

/// Clave en `meta` con el punto de partida de una cuenta.
pub fn clave_cursor(correo: &str) -> String {
    format!("{ULTIMA_OK}:{correo}")
}

/// Ejecuta una corrida sobre las cuentas dadas y la registra en `ejecuciones`.
/// `errores_previos` son las cuentas que ni siquiera se pudieron conectar.
pub fn ejecutar(
    cfg: &Config,
    db: &Db,
    reglas: &MotorReglas,
    cuentas: &mut [CuentaFuente],
    errores_previos: Vec<String>,
    ahora: i64,
) -> Resultado<ResumenCorrida> {
    let id = db.iniciar_ejecucion("run", ahora)?;
    let mut resumen = ResumenCorrida {
        errores: errores_previos,
        ..Default::default()
    };
    let resultado = correr(cfg, db, reglas, cuentas, ahora, &mut resumen);

    let (estado, detalle) = match &resultado {
        Ok(()) if resumen.errores.is_empty() && !resumen.excel_bloqueado => ("ok", String::new()),
        Ok(()) => {
            let mut d = resumen.errores.join("; ");
            if resumen.excel_bloqueado {
                d.push_str(if d.is_empty() {
                    "Excel abierto: cambios en espera"
                } else {
                    "; Excel abierto: cambios en espera"
                });
            }
            ("parcial", d)
        }
        Err(e) => ("error", e.to_string()),
    };
    let errores = resumen.errores.len() + usize::from(resultado.is_err());
    db.terminar_ejecucion(
        id,
        resumen.correos_nuevos,
        resumen.acciones,
        errores,
        estado,
        &detalle,
        crate::tiempo::ahora(),
    )?;
    resultado.map(|()| resumen)
}

fn correr(
    cfg: &Config,
    db: &Db,
    reglas: &MotorReglas,
    cuentas: &mut [CuentaFuente],
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    // 1. El Excel manda: reflejarlo en la base. Si vive en la laptop, valen las vacantes de la
    // última vez que ella las mandó.
    let hoja = if cfg.excel.remoto {
        None
    } else {
        let hoja = leer_hoja(&cfg.excel.ruta, &cfg.excel.hoja)?;
        db.sincronizar_vacantes(&hoja.filas, ahora)?;
        Some(hoja)
    };
    let vacantes = db.vacantes()?;
    // En el modo «Tengo trabajo», lo que hace que un correo de empleo interese.
    let criterio = Criterio::leer(db)?;

    let mut correo_al_dia = false;
    // 2. Correos nuevos de cada cuenta. Si una falla, se anota y siguen las demás.
    for cf in cuentas.iter_mut() {
        match revisar_cuenta(
            cfg,
            db,
            reglas,
            &vacantes,
            criterio.as_ref(),
            cf,
            ahora,
            resumen,
        ) {
            Ok(()) => {
                correo_al_dia |= cf.trabajo;
                db.meta_escribir(&clave_cursor(&cf.cuenta.correo), &ahora.to_string())?;
                db.marcar_sin_sesion(&cf.cuenta.correo, false)?;
            }
            Err(e) => {
                if matches!(e, Error::SinSesion) {
                    resumen.sin_sesion.push(cf.cuenta.nombre.clone());
                    db.marcar_sin_sesion(&cf.cuenta.correo, true)?;
                }
                resumen.errores.push(format!("{}: {e}", cf.cuenta.nombre));
                if matches!(e, Error::SinSesion) {
                    continue;
                }
            }
        }
        // Su calendario. Un fallo aquí no afecta al correo, que ya quedó guardado.
        if let Some(fuente) = cf.calendario.as_deref_mut() {
            match sincronizar(db, reglas, &cf.cuenta, cf.trabajo, fuente, ahora) {
                Ok(n) => resumen.eventos_calendario += n,
                Err(e) => anotar_error_calendario(db, &cf.cuenta, e, resumen)?,
            }
        }
    }

    // 3. Las que nadie contestó a tiempo. Sin haber leído el correo no se sabe si contestaron.
    if correo_al_dia {
        resumen.acciones += rechazar_vencidas(db, ahora)?;
    }

    // 4. Cierres pendientes → Excel (si está libre).
    if let Some(hoja) = hoja {
        aplicar_cambios_excel(
            cfg,
            db,
            &hoja.col_activa,
            &hoja.col_estado,
            &hoja.col_notas,
            ahora,
            resumen,
        )?;
    }

    Ok(())
}

fn anotar_error_calendario(
    db: &Db,
    cuenta: &Cuenta,
    e: Error,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    let nombre = &cuenta.nombre;
    let mensaje = match e {
        Error::SinSesion => {
            resumen.sin_sesion.push(nombre.clone());
            db.marcar_sin_sesion(&cuenta.correo, true)?;
            format!("{nombre}: {e}")
        }
        Error::CalendarioSinPermiso => format!(
            "No diste permiso para ver el calendario de {nombre}. Conéctala de nuevo y marca esa casilla."
        ),
        Error::CalendarioApagado => e.to_string(),
        _ => format!("Calendario de {nombre}: {e}"),
    };
    // La API apagada falla igual en todas las cuentas: se dice una vez.
    if !resumen.errores.contains(&mensaje) {
        resumen.errores.push(mensaje);
    }
    Ok(())
}

/// Procesa los correos nuevos de una cuenta desde su punto de partida.
#[allow(clippy::too_many_arguments)]
fn revisar_cuenta(
    cfg: &Config,
    db: &Db,
    reglas: &MotorReglas,
    vacantes: &[Vacante],
    criterio: Option<&Criterio>,
    cf: &mut CuentaFuente,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    let leer = |clave: &str| -> Resultado<Option<i64>> {
        Ok(db.meta_leer(clave)?.and_then(|v| v.parse::<i64>().ok()))
    };
    let mut ultima = leer(&clave_cursor(&cf.cuenta.correo))?;
    if ultima.is_none() && cf.trabajo {
        ultima = leer(ULTIMA_OK)?;
    }
    let dias = if cf.trabajo {
        i64::from(cfg.revision.dias_iniciales)
    } else {
        DIAS_PERSONAL
    };
    let desde = match ultima {
        Some(u) => u - TRASLAPE,
        None => ahora - dias * 24 * 3600,
    };
    for gmail_id in cf.fuente.listar_desde(desde)? {
        if db.existe_evento(&gmail_id)? {
            continue;
        }
        let mut correo = cf.fuente.encabezados(&gmail_id)?;
        if reglas.necesita_cuerpo(&correo.remitente, &correo.asunto)
            || (criterio.is_some()
                && !es_bolsa_de_trabajo(&correo.remitente)
                && avisaria_de_postulacion(reglas, &correo))
        {
            correo.cuerpo = Some(cf.fuente.cuerpo(&gmail_id)?);
        }
        procesar_correo(
            db,
            reglas,
            vacantes,
            criterio,
            &correo,
            cf.cuenta.id,
            ahora,
            resumen,
        )?;
        resumen.correos_nuevos += 1;
    }
    if cf.trabajo {
        releer_cierres(db, reglas, vacantes, cf, ahora, resumen)?;
    }
    // Lo que ya se abrió o se borró en Gmail deja de contar como nuevo. Se pregunta por un día
    // más de lo que se marca, para que nada del borde parezca leído sin estarlo.
    let desde = ahora - LEIDOS;
    let sin_leer = cf.fuente.sin_leer(desde - TRASLAPE)?;
    db.marcar_leidos(cf.cuenta.id, cf.trabajo, desde, &sin_leer)
}

/// ¿Una regla de postulaciones avisaría o crearía un pendiente con este correo?
fn avisaria_de_postulacion(reglas: &MotorReglas, correo: &CorreoEntrante) -> bool {
    reglas.evaluar(correo).iter().any(|c| {
        !c.ignorar
            && c.categoria == Categoria::Postulacion
            && (c.aviso.is_some() || c.pendiente.is_some())
    })
}

/// Con trabajo, una postulación solo interesa si paga más: según el Excel o, si alguien
/// escribe directo, según el correo. Los de las bolsas traen sueldos de otras vacantes.
fn interesa(k: &Criterio, vacante: Option<&Vacante>, remitente: &str, cuerpo: &str) -> bool {
    vacante.is_some_and(|v| k.paga_mas(v))
        || (!es_bolsa_de_trabajo(remitente) && k.cuerpo_paga_mas(cuerpo))
}

/// Guarda el correo y aplica sus reglas.
#[allow(clippy::too_many_arguments)]
fn procesar_correo(
    db: &Db,
    reglas: &MotorReglas,
    vacantes: &[Vacante],
    criterio: Option<&Criterio>,
    correo: &CorreoEntrante,
    cuenta_id: i64,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    let coincidencias = reglas.evaluar(correo);
    // Categoría y fecha límite de la primera regla que no ignora; datos de todas.
    let principal = coincidencias.iter().find(|c| !c.ignorar);
    let datos: Vec<_> = coincidencias.iter().flat_map(|c| c.datos.iter()).collect();
    let mut resultado = match coincidencias.first() {
        None if es_recomendacion(&correo.remitente, &correo.asunto) => "ignorado",
        None => "sin_regla",
        Some(c) if c.ignorar => "ignorado",
        Some(_) => "ok",
    };
    // Lo capturado por la primera regla que no ignora (para revisar a mano después).
    let capturado = coincidencias
        .iter()
        .find(|c| !c.ignorar && (c.puesto.is_some() || c.empresa.is_some()));
    let evento_id = db.insertar_evento(
        &NuevoEvento {
            gmail_id: correo.id.clone(),
            remitente: correo.remitente.clone(),
            asunto: correo.asunto.clone(),
            fecha: correo.fecha,
            extracto: extracto(correo.cuerpo.as_deref().unwrap_or(&correo.adelanto)),
            reglas: coincidencias
                .iter()
                .map(|c| c.regla_id.as_str())
                .collect::<Vec<_>>()
                .join(","),
            resultado: resultado.into(),
            vacante_id: None,
            puesto: capturado.and_then(|c| c.puesto.clone()).unwrap_or_default(),
            empresa: capturado
                .and_then(|c| c.empresa.clone())
                .unwrap_or_default(),
            cuenta_id: Some(cuenta_id),
            categoria: principal
                .map_or(Categoria::Postulacion, |c| c.categoria)
                .como_texto()
                .into(),
            datos: serde_json::to_string(&datos).unwrap_or_else(|_| "[]".into()),
            limite: principal.and_then(|c| c.limite).map(|d| d.to_string()),
            importante: coincidencias.iter().any(|c| !c.ignorar && c.importante),
        },
        ahora,
    )?;

    let mut vacante_id = None;
    let mut callado = false;
    for c in coincidencias.iter().filter(|c| !c.ignorar) {
        let emp = identificar(vacantes, c);
        let con_datos = c.puesto.is_some() || c.empresa.is_some();
        let cierre = c.estado.is_some_and(|e| e.es_cierre());
        match emp {
            Emparejamiento::Unica(id) => vacante_id = Some(id),
            // Una confirmación de postulación no cambia nada: si hay varias vacantes
            // parecidas no vale la pena revisarla.
            Emparejamiento::Ambigua if c.estado.is_some_and(|e| e.rango() <= 1) => {}
            Emparejamiento::Ambigua => resultado = "revisar",
            // Un cierre sin vacante identificada siempre se revisa a mano.
            Emparejamiento::Ninguna if cierre => resultado = "revisar",
            Emparejamiento::Ninguna if con_datos && resultado == "ok" => {
                resultado = "sin_coincidencia"
            }
            Emparejamiento::Ninguna => {}
        }
        if let (Some(estado), Emparejamiento::Unica(id)) = (c.estado, emp) {
            aplicar(db, id, estado, evento_id, correo, ahora, resumen)?;
        }
        let vacante = vacantes.iter().find(|v| Some(v.id) == vacante_id);
        let cuerpo = correo.cuerpo.as_deref().unwrap_or_default();
        if c.categoria == Categoria::Postulacion
            && criterio.is_some_and(|k| !interesa(k, vacante, &correo.remitente, cuerpo))
        {
            callado = true;
            continue;
        }
        crear_pendiente_y_aviso(db, c, correo, vacante_id, evento_id, ahora, resumen)?;
    }
    // Con trabajo, lo que no interesa tampoco se pregunta en «Por revisar».
    if callado && matches!(resultado, "revisar" | "sin_coincidencia") {
        resultado = "descartado";
    }

    match resultado {
        "revisar" => resumen.revisar += 1,
        "sin_coincidencia" => resumen.sin_coincidencia += 1,
        _ => {}
    }
    db.actualizar_evento(evento_id, resultado, vacante_id)
}

/// Vacante de la que habla el correo. Un cierre sin empresa (p. ej. Computrabajo solo da el
/// puesto) se escribe en el Excel únicamente si el puesto coincide exacto; si no, se revisa a mano.
fn identificar(vacantes: &[Vacante], c: &Coincidencia) -> Emparejamiento {
    let emp = emparejar(
        vacantes,
        c.plataforma,
        c.puesto.as_deref(),
        c.empresa.as_deref(),
    );
    match emp {
        Emparejamiento::Unica(id)
            if c.estado.is_some_and(|e| e.es_cierre())
                && c.empresa.is_none()
                && vacantes
                    .iter()
                    .find(|v| v.id == id)
                    .is_none_or(|v| Some(v.puesto_norm.as_str()) != c.puesto.as_deref()) =>
        {
            Emparejamiento::Ambigua
        }
        otro => otro,
    }
}

/// Pone el estado que dice el correo; si es un cierre, lo deja en espera para el Excel.
fn aplicar(
    db: &Db,
    vacante_id: i64,
    estado: Estado,
    evento_id: i64,
    correo: &CorreoEntrante,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    if db.aplicar_estado(vacante_id, estado, "correo", Some(evento_id), ahora)? {
        resumen.acciones += 1;
        if estado.es_cierre() {
            let v = db.vacante(vacante_id)?;
            let nota = nota_cierre(&dia_mes(correo.fecha), &v.plataforma, &correo.asunto);
            db.encolar_cambio_excel(vacante_id, estado.como_texto(), &nota, ahora)?;
        }
    }
    Ok(())
}

/// Los cierres guardados cuando la regla no sabía de qué vacante eran se leen otra vez, una
/// sola: los que ahora se identifican se aplican y los demás quedan como estaban.
fn releer_cierres(
    db: &Db,
    reglas: &MotorReglas,
    vacantes: &[Vacante],
    cf: &mut CuentaFuente,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    if db.meta_leer(RELEER)?.as_deref() != Some("1") {
        return Ok(());
    }
    let mut cierres = db.eventos_sin_vacante(cf.cuenta.id)?;
    cierres.retain(|(_, ev)| {
        reglas
            .efecto_de(&ev.reglas)
            .0
            .is_some_and(Estado::es_cierre)
    });
    let habia = !cierres.is_empty();
    cierres.retain(|(_, ev)| reglas.necesita_cuerpo(&ev.remitente, &ev.asunto));
    // Con un reglas.toml anterior todavía no se sabe leerlos: se intenta en otra corrida.
    if habia && cierres.is_empty() {
        return Ok(());
    }
    for (gmail_id, EventoRevisar { id, .. }) in cierres {
        // Uno que ya se borró en Gmail no se puede releer.
        let Ok(mut correo) = cf.fuente.encabezados(&gmail_id) else {
            continue;
        };
        correo.cuerpo = Some(cf.fuente.cuerpo(&gmail_id)?);
        for c in reglas.evaluar(&correo) {
            let Some(puesto) = c.puesto.as_deref().filter(|_| !c.ignorar) else {
                continue;
            };
            db.fijar_puesto_evento(id, puesto)?;
            if let (Some(estado), Emparejamiento::Unica(v)) = (c.estado, identificar(vacantes, &c))
            {
                aplicar(db, v, estado, id, &correo, ahora, resumen)?;
                db.actualizar_evento(id, "ok", Some(v))?;
            }
        }
    }
    db.meta_escribir(RELEER, "0")
}

fn crear_pendiente_y_aviso(
    db: &Db,
    c: &Coincidencia,
    correo: &CorreoEntrante,
    vacante_id: Option<i64>,
    evento_id: i64,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    let urgente = c.aviso == Some(NivelAviso::Urgente);
    let detalle = match vacante_id {
        Some(id) => {
            let v = db.vacante(id)?;
            format!("{} — {} ({})", v.puesto, v.empresa, v.plataforma)
        }
        None => remitente_corto(&correo.remitente),
    };
    if let Some(p) = &c.pendiente {
        // Postulaciones van a Trabajo; lo personal a Personal, con su fecha límite.
        let personal = c.categoria != Categoria::Postulacion;
        db.crear_pendiente(
            &PendienteCorreo {
                titulo: p,
                notas: &detalle,
                vacante_id,
                evento_id: Some(evento_id),
                prioridad: match (urgente, personal) {
                    (true, _) => 3,
                    (false, true) => 2,
                    (false, false) => 1,
                },
                lista: if personal { "Personal" } else { "Trabajo" },
                fecha_limite: c.limite.map(|d| d.to_string()),
            },
            ahora,
        )?;
        resumen.acciones += 1;
    }
    if let Some(nivel) = c.aviso {
        db.crear_aviso(
            nivel,
            correo.asunto.trim(),
            &detalle,
            vacante_id,
            Some(evento_id),
            ahora,
        )?;
    }
    Ok(())
}

/// Nota que se agrega en la columna Notas al cerrar: "[18 dic] Computrabajo: asunto".
pub fn nota_cierre(dia: &str, plataforma: &str, asunto: &str) -> String {
    format!("[{dia}] {plataforma}: {}", asunto.trim())
}

/// Escribe en el Excel los cierres en espera (fuera de una corrida, p. ej. tras `motor asignar`).
/// Si el Excel está abierto o en la laptop quedan para después (`excel_bloqueado`).
pub fn escribir_cambios_en_espera(cfg: &Config, db: &Db, ahora: i64) -> Resultado<ResumenCorrida> {
    if cfg.excel.remoto {
        return Ok(ResumenCorrida {
            excel_bloqueado: true,
            ..Default::default()
        });
    }
    let hoja = leer_hoja(&cfg.excel.ruta, &cfg.excel.hoja)?;
    let mut resumen = ResumenCorrida::default();
    aplicar_cambios_excel(
        cfg,
        db,
        &hoja.col_activa,
        &hoja.col_estado,
        &hoja.col_notas,
        ahora,
        &mut resumen,
    )?;
    Ok(resumen)
}

/// Escribe en el Excel los cierres en espera. Si el archivo está abierto, los deja para después.
#[allow(clippy::too_many_arguments)]
fn aplicar_cambios_excel(
    cfg: &Config,
    db: &Db,
    col_activa: &str,
    col_estado: &str,
    col_notas: &str,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    let pendientes = db.cambios_excel_pendientes()?;
    if pendientes.is_empty() {
        return Ok(());
    }
    // Releer para trabajar con el contenido actual de cada fila.
    let hoja = leer_hoja(&cfg.excel.ruta, &cfg.excel.hoja)?;
    let por_fila: HashMap<u32, _> = hoja.filas.iter().map(|f| (f.fila, f)).collect();

    let mut celdas = Vec::new();
    let mut aplicados = Vec::new();
    let mut notas_nuevas: HashMap<u32, String> = HashMap::new();
    for cambio in &pendientes {
        let v = db.vacante(cambio.vacante_id)?;
        // Confirmar que la fila sigue siendo la misma vacante antes de escribir.
        let Some(f) = v.fila_excel.and_then(|n| por_fila.get(&n)) else {
            resumen.errores.push(format!(
                "«{}» ya no está en el Excel; cambio sin aplicar",
                v.puesto
            ));
            continue;
        };
        let misma = normalizar(&f.puesto) == v.puesto_norm
            && normalizar(&f.empresa) == v.empresa_norm
            && Plataforma::desde_texto(&f.plataforma) == Plataforma::desde_texto(&v.plataforma);
        if !misma {
            resumen.errores.push(format!(
                "la fila {} cambió; cierre de «{}» sin aplicar",
                f.fila, v.puesto
            ));
            continue;
        }
        // La laptop ya lo escribió cuando trabajó sin la Raspberry: no se agrega otra nota.
        if !f.activa && f.estado == cambio.estado {
            db.marcar_cambio_aplicado(cambio.id, ahora)?;
            continue;
        }
        let notas = notas_nuevas
            .entry(f.fila)
            .or_insert_with(|| f.notas.clone());
        if !notas.contains(&cambio.nota) {
            if !notas.is_empty() {
                notas.push('\n');
            }
            notas.push_str(&cambio.nota);
        }
        celdas.push(CambioCelda {
            celda: format!("{col_activa}{}", f.fila),
            valor: "No".into(),
        });
        celdas.push(CambioCelda {
            celda: format!("{col_estado}{}", f.fila),
            valor: cambio.estado.clone(),
        });
        aplicados.push((cambio.id, f.fila));
    }
    for (fila, notas) in &notas_nuevas {
        celdas.push(CambioCelda {
            celda: format!("{col_notas}{fila}"),
            valor: notas.clone(),
        });
    }
    if celdas.is_empty() {
        return Ok(());
    }

    match escribir_celdas(
        &cfg.excel.ruta,
        &cfg.excel.hoja,
        &celdas,
        &cfg.ruta_respaldos(),
        cfg.excel.respaldos,
    ) {
        Ok(()) => {
            for (id, _) in &aplicados {
                db.marcar_cambio_aplicado(*id, ahora)?;
            }
            resumen.cambios_excel_aplicados += aplicados.len();
            Ok(())
        }
        Err(Error::ExcelBloqueado) => {
            resumen.excel_bloqueado = true;
            Ok(())
        }
        Err(e) => {
            resumen.errores.push(e.to_string());
            Ok(())
        }
    }
}

/// Primeros caracteres del cuerpo, en una sola línea y sin el relleno invisible de los boletines.
fn extracto(cuerpo: &str) -> String {
    cuerpo
        .replace(
            |c| {
                matches!(
                    c,
                    '\u{ad}' | '\u{34f}' | '\u{200b}'..='\u{200f}' | '\u{feff}'
                )
            },
            "",
        )
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(EXTRACTO)
        .collect()
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn el_extracto_va_sin_relleno_invisible() {
        assert_eq!(
            super::extracto("Tu\n recibo \u{34f} \u{200c} \u{34f}\u{200c} llegó"),
            "Tu recibo llegó"
        );
    }
}
