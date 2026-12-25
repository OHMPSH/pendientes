//! Pendientes: lista y guardado.

use pendientes_core::{Error, tiempo};
use tauri::State;

use crate::dto::{Pendiente, PendienteEntrada};
use crate::estado::Estado;

/// Lee un pendiente recién guardado para devolverlo con sus datos finales.
pub(crate) fn leer(db: &pendientes_core::db::Db, id: i64) -> pendientes_core::Resultado<Pendiente> {
    db.pendientes()?
        .into_iter()
        .find(|p| p.id == id)
        .map(Into::into)
        .ok_or_else(|| Error::NoExiste(format!("no existe el pendiente #{id}")))
}

#[tauri::command(async)]
pub fn pendientes(st: State<'_, Estado>) -> Result<Vec<Pendiente>, String> {
    st.con(|d| Ok(d.db.pendientes()?.into_iter().map(Into::into).collect()))
}

#[tauri::command(async)]
pub fn guardar_pendiente(st: State<'_, Estado>, p: PendienteEntrada) -> Result<Pendiente, String> {
    if p.titulo.trim().is_empty() {
        return Err("Escribe qué tienes pendiente.".into());
    }
    let p = p.into();
    st.cambiar(|d| {
        let id = d.db.guardar_pendiente(&p, tiempo::ahora())?;
        leer(d.db, id)
    })
}

#[tauri::command(async)]
pub fn eliminar_pendiente(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_pendiente(id))
}
