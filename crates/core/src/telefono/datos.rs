//! Lo que ve el teléfono, en un solo envío, y los cambios que puede hacer.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};

use super::acceso::Accesos;
use super::dinero;
use crate::db::{Db, DeseoGuardar, Movimiento, PendienteGuardar};
use crate::error::{Error, Resultado};
use crate::mcp::{es_de_acceso, sin_digitos};
use crate::raspberry::fallas;
use crate::tiempo::{dia_de, dia_semana, iso};
use crate::{resumen_dia, trabajo};

const DIA: i64 = 86_400;
/// Calendario que se manda: el mes pasado y casi medio año adelante.
const DIAS_ANTES: i64 = 62;
const DIAS_DESPUES: i64 = 190;
/// Un correo importante sin abrir sale en el resumen estos días.
const DIAS_CORREO: i64 = 2;
const CORREOS: usize = 40;
const LARGO_TITULO: usize = 300;
/// Lo que tarda, como mucho, un resumen pedido desde el teléfono.
const ESPERA_RESUMEN: i64 = 240;

/// Todo lo que muestra el teléfono. Nunca el texto de los correos.
pub fn datos(db: &Db, base: &Path, ahora: i64) -> Resultado<Value> {
    let hoy = dia_de(ahora).to_string();
    let con_trabajo = trabajo::con_trabajo(db)?;
    let pendientes: Vec<Value> = db
        .pendientes()?
        .into_iter()
        .filter(|p| !p.hecho)
        .map(|p| {
            json!({"id": p.id, "titulo": p.titulo, "detalle": p.notas, "limite": p.fecha_limite,
                   "prioridad": p.prioridad.clamp(1, 3), "lista": p.lista})
        })
        .collect();
    let semana = dia_de(ahora - 6 * DIA).to_string();
    let habitos: Vec<Value> = db
        .habitos()?
        .into_iter()
        .map(|h| {
            let hechos: Vec<_> = h.hechos.into_iter().filter(|d| *d >= semana).collect();
            json!({"id": h.id, "nombre": h.nombre, "hora": h.hora, "dias": h.dias, "hechos": hechos})
        })
        .collect();
    let desde = dia_de(ahora - DIAS_ANTES * DIA).to_string();
    let hasta = dia_de(ahora + DIAS_DESPUES * DIA).to_string();
    let eventos: Vec<Value> = db
        .eventos_calendario()?
        .into_iter()
        .filter(|e| e.fin >= desde && e.inicio < hasta)
        .map(|e| {
            json!({"titulo": e.titulo, "inicio": e.inicio, "fin": e.fin,
                   "todo_el_dia": e.todo_el_dia, "lugar": e.ubicacion})
        })
        .collect();
    let pagos: Vec<Value> = db
        .cobros_proximos(&hoy, DIAS_DESPUES)?
        .into_iter()
        .map(
            |c| json!({"nombre": c.nombre, "dia": c.dia, "monto": c.monto, "cancelar": c.cancelar}),
        )
        .collect();
    let deseos: Vec<Value> = db
        .deseos()?
        .into_iter()
        .map(|d| {
            json!({"id": d.id, "nombre": d.nombre, "tipo": d.tipo, "nota": d.nota,
                   "prioridad": d.prioridad, "cumplido": d.cumplido})
        })
        .collect();
    let mut activas: Vec<_> = trabajo::postulaciones(db)?
        .into_iter()
        .filter(|v| v.activa)
        .collect();
    activas.sort_by(|a, b| b.actualizado_en.cmp(&a.actualizado_en));
    let postulaciones: Vec<Value> = activas
        .into_iter()
        .map(|v| {
            json!({"puesto": v.puesto, "empresa": v.empresa, "estado": v.estado,
                   "plataforma": v.plataforma})
        })
        .collect();
    let resumen = resumen_dia::guardado(db, ahora)?;
    let mut ids: BTreeSet<i64> = BTreeSet::new();
    if let Some(r) = &resumen {
        ids.extend(r.explicacion.iter().flat_map(|p| &p.correos));
        ids.extend(r.puntos.iter().flat_map(|p| &p.correos));
    }
    // Los importantes que nadie ha abierto y los que ponen una fecha en el calendario.
    let recientes = iso(ahora - DIAS_CORREO * DIA);
    let correos: Vec<Value> = db
        .correos()?
        .into_iter()
        .filter(|c| !c.atendido && !(con_trabajo && c.categoria == "postulacion"))
        .map(|c| {
            let urgente = c.importante && !c.leido && c.fecha >= recientes;
            (c, urgente)
        })
        .filter(|(c, urgente)| *urgente || c.limite.as_deref().is_some_and(|l| l >= hoy.as_str()))
        .take(CORREOS)
        .map(|(c, urgente)| {
            ids.insert(c.id);
            let reservado = es_de_acceso(&c.asunto) || es_de_acceso(&c.extracto);
            json!({
                "id": c.id, "remitente": c.remitente, "categoria": c.categoria, "urgente": urgente,
                "asunto": if reservado { sin_digitos(&c.asunto) } else { c.asunto },
                "limite": c.limite, "conPendiente": c.con_pendiente,
            })
        })
        .collect();
    // Con qué se abre cada uno en Gmail; el que no tenga enlace se queda sin botón.
    let gmail: BTreeMap<String, Value> = ids
        .into_iter()
        .filter_map(|id| {
            let (correo, cuenta, _) = db.origen_gmail(id).ok()?;
            Some((id.to_string(), json!([correo, cuenta])))
        })
        .collect();
    let fallas: Vec<Value> = fallas::por_ver(db)?
        .into_iter()
        .map(|f| json!({"titulo": f.titulo(), "detalle": f.detalle, "sigue": f.hasta.is_none()}))
        .collect();
    let haciendo = haciendo(resumen.as_ref().map(|r| r.hecho.as_str()), base, ahora);
    Ok(json!({
        "hoy": hoy,
        "resumen": resumen,
        "haciendo": haciendo,
        "conTrabajo": con_trabajo,
        "pendientes": pendientes,
        "habitos": habitos,
        "eventos": eventos,
        "pagos": pagos,
        "presupuesto": dinero::presupuesto(db, &hoy)?,
        "deseos": deseos,
        "postulaciones": postulaciones,
        "correos": correos,
        "gmail": gmail,
        "fallas": fallas,
    }))
}

