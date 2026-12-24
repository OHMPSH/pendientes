//! Correo: lista de todas las cuentas, leído, atendido y convertir en pendiente.

use pendientes_core::{navegador, tiempo};
use tauri::State;

use crate::dto::{Correo, Pendiente};
use crate::estado::Estado;

#[tauri::command(async)]
pub fn correos(st: State<'_, Estado>) -> Result<Vec<Correo>, String> {
    st.con(|d| Ok(d.db.correos()?.into_iter().map(Into::into).collect()))
}

#[tauri::command(async)]
pub fn atender_correo(st: State<'_, Estado>, id: i64, atendido: bool) -> Result<(), String> {
    st.con(|d| d.db.atender_correo(id, atendido))
}

/// Abre el correo en Gmail, con el navegador de config.toml, y lo marca como leído.
#[tauri::command(async)]
pub fn abrir_correo(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.con(|d| {
        let enlace = d.db.enlace_gmail(id)?;
        navegador::abrir(&enlace, d.cfg.enlaces.navegador.as_deref())?;
        d.db.leer_correo(id)
    })
}

#[tauri::command(async)]
pub fn leer_correo(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.con(|d| d.db.leer_correo(id))
}

#[tauri::command(async)]
pub fn pendiente_de_correo(st: State<'_, Estado>, id: i64) -> Result<Pendiente, String> {
    st.con(|d| {
        let nuevo = d.db.pendiente_de_correo(id, tiempo::ahora())?;
        d.db.atender_correo(id, true)?;
        super::pendientes::leer(&d.db, nuevo)
    })
}
