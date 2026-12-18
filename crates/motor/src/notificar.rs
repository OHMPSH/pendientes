//! Notificaciones nativas de Windows para los avisos urgentes.

/// Muestra a lo más 3 notificaciones; si hay más, una cuarta con el total restante.
pub fn urgentes(avisos: &[(String, String)]) {
    const MAX: usize = 3;
    for (titulo, cuerpo) in avisos.iter().take(MAX) {
        mostrar(titulo, cuerpo);
    }
    if avisos.len() > MAX {
        mostrar(
            "Pendientes",
            &format!("y {} avisos urgentes más", avisos.len() - MAX),
        );
    }
}

#[cfg(windows)]
pub fn mostrar(titulo: &str, cuerpo: &str) {
    use tauri_winrt_notification::Toast;
    // El id de PowerShell está registrado en todo Windows; así no hace falta instalar un acceso directo.
    if let Err(e) = Toast::new(Toast::POWERSHELL_APP_ID)
        .title(titulo)
        .text1(cuerpo)
        .show()
    {
        crate::registro::error(&format!("no se pudo mostrar la notificación: {e}"));
    }
}

#[cfg(not(windows))]
pub fn mostrar(titulo: &str, cuerpo: &str) {
    crate::registro::info(&format!("AVISO: {titulo} — {cuerpo}"));
}
