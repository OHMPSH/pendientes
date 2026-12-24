//! `motor mcp`: atiende a Claude por la entrada y la salida estándar hasta que la cierra.

use std::io::{BufRead, Write};
use std::path::Path;

use pendientes_core::config::Config;
use pendientes_core::{Resultado, mcp, tiempo};

pub fn atender(config: &Path) -> Resultado<()> {
    let base = Config::cargar(config)?.ruta_base_datos();
    let mut salida = std::io::stdout().lock();
    for linea in std::io::stdin().lock().lines() {
        let linea = linea?;
        if linea.trim().is_empty() {
            continue;
        }
        if let Some(respuesta) = mcp::responder(&linea, &base, tiempo::ahora()) {
            writeln!(salida, "{respuesta}")?;
            salida.flush()?;
        }
    }
    Ok(())
}
