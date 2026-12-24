//! Abre direcciones en el navegador elegido en config.toml o en el predeterminado.

use std::path::Path;
use std::process::Command;

use crate::error::Resultado;

/// Abre `url` con `navegador`; si no hay o ya no está instalado, con el predeterminado.
pub fn abrir(url: &str, navegador: Option<&Path>) -> Resultado<()> {
    match navegador.filter(|n| n.is_file()) {
        Some(n) => Command::new(n).arg(url).spawn()?,
        None => predeterminado(url).spawn()?,
    };
    Ok(())
}

#[cfg(windows)]
fn predeterminado(url: &str) -> Command {
    let mut c = Command::new("rundll32");
    c.args(["url.dll,FileProtocolHandler", url]);
    c
}

#[cfg(not(windows))]
fn predeterminado(url: &str) -> Command {
    let mut c = Command::new("xdg-open");
    c.arg(url);
    c
}
