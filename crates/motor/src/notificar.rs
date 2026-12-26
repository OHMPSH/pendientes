//! Notificaciones nativas de Windows para los avisos urgentes.

/// Un aviso y la dirección que se abre al darle clic (vacía si no lleva a ningún lado).
pub struct Aviso {
    pub titulo: String,
    pub cuerpo: String,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub enlace: String,
}

/// Notificaciones en pantalla que todavía se pueden pulsar.
pub struct EnPantalla {
    #[cfg(windows)]
    clics: std::sync::mpsc::Receiver<Option<String>>,
    #[cfg(windows)]
    faltan: usize,
}

/// Muestra a lo más 3 notificaciones; si hay más, una cuarta con el total restante.
pub fn urgentes(avisos: &[Aviso]) -> EnPantalla {
    const MAX: usize = 3;
    let en_pantalla = mostrar_con_enlace(&avisos[..avisos.len().min(MAX)]);
    if avisos.len() > MAX {
        mostrar(
            "Pendientes",
            &format!("y {} avisos urgentes más", avisos.len() - MAX),
        );
    }
    en_pantalla
}

#[cfg(windows)]
fn toast(titulo: &str, cuerpo: &str) -> tauri_winrt_notification::Toast {
    use tauri_winrt_notification::Toast;
    // El id de PowerShell está registrado en todo Windows; así no hace falta instalar un acceso directo.
    Toast::new(Toast::POWERSHELL_APP_ID)
        .title(titulo)
        .text1(cuerpo)
}

#[cfg(windows)]
fn mostrar_con_enlace(avisos: &[Aviso]) -> EnPantalla {
    let (envia, clics) = std::sync::mpsc::channel();
    let mut faltan = 0;
    for a in avisos {
        let (clic, cierre, enlace) = (envia.clone(), envia.clone(), a.enlace.clone());
        let r = toast(&a.titulo, &a.cuerpo)
            .on_activated(move |_| {
                let _ = clic.send(Some(enlace.clone()));
                Ok(())
            })
            .on_dismissed(move |_| {
                let _ = cierre.send(None);
                Ok(())
            })
            .show();
        match r {
            Ok(()) => faltan += 1,
            Err(e) => {
                crate::registro::error(&format!("no se pudo mostrar la notificación: {e}"));
            }
        }
    }
    EnPantalla { clics, faltan }
}

impl EnPantalla {
    /// Espera a que las notificaciones se pulsen o desaparezcan (como mucho 30 s) y abre las
    /// pulsadas. Windows solo avisa del clic mientras el motor sigue abierto.
    #[cfg(windows)]
    pub fn atender_clics(self, abrir: impl Fn(&str)) {
        use std::time::{Duration, Instant};
        let fin = Instant::now() + Duration::from_secs(30);
        for _ in 0..self.faltan {
            let Ok(clic) = self
                .clics
                .recv_timeout(fin.saturating_duration_since(Instant::now()))
            else {
                return;
            };
            if let Some(enlace) = clic.filter(|e| !e.is_empty()) {
                abrir(&enlace);
            }
        }
    }

    #[cfg(not(windows))]
    pub fn atender_clics(self, _abrir: impl Fn(&str)) {}
}

#[cfg(windows)]
pub fn mostrar(titulo: &str, cuerpo: &str) {
    if let Err(e) = toast(titulo, cuerpo).show() {
        crate::registro::error(&format!("no se pudo mostrar la notificación: {e}"));
    }
}

#[cfg(not(windows))]
fn mostrar_con_enlace(avisos: &[Aviso]) -> EnPantalla {
    for a in avisos {
        mostrar(&a.titulo, &a.cuerpo);
    }
    EnPantalla {}
}

#[cfg(not(windows))]
pub fn mostrar(titulo: &str, cuerpo: &str) {
    crate::registro::info(&format!("AVISO: {titulo} — {cuerpo}"));
}
