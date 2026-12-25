//! Comandos de revisión manual: revisar, asignar y descartar (salida en texto).

use std::path::Path;

use pendientes_core::config::Config;
use pendientes_core::db::Db;
use pendientes_core::reglas::MotorReglas;
use pendientes_core::{Error, Resultado, raspberry, revision, tiempo};

use crate::registro;

/// Abre configuración, base y reglas.
fn abrir(config: &Path) -> Resultado<(Config, Db, MotorReglas)> {
    let cfg = Config::cargar(config)?;
    let ruta = cfg.ruta_reglas();
    let texto = std::fs::read_to_string(&ruta).map_err(|e| Error::archivo(&ruta, e))?;
    let reglas = MotorReglas::desde_toml(&texto)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    Ok((cfg, db, reglas))
}

/// `motor revisar`: correos que esperan decisión, con filas sugeridas del Excel.
pub fn revisar(config: &Path) -> Resultado<()> {
    let (_, db, reglas) = abrir(config)?;
    let lista = revision::lista(&db, &reglas)?;
    if lista.is_empty() {
        println!("No hay correos por revisar.");
        return Ok(());
    }
    for (ev, sugeridas) in &lista {
        let marca = if ev.resultado == "revisar" {
            "revisar"
        } else {
            "sin vacante"
        };
        println!(
            "#{} {} [{}] {} ({marca})",
            ev.id,
            ev.fecha.get(..10).unwrap_or(&ev.fecha),
            ev.reglas,
            ev.asunto.trim()
        );
        for v in sugeridas {
            println!(
                "      fila {}: {} — {} ({}{})",
                v.fila_excel.unwrap_or(0),
                v.puesto,
                v.empresa,
                v.estado,
                if v.activa { "" } else { ", cerrada" }
            );
        }
    }
    println!(
        "\n{} correos. Usa: motor asignar <#> <fila>   o   motor descartar <#>",
        lista.len()
    );
    Ok(())
}

/// `motor asignar <evento> <fila>`.
pub fn asignar(config: &Path, args: &[String]) -> Resultado<()> {
    let [evento, fila] = args else {
        return Err(Error::Revision(
            "uso: motor asignar <#correo> <fila del Excel>".into(),
        ));
    };
    let evento = numero(evento)?;
    let fila = numero(fila)? as u32;
    let (cfg, _, reglas) = abrir(config)?;
    let r = revision::asignar_en_base(&cfg, &reglas, evento, fila, tiempo::ahora())?;
    let estado = r.estado.map_or("sin cambio de estado".to_string(), |e| {
        format!("estado {}", e.como_texto())
    });
    let excel = if r.escrito_en_excel {
        "; cierre escrito en el Excel"
    } else if r.en_espera {
        "; el Excel está abierto: el cierre se escribirá en la siguiente corrida"
    } else {
        ""
    };
    registro::info(&format!(
        "Correo #{evento} asignado a la fila {fila} ({estado}{excel})."
    ));
    for e in &r.errores {
        registro::error(e);
    }
    Ok(())
}

/// `motor descartar <evento>`.
pub fn descartar(config: &Path, args: &[String]) -> Resultado<()> {
    let [evento] = args else {
        return Err(Error::Revision("uso: motor descartar <#correo>".into()));
    };
    let evento = numero(evento)?;
    let cfg = Config::cargar(config)?;
    raspberry::con_base(&cfg, |db| revision::descartar(db, evento))?;
    registro::info(&format!("Correo #{evento} descartado."));
    Ok(())
}

/// Acepta "12" o "#12".
fn numero(texto: &str) -> Resultado<i64> {
    texto
        .trim_start_matches('#')
        .parse()
        .map_err(|_| Error::Revision(format!("«{texto}» no es un número")))
}
