//! Bitácora mínima: imprime en la terminal (si hay) y agrega a motor.log.

use std::io::Write;

fn escribir(nivel: &str, mensaje: &str) {
    let linea = format!(
        "{} [{nivel}] {mensaje}",
        pendientes_core::tiempo::iso(pendientes_core::tiempo::ahora())
    );
    let carpeta = pendientes_core::config::carpeta_datos();
    if std::fs::create_dir_all(&carpeta).is_ok()
        && let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(carpeta.join("motor.log"))
    {
        let _ = writeln!(f, "{linea}");
    }
    if nivel == "error" {
        eprintln!("{mensaje}");
    } else {
        println!("{mensaje}");
    }
}

pub fn info(mensaje: &str) {
    escribir("info", mensaje);
}

pub fn error(mensaje: &str) {
    escribir("error", mensaje);
}
