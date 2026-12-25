//! Eventos de Google Calendar y qué calendarios se muestran.

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::dto::{CalendarioCuenta, Evento};
use crate::estado::Estado;

#[tauri::command(async)]
pub fn eventos(st: State<'_, Estado>) -> Result<Vec<Evento>, String> {
    st.con(|d| {
        Ok(d.db
            .eventos_calendario()?
            .into_iter()
            .map(Into::into)
            .collect())
    })
}

#[tauri::command(async)]
pub fn calendarios(st: State<'_, Estado>) -> Result<Vec<CalendarioCuenta>, String> {
    st.con(|d| Ok(d.db.calendarios()?.into_iter().map(Into::into).collect()))
}

#[tauri::command(async)]
pub fn configurar_calendario(
    st: State<'_, Estado>,
    id: i64,
    grupo: String,
    visible: bool,
) -> Result<(), String> {
    st.cambiar(|d| d.db.configurar_calendario(id, &grupo, visible))
}

/// Abre la página de un evento en el navegador. Solo direcciones guardadas en la base.
#[tauri::command(async)]
pub fn abrir_evento(app: AppHandle, st: State<'_, Estado>, enlace: String) -> Result<(), String> {
    if !st.con(|d| d.db.es_enlace_de_evento(&enlace))? {
        return Err("Ese evento cambió. Vuelve a abrir Calendario.".into());
    }
    app.opener()
        .open_url(enlace, None::<&str>)
        .map_err(|e| e.to_string())
}
