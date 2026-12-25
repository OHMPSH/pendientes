//! Revisión manual de correos "revisar" y "sin_coincidencia": listar con sugerencias,
//! asignar a una fila del Excel o descartar. Sin E/S de consola (eso vive en el binario).

use crate::config::Config;
use crate::corrida::{escribir_cambios_en_espera, nota_cierre};
use crate::db::{Db, EventoRevisar, Vacante};
use crate::emparejar::sugerencias;
use crate::error::{Error, Resultado};
use crate::modelo::Estado;
use crate::raspberry::{con_base, excel_al_dia};
use crate::reglas::MotorReglas;
use crate::tiempo::dia_mes_iso;

/// Cuántas filas sugeridas se muestran por correo.
const SUGERENCIAS: usize = 3;

/// Resultado de `asignar`.
#[derive(Debug, Clone, PartialEq)]
pub struct Asignacion {
    /// Estado aplicado (None si la regla no indica estado o la vacante ya estaba más adelante).
    pub estado: Option<Estado>,
    pub fila: u32,
    pub escrito_en_excel: bool,
    /// Cierre en espera porque el Excel estaba abierto.
    pub en_espera: bool,
    pub errores: Vec<String>,
}

/// Correos por revisar, cada uno con las filas del Excel que podrían ser.
pub fn lista(db: &Db, reglas: &MotorReglas) -> Resultado<Vec<(EventoRevisar, Vec<Vacante>)>> {
    let vacantes = db.vacantes()?;
    let mut salida = Vec::new();
    for mut ev in db.eventos_por_revisar()? {
        completar_captura(&mut ev, reglas);
        let (_, plataforma) = reglas.efecto_de(&ev.reglas);
        let sug = sugerencias(&vacantes, plataforma, &ev.puesto, &ev.empresa, SUGERENCIAS)
            .into_iter()
            .cloned()
            .collect();
        salida.push((ev, sug));
    }
    Ok(salida)
}

/// Eventos guardados antes de la migración 002 no tienen captura: se recalcula del asunto
/// con las mismas reglas que coincidieron.
fn completar_captura(ev: &mut EventoRevisar, reglas: &MotorReglas) {
    if !ev.puesto.is_empty() || !ev.empresa.is_empty() {
        return;
    }
    let (puesto, empresa) = reglas.capturar_asunto(&ev.reglas, &ev.asunto);
    ev.puesto = puesto.unwrap_or_default();
    ev.empresa = empresa.unwrap_or_default();
}

/// Evento que todavía espera revisión, o un error claro.
fn evento_pendiente(db: &Db, evento_id: i64) -> Resultado<EventoRevisar> {
    let ev = db
        .evento(evento_id)?
        .ok_or_else(|| Error::Revision(format!("no existe el correo #{evento_id}")))?;
    if ev.resultado != "revisar" && ev.resultado != "sin_coincidencia" {
        return Err(Error::Revision(format!(
            "el correo #{evento_id} no está por revisar (resultado: {})",
            ev.resultado
        )));
    }
    Ok(ev)
}

/// Asigna el correo a la vacante de la fila `fila` del Excel y aplica el estado de su regla.
/// Un cierre se escribe en el Excel (o queda en espera si está abierto).
pub fn asignar(
    cfg: &Config,
    db: &Db,
    reglas: &MotorReglas,
    evento_id: i64,
    fila: u32,
    ahora: i64,
) -> Resultado<Asignacion> {
    let ev = evento_pendiente(db, evento_id)?;
    let v = db
        .vacantes()?
        .into_iter()
        .find(|v| v.fila_excel == Some(fila))
        .ok_or_else(|| Error::Revision(format!("la fila {fila} no es una vacante del Excel")))?;
    if !v.activa {
        return Err(Error::Revision(format!(
            "la fila {fila} («{}») ya está cerrada en el Excel",
            v.puesto
        )));
    }

    let mut r = Asignacion {
        estado: None,
        fila,
        escrito_en_excel: false,
        en_espera: false,
        errores: Vec::new(),
    };
    let (estado, _) = reglas.efecto_de(&ev.reglas);
    if let Some(estado) = estado
        && db.aplicar_estado(v.id, estado, "manual", Some(evento_id), ahora)?
    {
        r.estado = Some(estado);
        if estado.es_cierre() {
            let nota = nota_cierre(&dia_mes_iso(&ev.fecha), &v.plataforma, &ev.asunto);
            db.encolar_cambio_excel(v.id, estado.como_texto(), &nota, ahora)?;
        }
    }
    db.cerrar_revision(evento_id, "asignado", Some(v.id))?;

    if r.estado.is_some_and(Estado::es_cierre) {
        let escrito = escribir_cambios_en_espera(cfg, db, ahora)?;
        r.escrito_en_excel = escrito.cambios_excel_aplicados > 0;
        r.en_espera = escrito.excel_bloqueado;
        r.errores = escrito.errores;
    }
    Ok(r)
}

/// `asignar` sobre la base que corresponda. Con la Raspberry el cierre se anota primero allá y
/// luego se escribe en el Excel, que vive en la laptop.
pub fn asignar_en_base(
    cfg: &Config,
    reglas: &MotorReglas,
    evento_id: i64,
    fila: u32,
    ahora: i64,
) -> Resultado<Asignacion> {
    if cfg.raspberry.is_none() {
        let db = Db::abrir(&cfg.ruta_base_datos())?;
        return asignar(cfg, &db, reglas, evento_id, fila, ahora);
    }
    let mut sin_excel = cfg.clone();
    sin_excel.excel.remoto = true;
    let mut r = con_base(cfg, |db| {
        asignar(&sin_excel, db, reglas, evento_id, fila, ahora)
    })?;
    // Si no se puede escribir ahora, queda en espera para la siguiente vez.
    if r.en_espera
        && let Ok(x) = con_base(cfg, |db| excel_al_dia(cfg, db, ahora))
    {
        r.escrito_en_excel = x.cambios_excel_aplicados > 0;
        r.en_espera = x.excel_bloqueado;
        r.errores = x.errores;
    }
    Ok(r)
}

/// Marca el correo como revisado sin hacer nada (p. ej. un cierre de OCC sin vacante).
pub fn descartar(db: &Db, evento_id: i64) -> Resultado<()> {
    evento_pendiente(db, evento_id)?;
    db.cerrar_revision(evento_id, "descartado", None)
}

/// Descarta los correos indicados que sigan por revisar; no toca el Excel. Devuelve cuáles
/// cambió, para poder deshacerlo.
pub fn descartar_todos(db: &Db, eventos: &[i64]) -> Resultado<Vec<i64>> {
    db.descartar_revisiones(eventos)
}

/// Deshace un descarte: el correo vuelve a la lista con el motivo que tenía
/// (`revisar` o `sin_coincidencia`).
pub fn recuperar(db: &Db, evento_id: i64, motivo: &str) -> Resultado<()> {
    let ev = db
        .evento(evento_id)?
        .ok_or_else(|| Error::Revision(format!("no existe el correo #{evento_id}")))?;
    if ev.resultado != "descartado" || !matches!(motivo, "revisar" | "sin_coincidencia") {
        return Err(Error::Revision(format!(
            "el correo #{evento_id} no se puede recuperar"
        )));
    }
    db.actualizar_evento(evento_id, motivo, None)
}
