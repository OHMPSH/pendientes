//! Motor de Pendientes, sin interfaz.
//!   motor init     crea config.toml y reglas.toml de ejemplo
//!   motor login    inicia sesión con Google (abre el navegador)
//!   motor run      una corrida y termina (Programador de tareas)
//!   motor estado   resumen de la última corrida
//!   motor logout   borra la sesión guardada
//!   motor reprocesar  vuelve a revisar los últimos días con las reglas actuales
//!   motor excel    abre el Excel
//!   motor probar-aviso  manda un aviso de prueba al celular (ntfy)
//! Opción: --config RUTA (por defecto %APPDATA%\Pendientes\config.toml).

// Sin ventana de consola al correr desde el Programador de tareas.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod comandos;
mod consola;
mod notificar;
mod registro;

use std::path::PathBuf;
use std::process::ExitCode;

const AYUDA: &str =
    "Uso: motor <init|login|run|estado|excel|reprocesar|probar-aviso|logout> [--config RUTA]";

fn main() -> ExitCode {
    consola::adjuntar();
    let mut args = std::env::args().skip(1);
    let mut comando = None;
    let mut config = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--config" => config = args.next().map(PathBuf::from),
            "-h" | "--help" | "ayuda" => {
                println!("{AYUDA}");
                return ExitCode::SUCCESS;
            }
            _ if comando.is_none() => comando = Some(a),
            otro => {
                eprintln!("argumento desconocido: {otro}\n{AYUDA}");
                return ExitCode::from(2);
            }
        }
    }
    let config =
        config.unwrap_or_else(|| pendientes_core::config::carpeta_config().join("config.toml"));

    let resultado = match comando.as_deref() {
        Some("init") => comandos::init(&config),
        Some("login") => comandos::login(&config),
        Some("run") => comandos::run(&config),
        Some("estado") => comandos::estado(&config),
        Some("logout") => comandos::logout(&config),
        Some("excel") => comandos::excel(&config),
        Some("probar-aviso") => comandos::probar_aviso(&config),
        Some("reprocesar") => comandos::reprocesar(&config),
        _ => {
            eprintln!("{AYUDA}");
            return ExitCode::from(2);
        }
    };
    match resultado {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            registro::error(&format!("{e}"));
            ExitCode::FAILURE
        }
    }
}
