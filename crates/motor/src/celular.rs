//! Avisos a la app del teléfono. La Raspberry conoce los teléfonos por `telefono.db`; la laptop
//! guarda una copia en el Credential Manager, para avisar ella cuando la Raspberry no está.

use std::io::IsTerminal;
use std::path::Path;
use std::time::Duration;

use pendientes_core::avisos::push::{Canal, Envio, Mensaje};
use pendientes_core::config::Config;
use pendientes_core::raspberry::Raspberry;
use pendientes_core::telefono::acceso::Accesos;
use pendientes_core::telefono::ruta_accesos;
use pendientes_core::{Error, Resultado, tiempo};

use crate::registro;

const LIMITE: Duration = Duration::from_secs(10);
/// Cada cuánto la laptop vuelve a pedir la copia.
#[cfg(windows)]
const REFRESCAR: i64 = 12 * 3600;

fn accesos(cfg: &Config) -> Resultado<Accesos> {
    Accesos::abrir(&ruta_accesos(&cfg.ruta_base_datos()))
}

/// Lo manda a los teléfonos con notificaciones. `false` si no hay ninguno; error si a ninguno llegó.
pub fn avisar(cfg: &Config, m: &Mensaje) -> Resultado<bool> {
    let suyos = if cfg.raspberry.is_none() {
        Some(accesos(cfg)?)
    } else {
        None
    };
    let canal = match &suyos {
        Some(a) => a.canal()?,
        None => copia()?,
    };
    let mut enviado = false;
    let mut falla = None;
    for (d, r) in canal
        .destinos
        .iter()
        .zip(canal.enviar(m, LIMITE, tiempo::ahora()))
    {
        match r {
            Ok(Envio::Enviado) => enviado = true,
            Ok(Envio::YaNoExiste) => {
                registro::info("Un teléfono quitó las notificaciones.");
                if let Some(a) = &suyos {
                    a.quitar_destino(&d.direccion)?;
                }
            }
            Err(e) => falla = Some(e),
        }
    }
    match falla {
        Some(e) if !enviado => Err(e),
        Some(e) => {
            registro::error(&e.to_string());
            Ok(true)
        }
        None => Ok(enviado),
    }
}

/// `motor avisos-telefono`: la copia para la laptop. Lleva una clave: nunca a la pantalla.
pub fn exportar(config: &Path) -> Resultado<()> {
    if std::io::stdout().is_terminal() {
        return Err(Error::Secretos(
            "esto no se muestra en pantalla; lo pide la laptop".into(),
        ));
    }
    let canal = accesos(&Config::cargar(config)?)?.canal()?;
    println!("{}", canal.a_texto()?);
    Ok(())
}

#[cfg(windows)]
mod laptop {
    use super::*;
    use pendientes_core::secretos;

    /// Cuándo se pidió y lo que contestó, en dos renglones.
    fn guardada() -> Resultado<Option<(i64, Canal)>> {
        Ok(secretos::leer_avisos()?.and_then(|t| {
            let (cuando, canal) = t.split_once('\n')?;
            Some((cuando.parse().ok()?, Canal::de_texto(canal).ok()?))
        }))
    }

    pub fn copia() -> Resultado<Canal> {
        Ok(guardada()?.map(|(_, c)| c).unwrap_or_default())
    }

    pub fn refrescar(r: &Raspberry) -> Resultado<()> {
        let ahora = tiempo::ahora();
        // Sin teléfonos se vuelve a pedir: puede que se acaben de activar las notificaciones.
        if guardada()?.is_some_and(|(cuando, c)| {
            !c.destinos.is_empty() && (0..REFRESCAR).contains(&(ahora - cuando))
        }) {
            return Ok(());
        }
        let canal = Canal::de_texto(&r.telefono("avisos-telefono")?)?;
        secretos::guardar_avisos(&format!("{ahora}\n{}", canal.a_texto()?))
    }
}

#[cfg(not(windows))]
mod laptop {
    use super::*;

    pub fn copia() -> Resultado<Canal> {
        Err(Error::Aviso("aquí no hay copia de los teléfonos".into()))
    }

    pub fn refrescar(_r: &Raspberry) -> Resultado<()> {
        Ok(())
    }
}

use laptop::copia;

/// Con la Raspberry a la mano, la laptop actualiza su copia. Un error no detiene lo demás.
pub fn refrescar(r: &Raspberry) {
    if let Err(e) = laptop::refrescar(r) {
        registro::error(&e.to_string());
    }
}
