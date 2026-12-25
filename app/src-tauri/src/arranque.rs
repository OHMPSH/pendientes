//! Arranque con Windows. El instalador borra la entrada de inicio al quitar la versión
//! anterior; si el usuario la tenía activada, la app la repone al abrirse.

use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::estado::Estado;

/// Estado de la entrada de inicio en Windows.
#[derive(Clone, Copy, PartialEq)]
enum Entrada {
    Existe,
    Falta,
    /// La apagó el usuario desde el Administrador de tareas: se respeta.
    Apagada,
}

/// Solo se repone lo que el usuario pidió y que nadie apagó a propósito.
fn toca_reponer(ajuste: Option<&str>, entrada: Entrada) -> bool {
    ajuste == Some("1") && entrada == Entrada::Falta
}

/// Repone la entrada de inicio si una actualización la borró.
pub fn reponer(app: &AppHandle) {
    let ajuste = app
        .state::<Estado>()
        .con(|d| d.db.ajuste("arranque"))
        .unwrap_or_default();
    if toca_reponer(ajuste.as_deref(), entrada(&app.package_info().name))
        && let Err(e) = app.autolaunch().enable()
    {
        eprintln!("no se pudo reponer el arranque con Windows: {e}");
    }
}

#[cfg(windows)]
fn entrada(nombre: &str) -> Entrada {
    use windows_registry::CURRENT_USER;
    const RAIZ: &str = r"Software\Microsoft\Windows\CurrentVersion";
    let aprobada = CURRENT_USER
        .open(format!(r"{RAIZ}\Explorer\StartupApproved\Run"))
        .and_then(|k| k.get_value(nombre));
    // El primer byte es par cuando está permitida e impar cuando se apagó.
    if aprobada.is_ok_and(|v| v.first().is_some_and(|b| b % 2 == 1)) {
        return Entrada::Apagada;
    }
    match CURRENT_USER
        .open(format!(r"{RAIZ}\Run"))
        .and_then(|k| k.get_string(nombre))
    {
        Ok(_) => Entrada::Existe,
        Err(_) => Entrada::Falta,
    }
}

/// Fuera de Windows ningún instalador la borra.
#[cfg(not(windows))]
fn entrada(_nombre: &str) -> Entrada {
    Entrada::Existe
}

#[cfg(test)]
mod pruebas {
    use super::{Entrada, toca_reponer};

    #[test]
    fn repone_solo_lo_que_el_usuario_activo() {
        assert!(toca_reponer(Some("1"), Entrada::Falta));
        assert!(!toca_reponer(Some("0"), Entrada::Falta));
        assert!(!toca_reponer(None, Entrada::Falta));
    }

    #[test]
    fn no_toca_la_que_existe_ni_la_apagada_en_windows() {
        assert!(!toca_reponer(Some("1"), Entrada::Existe));
        assert!(!toca_reponer(Some("1"), Entrada::Apagada));
    }
}
