//! Lo que ve el teléfono, en un solo envío, y los cambios que puede hacer.

use serde::Deserialize;
use serde_json::{Value, json};

use super::acceso::Accesos;
use crate::db::{Db, PendienteGuardar};
use crate::error::{Error, Resultado};
use crate::mcp::{es_de_acceso, eventos, sin_digitos};
use crate::raspberry::fallas;
use crate::tiempo::{dia_de, dia_semana, iso};
use crate::{resumen_dia, trabajo};

const DIA: i64 = 86_400;
/// Días de agenda y de correo que se mandan.
const DIAS: i64 = 14;
const CORREOS: usize = 40;
const LARGO_TITULO: usize = 300;

/// Todo lo que muestra el teléfono. Sin montos del presupuesto ni el texto de correos de acceso.
pub fn datos(db: &Db, ahora: i64) -> Resultado<Value> {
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
    let semana = dia_semana(&hoy);
    let habitos: Vec<Value> = db
        .habitos()?
        .into_iter()
        .filter(|h| semana.is_some_and(|d| h.dias.contains(&d)))
        .map(|h| {
            json!({"id": h.id, "nombre": h.nombre, "hora": h.hora, "hecho": h.hechos.contains(&hoy)})
        })
        .collect();
    let pagos: Vec<Value> = db
        .cobros_proximos(&hoy, DIAS)?
        .into_iter()
        .map(|c| json!({"nombre": c.nombre, "dia": c.dia, "cancelar": c.cancelar}))
        .collect();
    let desde = iso(ahora - DIAS * DIA);
    let correos: Vec<Value> = db
        .correos()?
        .into_iter()
        .filter(|c| !c.atendido && !(con_trabajo && c.categoria == "postulacion"))
        // Uno con fecha límite por venir se queda aunque sea viejo.
        .filter(|c| c.fecha >= desde || c.limite.as_deref().is_some_and(|l| l >= hoy.as_str()))
        .take(CORREOS)
        .map(|c| {
            let reservado = es_de_acceso(&c.asunto) || es_de_acceso(&c.extracto);
            json!({
                "id": c.id, "fecha": c.fecha, "remitente": c.remitente, "categoria": c.categoria,
                "asunto": if reservado { sin_digitos(&c.asunto) } else { c.asunto },
                "extracto": if reservado { String::new() } else { c.extracto },
                "reservado": reservado, "limite": c.limite, "importante": c.importante,
                "leido": c.leido, "conPendiente": c.con_pendiente,
            })
        })
        .collect();
    let fallas: Vec<Value> = fallas::por_ver(db)?
        .into_iter()
        .map(|f| json!({"titulo": f.titulo(), "detalle": f.detalle, "sigue": f.hasta.is_none()}))
        .collect();
    Ok(json!({
        "hoy": hoy,
        "revisado": db.ultima_ejecucion()?.map(|(inicio, ..)| inicio),
        "resumen": resumen_dia::guardado(db, ahora)?,
        "pendientes": pendientes,
        "habitos": habitos,
        "eventos": eventos(db, ahora, DIAS)?,
        "pagos": pagos,
        "correos": correos,
        "fallas": fallas,
    }))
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
    CorreoAtendido {
        correo: i64,
        atendido: bool,
    },
    CorreoPendiente {
        correo: i64,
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
        Que::CorreoAtendido { correo, atendido } => db.atender_correo(*correo, *atendido)?,
        Que::CorreoPendiente { correo } => {
            db.pendiente_de_correo(*correo, ahora)?;
            db.atender_correo(*correo, true)?;
        }
        Que::FallasVistas => fallas::vistas(db)?,
    }
    Ok(())
}
