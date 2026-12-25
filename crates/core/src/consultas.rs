//! Consultas que alimentan la app: resumen de postulaciones y contadores del riel y de
//! las vistas. Las reglas de conteo son las mismas que usa `app/src/lib/api.ts`.

use std::collections::HashMap;

use crate::db::{Db, Pendiente};
use crate::error::Resultado;
use crate::ofertas;
use crate::tiempo::dia_semana;

/// Un cambio de estado reciente de una vacante.
#[derive(Debug, Clone)]
pub struct CambioReciente {
    pub puesto: String,
    pub empresa: String,
    pub anterior: Option<String>,
    pub nuevo: String,
    pub fecha: String,
}

/// Datos de la pantalla Resumen de Postulaciones y de Hoy.
#[derive(Debug, Clone)]
pub struct Resumen {
    /// Vacantes activas por estado.
    pub por_estado: HashMap<String, i64>,
    pub activas: i64,
    pub cerradas: i64,
    pub recientes: Vec<CambioReciente>,
    pub por_revisar: i64,
    /// Ofertas por ver; siempre 0 si busca trabajo.
    pub ofertas: i64,
    /// Inicio de la última corrida del motor (ISO), si hubo.
    pub ultima_revision: Option<String>,
    /// Pendientes sin hacer cuyo día límite ya pasó.
    pub vencidos: Vec<Pendiente>,
    /// Pendientes sin hacer de prioridad alta (evaluaciones, tests).
    pub evaluaciones: Vec<Pendiente>,
}

/// Cuántos cambios recientes se muestran.
const RECIENTES: i64 = 6;

/// Ofertas por ver, o `None` en el modo «Busco trabajo».
pub fn ofertas_por_ver(db: &Db) -> Resultado<Option<i64>> {
    if !ofertas::con_trabajo(db)? {
        return Ok(None);
    }
    Ok(Some(db.ofertas()?.len() as i64))
}

pub fn resumen(db: &Db, hoy: &str) -> Resultado<Resumen> {
    let mut por_estado = HashMap::new();
    let (mut activas, mut cerradas) = (0, 0);
    for v in db.vacantes()? {
        if v.activa {
            activas += 1;
            *por_estado.entry(v.estado).or_insert(0) += 1;
        } else {
            cerradas += 1;
        }
    }
    let abiertos: Vec<Pendiente> = db.pendientes()?.into_iter().filter(|p| !p.hecho).collect();
    let vencidos = abiertos
        .iter()
        .filter(|p| p.fecha_limite.as_deref().is_some_and(|l| l < hoy))
        .cloned()
        .collect();
    let evaluaciones = abiertos.into_iter().filter(|p| p.prioridad == 3).collect();
    Ok(Resumen {
        por_estado,
        activas,
        cerradas,
        recientes: db.cambios_recientes(RECIENTES)?,
        por_revisar: db.eventos_por_revisar()?.len() as i64,
        ofertas: ofertas_por_ver(db)?.unwrap_or(0),
        ultima_revision: db.ultima_ejecucion()?.map(|(inicio, ..)| inicio),
        vencidos,
        evaluaciones,
    })
}

/// Contadores del riel: correo importante sin atender, pendientes vencidos o de hoy y
/// correos de postulaciones por revisar (más las ofertas por ver). La clave `ofertas` solo
/// está en el modo «Tengo trabajo»: con ella la app sabe si muestra esa vista.
pub fn contadores(db: &Db, hoy: &str) -> Resultado<HashMap<&'static str, i64>> {
    let correo = db
        .correos()?
        .iter()
        .filter(|c| c.importante && !c.atendido)
        .count() as i64;
    let pendientes = db
        .pendientes()?
        .iter()
        .filter(|p| !p.hecho && p.fecha_limite.as_deref().is_some_and(|l| l <= hoy))
        .count() as i64;
    let por_ver = ofertas_por_ver(db)?;
    let postulaciones = db.eventos_por_revisar()?.len() as i64 + por_ver.unwrap_or(0);
    let mut n = HashMap::from([
        ("correo", correo),
        ("pendientes", pendientes),
        ("postulaciones", postulaciones),
    ]);
    if let Some(por_ver) = por_ver {
        n.insert("ofertas", por_ver);
    }
    Ok(n)
}

/// Contadores de las vistas de un módulo (barra secundaria).
pub fn contadores_vista(db: &Db, modulo: &str, hoy: &str) -> Resultado<HashMap<String, i64>> {
    let mut n: HashMap<String, i64> = HashMap::new();
    let mut sumar = |clave: &str| *n.entry(clave.to_string()).or_insert(0) += 1;
    match modulo {
        "correo" => {
            for c in db.correos()?.iter().filter(|c| !c.atendido) {
                if c.importante {
                    sumar("importante");
                }
                sumar(&c.categoria);
                if let (false, Some(cuenta)) = (c.leido, c.cuenta_id) {
                    sumar(&format!("cuenta-{cuenta}"));
                }
            }
        }
        "pendientes" => {
            for p in db.pendientes()?.iter().filter(|p| !p.hecho) {
                sumar("todos");
                sumar(&p.lista);
                if let Some(l) = p.fecha_limite.as_deref() {
                    sumar("programados");
                    if l <= hoy {
                        sumar("hoy");
                    }
                }
                if p.prioridad == 3 {
                    sumar("alta");
                }
            }
        }
        "postulaciones" => {
            let vacantes = db.vacantes()?;
            let activas = vacantes.iter().filter(|v| v.activa).count() as i64;
            let revisar = db.eventos_por_revisar()?.len() as i64;
            n.insert("activas".into(), activas);
            n.insert("todas".into(), vacantes.len() as i64);
            n.insert("revisar".into(), revisar);
            n.insert("ofertas".into(), ofertas_por_ver(db)?.unwrap_or(0));
        }
        "deseos" => {
            for d in db.deseos()? {
                if d.cumplido {
                    sumar("cumplidos");
                } else {
                    sumar("todos");
                    sumar(&d.tipo);
                }
            }
        }
        "rutina" => {
            let habitos = db.habitos()?;
            let semana = dia_semana(hoy);
            let tocan = habitos
                .iter()
                .filter(|h| semana.is_some_and(|d| h.dias.contains(&d)))
                .filter(|h| !h.hechos.iter().any(|x| x == hoy))
                .count() as i64;
            n.insert("hoy".into(), tocan);
            n.insert("habitos".into(), habitos.len() as i64);
        }
        _ => {}
    }
    Ok(n)
}
