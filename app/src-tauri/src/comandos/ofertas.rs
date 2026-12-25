//! Modo «Busco trabajo» / «Tengo trabajo» y la lista de ofertas.

use pendientes_core::ofertas;
use tauri::State;

use crate::dto::{CorreoOferta, ModoTrabajo};
use crate::estado::Estado;

#[tauri::command(async)]
pub fn ofertas(st: State<'_, Estado>) -> Result<Vec<CorreoOferta>, String> {
    st.con(|d| Ok(d.db.ofertas()?.into_iter().map(Into::into).collect()))
}

/// Quita una oferta de la lista (`vista`) o la devuelve, para «Deshacer».
#[tauri::command(async)]
pub fn oferta_vista(st: State<'_, Estado>, id: i64, vista: bool) -> Result<(), String> {
    st.con(|d| d.db.marcar_oferta_vista(id, vista))
}

#[tauri::command(async)]
pub fn modo_trabajo(st: State<'_, Estado>) -> Result<ModoTrabajo, String> {
    st.con(|d| {
        let p = ofertas::preferencias(&d.db)?;
        Ok(ModoTrabajo {
            con_trabajo: p.con_trabajo,
            sueldo_minimo: p.sueldo_minimo,
            empresas: p.empresas,
            sueldo_actual: ofertas::sueldo_actual(&d.db)?,
        })
    })
}

#[tauri::command(async)]
pub fn guardar_modo_trabajo(st: State<'_, Estado>, m: ModoTrabajo) -> Result<(), String> {
    st.con(|d| {
        ofertas::guardar_preferencias(
            &d.db,
            &ofertas::Preferencias {
                con_trabajo: m.con_trabajo,
                sueldo_minimo: m.sueldo_minimo,
                empresas: m.empresas,
            },
        )
    })
}
