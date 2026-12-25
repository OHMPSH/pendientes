//! Deseos y rutina.

use pendientes_core::{Error, tiempo};
use tauri::State;

use crate::dto::{Deseo, DeseoEntrada, Habito, HabitoEntrada};
use crate::estado::Estado;

#[tauri::command(async)]
pub fn deseos(st: State<'_, Estado>) -> Result<Vec<Deseo>, String> {
    st.con(|d| Ok(d.db.deseos()?.into_iter().map(Into::into).collect()))
}

#[tauri::command(async)]
pub fn guardar_deseo(st: State<'_, Estado>, d: DeseoEntrada) -> Result<Deseo, String> {
    if d.nombre.trim().is_empty() {
        return Err("Escribe qué deseas.".into());
    }
    let d = d.into();
    st.cambiar(|x| {
        let id = x.db.guardar_deseo(&d, tiempo::ahora())?;
        x.db.deseos()?
            .into_iter()
            .find(|d| d.id == id)
            .map(Into::into)
            .ok_or_else(|| Error::NoExiste(format!("no existe el deseo #{id}")))
    })
}

fn habito(db: &pendientes_core::db::Db, id: i64) -> pendientes_core::Resultado<Habito> {
    db.habitos()?
        .into_iter()
        .find(|h| h.id == id)
        .map(Into::into)
        .ok_or_else(|| Error::NoExiste(format!("no existe el hábito #{id}")))
}

#[tauri::command(async)]
pub fn habitos(st: State<'_, Estado>) -> Result<Vec<Habito>, String> {
    st.con(|d| Ok(d.db.habitos()?.into_iter().map(Into::into).collect()))
}

#[tauri::command(async)]
pub fn marcar_habito(st: State<'_, Estado>, id: i64, dia: String) -> Result<Habito, String> {
    if tiempo::dia_semana(&dia).is_none() {
        return Err(format!("«{dia}» no es una fecha válida"));
    }
    st.cambiar(|d| {
        d.db.marcar_habito(id, &dia)?;
        habito(d.db, id)
    })
}

#[tauri::command(async)]
pub fn guardar_habito(st: State<'_, Estado>, h: HabitoEntrada) -> Result<Habito, String> {
    if h.nombre.trim().is_empty() || h.dias.is_empty() {
        return Err("El hábito necesita un nombre y al menos un día.".into());
    }
    let h = h.into();
    st.cambiar(|d| {
        let id = d.db.guardar_habito(&h, tiempo::ahora())?;
        habito(d.db, id)
    })
}

#[tauri::command(async)]
pub fn eliminar_deseo(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_deseo(id))
}

#[tauri::command(async)]
pub fn eliminar_habito(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_habito(id))
}
