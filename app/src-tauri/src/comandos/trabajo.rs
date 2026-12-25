//! Modo «Busco trabajo» / «Tengo trabajo».

use pendientes_core::trabajo;
use tauri::State;

use crate::dto::ModoTrabajo;
use crate::estado::Estado;

#[tauri::command(async)]
pub fn modo_trabajo(st: State<'_, Estado>) -> Result<ModoTrabajo, String> {
    st.con(|d| {
        let p = trabajo::preferencias(&d.db)?;
        Ok(ModoTrabajo {
            con_trabajo: p.con_trabajo,
            sueldo_minimo: p.sueldo_minimo,
            sueldo_actual: trabajo::sueldo_actual(&d.db)?,
        })
    })
}

#[tauri::command(async)]
pub fn guardar_modo_trabajo(st: State<'_, Estado>, m: ModoTrabajo) -> Result<(), String> {
    st.con(|d| {
        trabajo::guardar_preferencias(
            &d.db,
            &trabajo::Preferencias {
                con_trabajo: m.con_trabajo,
                sueldo_minimo: m.sueldo_minimo,
            },
        )
    })
}