/// Al escribirse, systemd corre `motor redactar`, el mismo que usa la app de la laptop
/// (`pendientes-pedido.path`). La visita no tiene red ni sesión para hacerlo ella.
fn ruta_pedido(base: &Path) -> PathBuf {
    base.with_file_name("pedir-resumen")
}

/// ¿Se pidió un resumen y todavía no llega? `hecho`: cuándo se hizo el último.
fn haciendo(hecho: Option<&str>, base: &Path, ahora: i64) -> bool {
    let pedido = std::fs::read_to_string(ruta_pedido(base))
        .ok()
        .and_then(|t| t.trim().parse::<i64>().ok());
    pedido.is_some_and(|p| {
        (0..ESPERA_RESUMEN).contains(&(ahora - p)) && hecho.is_none_or(|h| h < iso(p).as_str())
    })
}

/// Pide el resumen a la Raspberry. Si ya se está haciendo no se pide otro: varios toques, o dos
/// teléfonos, gastan una sola vez.
pub fn pedir_resumen(db: &Db, base: &Path, ahora: i64) -> Resultado<()> {
    let ultimo = resumen_dia::guardado(db, ahora)?;
    if !haciendo(ultimo.as_ref().map(|r| r.hecho.as_str()), base, ahora) {
        let ruta = ruta_pedido(base);
        std::fs::write(&ruta, ahora.to_string()).map_err(|e| Error::archivo(&ruta, e))?;
    }
    Ok(())
}

