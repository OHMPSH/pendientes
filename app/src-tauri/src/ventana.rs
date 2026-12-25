//! La ventana principal se crea al abrir y se destruye al cerrar: con la ventana
//! cerrada solo queda el proceso de la bandeja, sin webview en memoria.

use pendientes_core::config::carpeta_de_prueba;
use pendientes_core::{resumen_dia, tiempo};
use tauri::window::Color;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::estado::Estado;

pub const ETIQUETA: &str = "principal";
/// Última jornada en que se abrió la ventana.
pub const ULTIMA_APERTURA: &str = "ultima_apertura";

/// Trae al frente la ventana si existe; si no, la crea.
pub fn mostrar(app: &AppHandle) {
    // Si no se puede anotar, lo peor que pasa es que la app se abra otra vez hoy.
    let _ = app.state::<Estado>().con(|d| {
        d.db.fijar_ajuste(ULTIMA_APERTURA, &resumen_dia::jornada(tiempo::ahora()))
    });
    if let Some(w) = app.get_webview_window(ETIQUETA) {
        // Fallos aquí solo significan que la ventana se está cerrando: no hay nada que hacer.
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let creada = WebviewWindowBuilder::new(app, ETIQUETA, WebviewUrl::App("index.html".into()))
        .title(if carpeta_de_prueba().is_some() {
            "Pendientes de prueba"
        } else {
            "Pendientes"
        })
        .inner_size(1280.0, 820.0)
        .min_inner_size(900.0, 600.0)
        .center()
        // Sin barra de título de Windows: la app dibuja la suya (BarraVentana.svelte).
        .decorations(false)
        // El mismo negro de la app, para que no parpadee en blanco al abrir.
        .background_color(Color(0, 0, 0, 255))
        .build();
    if let Err(e) = creada {
        eprintln!("no se pudo abrir la ventana: {e}");
    }
}
