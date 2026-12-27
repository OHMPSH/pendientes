//! Motor de Pendientes, sin interfaz.
//!   motor init     crea config.toml y reglas.toml de ejemplo
//!   motor login [--nombre TEXTO]  conecta una cuenta de Gmail (abre el navegador)
//!   motor cuentas  cuentas conectadas, su sesión y su última revisión
//!   motor logout [correo]  quita una cuenta (sin correo: la de trabajo)
//!   motor sin-regla [días] remitentes frecuentes sin regla (30 días por defecto)
//!   motor run      una corrida, con el resumen si es su hora, y termina (Programador de tareas)
//!   motor revisar-ahora  como run, pero la Raspberry revisa el correo en ese momento
//!   motor sincronizar  se pone al día con la Raspberry, sin revisar correo aquí
//!   motor redactar  lo mismo, sin mandarlo al celular
//!   motor intercambiar  recibe cambios de la laptop y contesta con la base (lo usa la laptop)
//!   motor aviso-falla <id>  guarda y manda al celular una falla de la Raspberry (lo usa su monitoreo)
//!   motor aviso-directo <id> <título> <cuerpo>  igual, sin abrir la base principal
//!   motor claude   si Claude tiene sesión aquí (lo usa la laptop)
//!   motor estrenar-raspberry  copia allá la base, las reglas y los accesos (una sola vez)
//!   motor exportar-sesiones  accesos de Google para la Raspberry (solo hacia otro programa)
//!   motor estado   resumen de la última corrida
//!   motor reprocesar  vuelve a revisar los últimos días con las reglas actuales
//!   motor excel    abre el Excel
//!   motor probar-aviso  manda un aviso de prueba al celular (la app y ntfy)
//!   motor avisos-telefono  a qué teléfonos avisar (lo usa la laptop; nunca en pantalla)
//!   motor revisar  correos por revisar con filas sugeridas del Excel
//!   motor asignar <#> <fila>  aplica el estado del correo a esa fila (cierres → Excel)
//!   motor descartar <#>       marca el correo como revisado sin cambios
//!   motor mcp      conexión con Claude (solo lectura; lo abre Claude, no se usa a mano)
//!   motor vincular-telefono  código para usar Pendientes en un teléfono (lo da la Raspberry)
//!   motor telefonos  teléfonos vinculados
//!   motor desvincular-telefono [#]  quita uno, o todos; deja de entrar en ese momento
//!   motor telefono  atiende una visita del teléfono (lo llama systemd en la Raspberry)
//! Opción: --config RUTA (por defecto %APPDATA%\Pendientes\config.toml).

// Sin ventana de consola al correr desde el Programador de tareas.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod celular;
mod comandos;
mod consola;
mod cuentas;
mod mcp;
mod notificar;
mod registro;
mod revision;
mod telefono;

use std::path::PathBuf;
use std::process::ExitCode;

const AYUDA: &str =
    "Uso: motor <init|run|estado|excel|reprocesar|probar-aviso|cuentas> [--config RUTA]
       motor login [--nombre TEXTO] | motor logout [correo] | motor sin-regla [días]
       motor revisar | motor asignar <#correo> <fila> | motor descartar <#correo>
       motor vincular-telefono | motor telefonos | motor desvincular-telefono [#]";

fn main() -> ExitCode {
    consola::adjuntar();
    let mut args = std::env::args().skip(1);
    let mut comando = None;
    let mut config = None;
    let mut extra: Vec<String> = Vec::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--config" => config = args.next().map(PathBuf::from),
            "-h" | "--help" | "ayuda" => {
                println!("{AYUDA}");
                return ExitCode::SUCCESS;
            }
            _ if comando.is_none() => comando = Some(a),
            // Argumentos de asignar/descartar.
            _ if matches!(
                comando.as_deref(),
                Some(
                    "asignar"
                        | "descartar"
                        | "login"
                        | "logout"
                        | "sin-regla"
                        | "aviso-falla"
                        | "aviso-directo"
                        | "desvincular-telefono"
                )
            ) =>
            {
                extra.push(a)
            }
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
        Some("login") => cuentas::login(&config, &extra),
        Some("cuentas") => cuentas::cuentas(&config),
        Some("sin-regla") => cuentas::sin_regla(&config, &extra),
        Some("run") => comandos::run(&config),
        Some("revisar-ahora") => comandos::revisar_ahora(&config),
        Some("sincronizar") => comandos::sincronizar(&config),
        Some("redactar") => comandos::redactar(&config),
        Some("intercambiar") => comandos::intercambiar(&config),
        Some("aviso-falla") => comandos::aviso_falla(&config, &extra),
        Some("aviso-directo") => comandos::aviso_directo(&config, &extra),
        Some("estrenar-raspberry") => comandos::estrenar_raspberry(&config),
        Some("claude") => comandos::claude(&config),
        Some("exportar-sesiones") => cuentas::exportar_sesiones(&config),
        Some("estado") => comandos::estado(&config),
        Some("logout") => cuentas::logout(&config, &extra),
        Some("excel") => comandos::excel(&config),
        Some("probar-aviso") => comandos::probar_aviso(&config),
        Some("revisar") => revision::revisar(&config),
        Some("asignar") => revision::asignar(&config, &extra),
        Some("descartar") => revision::descartar(&config, &extra),
        Some("mcp") => mcp::atender(&config),
        Some("telefono") => telefono::atender(&config),
        Some("vincular-telefono") => telefono::vincular(&config),
        Some("telefonos") => telefono::lista(&config),
        Some("avisos-telefono") => celular::exportar(&config),
        Some("desvincular-telefono") => telefono::desvincular(&config, &extra),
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