/// Un cambio hecho en el teléfono. Dice cómo queda la cosa, no «cámbiala»: repetirlo no daña.
#[derive(Debug, Deserialize)]
pub struct Cambio {
    /// Lo pone el teléfono, para no aplicar dos veces el mismo.
    id: String,
    #[serde(flatten)]
    que: Que,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Que {
    PendienteHecho {
        pendiente: i64,
        hecho: bool,
    },
    /// Nuevo (sin `pendiente`) o editado.
    PendienteGuardar {
        pendiente: Option<i64>,
        titulo: String,
        limite: Option<String>,
        prioridad: u8,
        lista: String,
    },
    HabitoHecho {
        habito: i64,
        dia: String,
        hecho: bool,
    },
    /// Se abrió en Gmail.
    CorreoLeido {
        correo: i64,
    },
    DeseoCumplido {
        deseo: i64,
        cumplido: bool,
    },
    DeseoNuevo {
        nombre: String,
        clase: String,
    },
    /// Un gasto, un ingreso o el abono de una deuda.
    MovimientoNuevo {
        clase: String,
        monto: i64,
        concepto: String,
        dia: String,
        apartado: Option<i64>,
        deuda: Option<i64>,
    },
    FallasVistas,
}

/// Aplica los cambios en orden y devuelve los que no se pudieron, con su motivo. Lo que ya no
/// existe se salta. Un error de la base detiene todo: el teléfono los vuelve a mandar.
pub fn aplicar(
    db: &Db,
    accesos: &Accesos,
    cambios: &[Cambio],
    ahora: i64,
) -> Resultado<Vec<String>> {
    let mut rechazados = Vec::new();
    for c in cambios {
        if accesos.recibido(&c.id)? {
            continue;
        }
        match uno(db, &c.que, ahora) {
            Ok(()) | Err(Error::NoExiste(_)) => {}
            Err(Error::Revision(motivo)) => rechazados.push(motivo),
            Err(e) => return Err(e),
        }
        accesos.anotar(&c.id, ahora)?;
    }
    Ok(rechazados)
}

fn pendiente(db: &Db, id: i64) -> Resultado<PendienteGuardar> {
    db.pendientes()?
        .into_iter()
        .find(|p| p.id == id)
        .map(|p| PendienteGuardar {
            id: Some(p.id),
            titulo: p.titulo,
            notas: p.notas,
            fecha_limite: p.fecha_limite,
            prioridad: p.prioridad,
            hecho: p.hecho,
            lista: p.lista,
        })
        .ok_or_else(|| Error::NoExiste(format!("no existe el pendiente #{id}")))
}

fn uno(db: &Db, que: &Que, ahora: i64) -> Resultado<()> {
    match que {
        Que::PendienteHecho {
            pendiente: id,
            hecho,
        } => {
            let mut p = pendiente(db, *id)?;
            p.hecho = *hecho;
            db.guardar_pendiente(&p, ahora)?;
        }
        Que::PendienteGuardar {
            pendiente: id,
            titulo,
            limite,
            prioridad,
            lista,
        } => {
            let titulo: String = titulo.trim().chars().take(LARGO_TITULO).collect();
            if titulo.is_empty() {
                return Err(Error::Revision("Escribe qué tienes pendiente.".into()));
            }
            let limite = limite.clone().filter(|l| !l.is_empty());
            if limite.as_deref().is_some_and(|l| dia_semana(l).is_none()) {
                return Err(Error::Revision("Esa fecha no es válida.".into()));
            }
            if !["Personal", "Casa", "Trabajo"].contains(&lista.as_str()) {
                return Err(Error::Revision("Esa lista no existe.".into()));
            }
            // Las notas y si está hecho no se tocan desde aquí.
            let previo = id.map(|id| pendiente(db, id)).transpose()?;
            let (notas, hecho) = previo.map(|p| (p.notas, p.hecho)).unwrap_or_default();
            db.guardar_pendiente(
                &PendienteGuardar {
                    id: *id,
                    titulo,
                    notas,
                    fecha_limite: limite,
                    prioridad: (*prioridad).clamp(1, 3),
                    hecho,
                    lista: lista.clone(),
                },
                ahora,
            )?;
        }
        Que::HabitoHecho { habito, dia, hecho } => {
            if dia_semana(dia).is_none() {
                return Err(Error::Revision("Esa fecha no es válida.".into()));
            }
            let esta = db
                .habitos()?
                .into_iter()
                .find(|h| h.id == *habito)
                .ok_or_else(|| Error::NoExiste(format!("no existe el hábito #{habito}")))?
                .hechos
                .contains(dia);
            if esta != *hecho {
                db.marcar_habito(*habito, dia)?;
            }
        }
        Que::CorreoLeido { correo } => db.leer_correo(*correo)?,
        Que::DeseoCumplido { deseo, cumplido } => {
            let d = db
                .deseos()?
                .into_iter()
                .find(|d| d.id == *deseo)
                .ok_or_else(|| Error::NoExiste(format!("no existe el deseo #{deseo}")))?;
            db.guardar_deseo(
                &DeseoGuardar {
                    id: Some(d.id),
                    nombre: d.nombre,
                    tipo: d.tipo,
                    precio: d.precio,
                    enlace: d.enlace,
                    prioridad: d.prioridad,
                    nota: d.nota,
                    cumplido: *cumplido,
                },
                ahora,
            )?;
        }
        Que::DeseoNuevo { nombre, clase } => {
            let nombre: String = nombre.trim().chars().take(LARGO_TITULO).collect();
            if nombre.is_empty()
                || !["comprar", "viaje", "aprender", "meta"].contains(&clase.as_str())
            {
                return Err(Error::Revision("Escribe qué deseas.".into()));
            }
            db.guardar_deseo(
                &DeseoGuardar {
                    id: None,
                    nombre,
                    tipo: clase.clone(),
                    precio: None,
                    enlace: String::new(),
                    prioridad: 2,
                    nota: String::new(),
                    cumplido: false,
                },
                ahora,
            )?;
        }
        Que::MovimientoNuevo {
            clase,
            monto,
            concepto,
            dia,
            apartado,
            deuda,
        } => dinero::anotar(
            db,
            Movimiento {
                id: None,
                dia: dia.clone(),
                tipo: clase.clone(),
                monto: *monto,
                concepto: concepto.trim().chars().take(LARGO_TITULO).collect(),
                apartado_id: *apartado,
                deuda_id: *deuda,
                suscripcion_id: None,
            },
        )?,
        Que::FallasVistas => fallas::vistas(db)?,
    }
    Ok(())
}
