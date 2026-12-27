//! Pendientes en el teléfono: la visita (en la Raspberry) y los teléfonos vinculados.

use std::io::{stdin, stdout};
use std::path::Path;

use pendientes_core::config::Config;
use pendientes_core::telefono::acceso::{Accesos, MINUTOS};
use pendientes_core::telefono::{self, ruta_accesos};
use pendientes_core::tiempo::{self, dia_mes_iso};
use pendientes_core::{Error, Resultado};

/// `motor telefono`: atiende una visita que le pasa systemd y termina.
pub fn atender(config: &Path) -> Resultado<()> {
    let base = Config::cargar(config)?.ruta_base_datos();
    telefono::atender(stdin().lock(), stdout().lock(), &base, tiempo::ahora())
}

/// En la laptop se lo pide a la Raspberry; en ella, lo hace.
fn aqui_o_alla(
    config: &Path,
    orden: &str,
    aqui: impl FnOnce(&Accesos) -> Resultado<()>,
) -> Resultado<()> {
    let cfg = Config::cargar(config)?;
    match &cfg.raspberry {
        Some(r) => {
            print!("{}", r.telefono(orden)?);
            Ok(())
        }
        None => aqui(&Accesos::abrir(&ruta_accesos(&cfg.ruta_base_datos()))?),
    }
}

/// Muestra un código para vincular un teléfono. No pasa por la bitácora.
pub fn vincular(config: &Path) -> Resultado<()> {
    aqui_o_alla(config, "vincular-telefono", |a| {
        let c = a.nuevo_codigo(tiempo::ahora())?;
        println!("{} {}", &c[..4], &c[4..]);
        eprintln!("Escríbelo en el teléfono. Sirve una vez, durante {MINUTOS} minutos.");
        Ok(())
    })
}

pub fn lista(config: &Path) -> Resultado<()> {
    aqui_o_alla(config, "telefonos", |a| {
        for t in a.telefonos()? {
            println!(
                "{}\t{}\tvinculado el {}\tentró el {}",
                t.id,
                t.nombre,
                dia_mes_iso(&t.vinculado),
                dia_mes_iso(&t.visto)
            );
        }
        Ok(())
    })
}

/// Sin número, los quita todos.
pub fn desvincular(config: &Path, extra: &[String]) -> Resultado<()> {
    let id = match extra {
        [] => None,
        [n] => Some(n.parse::<i64>().map_err(|_| {
            Error::Revision("Escribe el número que sale en `motor telefonos`.".into())
        })?),
        _ => return Err(Error::Revision("Solo uno a la vez.".into())),
    };
    let orden = id.map_or("desvincular-telefono".into(), |n| {
        format!("desvincular-telefono {n}")
    });
    aqui_o_alla(config, &orden, |a| {
        println!("{}", a.desvincular(id)?);
        Ok(())
    })
}
