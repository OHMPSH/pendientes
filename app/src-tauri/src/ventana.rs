//! La ventana principal se crea al abrir y se destruye al cerrar: con la ventana
//! cerrada solo queda el proceso de la bandeja, sin webview en memoria.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub const ETIQUETA: &str = "principal";

/// Trae al frente la ventana si existe; si no, la crea.
pub fn mostrar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(ETIQUETA) {
        // Fallos aquí solo significan que la ventana se está cerrando: no hay nada que hacer.
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let creada = WebviewWindowBuilder::new(app, ETIQUETA, WebviewUrl::App("index.html".into()))
        .title("Pendientes")
        .inner_size(1280.0, 820.0)
        .min_inner_size(900.0, 600.0)
        .center()
        .build();
    if let Err(e) = creada {
        eprintln!("no se pudo abrir la ventana: {e}");
    }
}
