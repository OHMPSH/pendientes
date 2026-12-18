//! App de escritorio de Pendientes: interfaz sobre la base SQLite del motor.

// Sin ventana de consola en Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod comandos;
mod dto;
mod estado;

use comandos::{ajustes, correo, pendientes, personal, postulaciones};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(estado::Estado::iniciar())
        .invoke_handler(tauri::generate_handler![
            comandos::estado_app,
            comandos::contadores,
            comandos::contadores_vista,
            postulaciones::resumen,
            postulaciones::vacantes,
            postulaciones::historial,
            postulaciones::por_revisar,
            postulaciones::asignar,
            postulaciones::descartar,
            pendientes::pendientes,
            pendientes::guardar_pendiente,
            correo::correos,
            correo::atender_correo,
            correo::leer_correo,
            correo::pendiente_de_correo,
            personal::deseos,
            personal::guardar_deseo,
            personal::habitos,
            personal::marcar_habito,
            personal::guardar_habito,
            personal::eventos,
            ajustes::ajustes,
            ajustes::guardar_ajustes,
            ajustes::revisar_ahora,
            ajustes::abrir_excel,
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar la app");
}
