//! App de escritorio de Pendientes (etapa 3a: interfaz con datos de ejemplo).

// Sin ventana de consola en Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la app");
}
