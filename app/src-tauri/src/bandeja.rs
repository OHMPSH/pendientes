//! Icono de la bandeja: clic para abrir, menú con Abrir, Revisar ahora y Salir.

use pendientes_core::config::carpeta_de_prueba;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle};

use crate::comandos::ajustes::revisar_ahora;
use crate::ventana;

pub fn crear(app: &App) -> tauri::Result<()> {
    let abrir = MenuItem::with_id(app, "abrir", "Abrir Pendientes", true, None::<&str>)?;
    let revisar = MenuItem::with_id(app, "revisar", "Revisar ahora", true, None::<&str>)?;
    let salir = MenuItem::with_id(app, "salir", "Salir", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &abrir,
            &revisar,
            &PredefinedMenuItem::separator(app)?,
            &salir,
        ],
    )?;

    let mut icono = TrayIconBuilder::with_id("bandeja")
        .tooltip(if carpeta_de_prueba().is_some() {
            "Pendientes de prueba"
        } else {
            "Pendientes"
        })
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app: &AppHandle, ev| match ev.id().as_ref() {
            "abrir" => ventana::mostrar(app),
            "revisar" => {
                if let Err(e) = revisar_ahora() {
                    eprintln!("{e}");
                }
            }
            "salir" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                ventana::mostrar(tray.app_handle());
            }
        });
    if let Some(img) = app.default_window_icon() {
        icono = icono.icon(img.clone());
    }
    icono.build(app)?;
    Ok(())
}
