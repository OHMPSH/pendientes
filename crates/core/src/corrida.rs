//! Una corrida completa: sincronizar el Excel, procesar correos nuevos y aplicar
//! al Excel los cierres pendientes.

use std::collections::HashMap;

use crate::config::Config;
use crate::correo::{CorreoEntrante, FuenteCorreo};
use crate::db::{Db, NuevoEvento, PendienteCorreo, Vacante};
use crate::emparejar::{Emparejamiento, emparejar};
use crate::error::{Error, Resultado};
use crate::excel::{CambioCelda, escribir_celdas, leer_hoja};
use crate::modelo::{NivelAviso, Plataforma};
use crate::reglas::{Coincidencia, MotorReglas};
use crate::texto::normalizar;
use crate::tiempo::dia_mes;

/// Clave en `meta` con el inicio de la última corrida exitosa (segundos Unix).
const ULTIMA_OK: &str = "ultima_corrida_ok";
/// Traslape entre corridas para no perder correos que tardan en indexarse.
const TRASLAPE: i64 = 24 * 3600;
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
}

/// Ejecuta una corrida y la registra en `ejecuciones`.
pub fn ejecutar(
    cfg: &Config,
    db: &Db,
    reglas: &MotorReglas,
    fuente: &mut dyn FuenteCorreo,
    ahora: i64,
) -> Resultado<ResumenCorrida> {
    let id = db.iniciar_ejecucion("run", ahora)?;
    let mut resumen = ResumenCorrida::default();
    let resultado = correr(cfg, db, reglas, fuente, ahora, &mut resumen);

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
    fuente: &mut dyn FuenteCorreo,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    // 1. El Excel manda: reflejarlo en la base.
    let hoja = leer_hoja(&cfg.excel.ruta, &cfg.excel.hoja)?;
    db.sincronizar_vacantes(&hoja.filas, ahora)?;
    let vacantes = db.vacantes()?;

    // 2. Correos nuevos desde la última corrida exitosa.
    let desde = match db.meta_leer(ULTIMA_OK)?.and_then(|v| v.parse::<i64>().ok()) {
        Some(ultima) => ultima - TRASLAPE,
        None => ahora - i64::from(cfg.revision.dias_iniciales) * 24 * 3600,
    };
    for gmail_id in fuente.listar_desde(desde)? {
        if db.existe_evento(&gmail_id)? {
            continue;
        }
        let mut correo = fuente.encabezados(&gmail_id)?;
        if reglas.necesita_cuerpo(&correo.remitente, &correo.asunto) {
            correo.cuerpo = Some(fuente.cuerpo(&gmail_id)?);
        }
        procesar_correo(db, reglas, &vacantes, &correo, ahora, resumen)?;
        resumen.correos_nuevos += 1;
    }

    // 3. Cierres pendientes → Excel (si está libre).
    aplicar_cambios_excel(
        cfg,
        db,
        &hoja.col_activa,
        &hoja.col_estado,
        &hoja.col_notas,
        ahora,
        resumen,
    )?;

    db.meta_escribir(ULTIMA_OK, &ahora.to_string())?;
    Ok(())
}

fn procesar_correo(
    db: &Db,
    reglas: &MotorReglas,
    vacantes: &[Vacante],
    correo: &CorreoEntrante,
    ahora: i64,
    resumen: &mut ResumenCorrida,
) -> Resultado<()> {
    let coincidencias = reglas.evaluar(correo);
    let mut resultado = match coincidencias.first() {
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
            extracto: correo.cuerpo.as_deref().map(extracto).unwrap_or_default(),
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
            ..Default::default()
        },
        ahora,
    )?;

    let mut vacante_id = None;
    for c in coincidencias.iter().filter(|c| !c.ignorar) {
        let emp = emparejar(
            vacantes,
            c.plataforma,
            c.puesto.as_deref(),
            c.empresa.as_deref(),
        );
        let con_datos = c.puesto.is_some() || c.empresa.is_some();
        let cierre = c.estado.is_some_and(|e| e.es_cierre());
        // Un cierre sin empresa (p. ej. Computrabajo solo da el puesto) se escribe en el
        // Excel únicamente si el puesto coincide exacto; si no, se revisa a mano.
        let emp = match emp {
            Emparejamiento::Unica(id)
                if cierre
                    && c.empresa.is_none()
                    && vacantes
                        .iter()
                        .find(|v| v.id == id)
                        .is_none_or(|v| Some(v.puesto_norm.as_str()) != c.puesto.as_deref()) =>
            {
                Emparejamiento::Ambigua
            }
            otro => otro,
        };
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
        if let (Some(estado), Emparejamiento::Unica(id)) = (c.estado, emp)
            && db.aplicar_estado(id, estado, "correo", Some(evento_id), ahora)?
        {
            resumen.acciones += 1;
            if estado.es_cierre() {
                let v = db.vacante(id)?;
                let nota = nota_cierre(&dia_mes(correo.fecha), &v.plataforma, &correo.asunto);
                db.encolar_cambio_excel(id, estado.como_texto(), &nota, ahora)?;
            }
        }
        crear_pendiente_y_aviso(db, c, correo, vacante_id, evento_id, ahora, resumen)?;
    }

    match resultado {
        "revisar" => resumen.revisar += 1,
        "sin_coincidencia" => resumen.sin_coincidencia += 1,
        _ => {}
    }
    db.actualizar_evento(evento_id, resultado, vacante_id)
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
        db.crear_pendiente(
            &PendienteCorreo {
                titulo: p,
                notas: &detalle,
                vacante_id,
                evento_id: Some(evento_id),
                prioridad: if urgente { 3 } else { 1 },
                lista: "Trabajo",
                fecha_limite: None,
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
/// Si el Excel está abierto quedan para la siguiente corrida (`excel_bloqueado`).
pub fn escribir_cambios_en_espera(cfg: &Config, db: &Db, ahora: i64) -> Resultado<ResumenCorrida> {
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

/// Primeros caracteres del cuerpo, en una sola línea.
fn extracto(cuerpo: &str) -> String {
    cuerpo
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(EXTRACTO)
        .collect()
}

/// "Computrabajo <x@y.com>" → "Computrabajo".
fn remitente_corto(remitente: &str) -> String {
    match remitente
        .split('<')
        .next()
        .map(|s| s.trim().trim_matches('"'))
    {
        Some(nombre) if !nombre.is_empty() => nombre.to_string(),
        _ => remitente.trim_matches(['<', '>']).to_string(),
    }
}
