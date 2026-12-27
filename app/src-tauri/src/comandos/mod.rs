//! Comandos que la interfaz llama con `invoke`. Cada uno tiene el nombre de su
//! función en `app/src/lib/api.ts`, en snake_case. Corren en el pool de hilos de Tauri
//! (`async` en el atributo) para no frenar la ventana; el código es síncrono.

pub mod ajustes;
pub mod calendario;
pub mod correo;
pub mod pendientes;
pub mod personal;
pub mod postulaciones;
pub mod presupuesto;
pub mod raspberry;
pub mod resumen;
pub mod telefono;
pub mod trabajo;

use pendientes_core::tiempo::dia_local;
use tauri::State;

use crate::dto::EstadoApp;
use crate::estado::Estado;

/// Día de hoy según el reloj del sistema (no el del webview).
pub(crate) fn hoy() -> String {
    dia_local()
}

#[tauri::command(async)]
pub fn estado_app(st: State<'_, Estado>) -> EstadoApp {
    let error = st.error();
    EstadoApp {
        listo: error.is_none(),
        error,
        prueba: pendientes_core::config::carpeta_de_prueba().is_some(),
    }
}

#[tauri::command(async)]
pub fn contadores(
    st: State<'_, Estado>,
) -> Result<std::collections::HashMap<&'static str, i64>, String> {
    st.con(|d| pendientes_core::consultas::contadores(d.db, &hoy()))
}

#[tauri::command(async)]
pub fn contadores_vista(
    st: State<'_, Estado>,
    modulo: String,
) -> Result<std::collections::HashMap<String, i64>, String> {
    st.con(|d| pendientes_core::consultas::contadores_vista(d.db, &modulo, &hoy()))
}
