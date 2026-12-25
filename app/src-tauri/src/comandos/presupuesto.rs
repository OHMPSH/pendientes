//! Presupuesto: salario, apartados, suscripciones, deudas y movimientos.

use pendientes_core::db::{Apartado, Deuda, Movimiento, Presupuesto, Suscripcion};
use tauri::State;

use super::hoy;
use crate::estado::Estado;

/// Lee todo el módulo. Antes pasa al historial los cobros que ya ocurrieron.
#[tauri::command(async)]
pub fn presupuesto(st: State<'_, Estado>) -> Result<Presupuesto, String> {
    st.con(|d| {
        // Con la Raspberry lo hace el motor en cada revisión.
        if d.cfg.raspberry.is_none() {
            d.db.registrar_cobros(&hoy())?;
        }
        d.db.presupuesto()
    })
}

#[tauri::command(async)]
pub fn guardar_salario(st: State<'_, Estado>, salario: i64, cada: String) -> Result<(), String> {
    st.cambiar(|d| d.db.guardar_salario(salario, &cada))
}

#[tauri::command(async)]
pub fn guardar_apartado(st: State<'_, Estado>, a: Apartado) -> Result<i64, String> {
    st.cambiar(|d| d.db.guardar_apartado(&a))
}

#[tauri::command(async)]
pub fn eliminar_apartado(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_apartado(id))
}

#[tauri::command(async)]
pub fn guardar_suscripcion(st: State<'_, Estado>, s: Suscripcion) -> Result<i64, String> {
    st.cambiar(|d| d.db.guardar_suscripcion(&s))
}

#[tauri::command(async)]
pub fn eliminar_suscripcion(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_suscripcion(id))
}

#[tauri::command(async)]
pub fn guardar_deuda(st: State<'_, Estado>, d: Deuda) -> Result<i64, String> {
    st.cambiar(|x| x.db.guardar_deuda(&d))
}

#[tauri::command(async)]
pub fn eliminar_deuda(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_deuda(id))
}

#[tauri::command(async)]
pub fn guardar_movimiento(st: State<'_, Estado>, m: Movimiento) -> Result<i64, String> {
    st.cambiar(|d| d.db.guardar_movimiento(&m))
}

#[tauri::command(async)]
pub fn eliminar_movimiento(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.cambiar(|d| d.db.eliminar_movimiento(id))
}
