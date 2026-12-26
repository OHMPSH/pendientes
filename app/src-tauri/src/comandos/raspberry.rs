//! Conexión con la Raspberry: estado, modo automático y ponerse al día.

use pendientes_core::raspberry::fallas::{self, Falla};
use pendientes_core::raspberry::monitoreo::Monitoreo;
use pendientes_core::{Error, navegador, raspberry};
use serde::Serialize;
use tauri::State;

use super::ajustes::motor;
use crate::estado::Estado;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EstadoRaspberry {
    /// false: no está en config.toml y todo se hace en esta computadora.
    configurada: bool,
    /// La laptop trabaja con su propio motor porque no la encontró.
    sola: bool,
    /// «Si no encuentro la Raspberry, trabajar desde la laptop».
    automatico: bool,
    /// Cambios hechos sin conexión que no se pudieron juntar.
    sin_juntar: Vec<String>,
}

#[tauri::command(async)]
pub fn estado_raspberry(st: State<'_, Estado>) -> Result<EstadoRaspberry, String> {
    st.con(|d| {
        Ok(EstadoRaspberry {
            configurada: d.cfg.raspberry.is_some(),
            sola: raspberry::trabaja_sola(d.db)?,
            automatico: raspberry::automatico(d.db)?,
            sin_juntar: raspberry::sin_juntar(d.db)?,
        })
    })
}

#[tauri::command(async)]
pub fn guardar_automatico(st: State<'_, Estado>, activo: bool) -> Result<(), String> {
    st.con(|d| raspberry::fijar_automatico(d.db, activo))
}

#[tauri::command(async)]
pub fn visto_sin_juntar(st: State<'_, Estado>) -> Result<(), String> {
    st.con(|d| raspberry::visto_sin_juntar(d.db))
}

/// Corre `motor sincronizar` y espera. Si la Raspberry volvió, aquí se juntan los cambios.
pub(super) fn sincronizar() -> Result<(), String> {
    motor("sincronizar")?
        .status()
        .map(|_| ())
        .map_err(|e| format!("no se pudo iniciar el motor: {e}"))
}

/// Lo llama la ventana al abrirse y cada pocos minutos. Sin conexión no es un error: se sigue
/// con la copia.
#[tauri::command(async)]
pub fn ponerse_al_dia(st: State<'_, Estado>) -> Result<(), String> {
    if st.config()?.0.raspberry.is_some() {
        sincronizar()?;
    }
    Ok(())
}

/// Abre su dashboard web en el navegador de `[enlaces]` o, si no está, en el predeterminado.
#[tauri::command(async)]
pub fn abrir_dashboard(st: State<'_, Estado>) -> Result<(), String> {
    let cfg = st.config()?.0;
    let r = cfg
        .raspberry
        .as_ref()
        .ok_or("la Raspberry no está en config.toml")?;
    navegador::abrir(&r.dashboard(), cfg.enlaces.navegador.as_deref()).map_err(|e| e.to_string())
}

/// Fallas de sus servicios: las que siguen y las que no se han visto.
#[tauri::command(async)]
pub fn fallas_raspberry(st: State<'_, Estado>) -> Result<Vec<Falla>, String> {
    st.con(|d| fallas::por_ver(d.db))
}

#[tauri::command(async)]
pub fn visto_fallas(st: State<'_, Estado>) -> Result<(), String> {
    st.cambiar(|d| fallas::vistas(d.db))
}

/// Cómo está la Raspberry y su reporte de la noche. `None` si no contesta. La base no se toca ni
/// se detiene mientras llega la respuesta.
#[tauri::command(async)]
pub fn monitoreo(st: State<'_, Estado>) -> Result<Option<Monitoreo>, String> {
    let Some(r) = st.config()?.0.raspberry.clone() else {
        return Ok(None);
    };
    match r.monitoreo() {
        Ok(m) => Ok(Some(m)),
        Err(Error::SinRaspberry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
