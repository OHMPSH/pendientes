//! App de escritorio de Pendientes: interfaz sobre la base SQLite del motor. Vive en la
//! bandeja; la ventana se crea al abrirla y se destruye al cerrarla.

// Sin ventana de consola en Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod arranque;
mod bandeja;
mod comandos;
mod dto;
mod estado;
mod programada;
mod ventana;

use comandos::{
    ajustes, calendario, correo, pendientes, personal, postulaciones, presupuesto, raspberry,
    resumen, telefono, trabajo,
};
use pendientes_core::config::carpeta_de_prueba;
use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::MacosLauncher;

/// Argumento con el que arranca junto con Windows: solo bandeja, sin ventana.
const ARG_BANDEJA: &str = "--bandeja";

fn main() {
    let app = tauri::Builder::default()
        // Primero: una segunda copia solo muestra la que ya está abierta y termina.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            ventana::mostrar(app)
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![ARG_BANDEJA]),
        ))
        .plugin(tauri_plugin_opener::init())
        .manage(estado::Estado::iniciar())
        .setup(|app| {
            bandeja::crear(app)?;
            // La app de prueba no se registra para arrancar con Windows.
            if carpeta_de_prueba().is_none() {
                arranque::reponer(app.handle());
            }
            app.manage(programada::iniciar(app.handle().clone()));
            if !std::env::args().any(|a| a == ARG_BANDEJA) {
                ventana::mostrar(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::estado_app,
            comandos::contadores,
            comandos::contadores_vista,
            postulaciones::resumen,
            postulaciones::vacantes,
            postulaciones::historial,
            postulaciones::accesos,
            postulaciones::abrir_plataforma,
            postulaciones::por_revisar,
            postulaciones::asignar,
            postulaciones::descartar,
            postulaciones::descartar_todos,
            trabajo::modo_trabajo,
            trabajo::guardar_modo_trabajo,
            postulaciones::recuperar,
            pendientes::pendientes,
            pendientes::guardar_pendiente,
            pendientes::eliminar_pendiente,
            correo::correos,
            correo::correos_con_id,
            correo::atender_correo,
            correo::leer_correo,
            correo::abrir_correo,
            correo::pendiente_de_correo,
            personal::deseos,
            personal::guardar_deseo,
            personal::eliminar_deseo,
            personal::habitos,
            personal::marcar_habito,
            personal::guardar_habito,
            personal::eliminar_habito,
            presupuesto::presupuesto,
            presupuesto::guardar_salario,
            presupuesto::guardar_apartado,
            presupuesto::eliminar_apartado,
            presupuesto::guardar_suscripcion,
            presupuesto::eliminar_suscripcion,
            presupuesto::guardar_deuda,
            presupuesto::eliminar_deuda,
            presupuesto::guardar_movimiento,
            presupuesto::eliminar_movimiento,
            resumen::resumen_dia,
            resumen::actualizar_resumen,
            resumen::estado_claude,
            resumen::conectar_claude,
            resumen::desconectar_claude,
            raspberry::estado_raspberry,
            telefono::vincular_telefono,
            telefono::telefonos,
            telefono::desvincular_telefono,
            raspberry::guardar_automatico,
            raspberry::visto_sin_juntar,
            raspberry::ponerse_al_dia,
            raspberry::monitoreo,
            raspberry::fallas_raspberry,
            raspberry::visto_fallas,
            raspberry::abrir_dashboard,
            calendario::eventos,
            calendario::calendarios,
            calendario::configurar_calendario,
            calendario::abrir_evento,
            ajustes::ajustes,
            ajustes::guardar_ajustes,
            ajustes::revisar_ahora,
            ajustes::conectar_cuenta,
            ajustes::quitar_cuenta,
            ajustes::posicion_gmail,
            ajustes::abrir_excel,
        ])
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar la app");

    app.run(|_app, ev| {
        // Cerrar la última ventana no termina la app: queda en la bandeja.
        // Solo "Salir" (app.exit con código) la termina.
        if let RunEvent::ExitRequested {
            code: None, api, ..
        } = ev
        {
            api.prevent_exit();
        }
    });
}
