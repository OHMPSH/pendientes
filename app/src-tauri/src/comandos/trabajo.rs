//! Modo «Busco trabajo» / «Tengo trabajo».

use pendientes_core::{plazo, tiempo, trabajo};
use tauri::State;

use crate::dto::ModoTrabajo;
use crate::estado::Estado;

#[tauri::command(async)]
pub fn modo_trabajo(st: State<'_, Estado>) -> Result<ModoTrabajo, String> {
    st.con(|d| {
        let p = trabajo::preferencias(d.db)?;
        Ok(ModoTrabajo {
            con_trabajo: p.con_trabajo,
            sueldo_minimo: p.sueldo_minimo,
            sueldo_actual: trabajo::sueldo_actual(d.db)?,
            dias_sin_respuesta: p.dias_sin_respuesta,
            por_vencer: plazo::vencidas(d.db, p.dias_sin_respuesta, tiempo::ahora())?.len(),
        })
    })
}

#[tauri::command(async)]
pub fn guardar_modo_trabajo(st: State<'_, Estado>, m: ModoTrabajo) -> Result<(), String> {
    st.cambiar(|d| {
        trabajo::guardar_preferencias(
            d.db,
            &trabajo::Preferencias {
                con_trabajo: m.con_trabajo,
                sueldo_minimo: m.sueldo_minimo,
                dias_sin_respuesta: m.dias_sin_respuesta,
            },
        )
    })
}
