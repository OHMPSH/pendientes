//! Teléfonos vinculados. Todo se hace en la Raspberry; aquí solo se le pide.

use pendientes_core::Error;
use serde::Serialize;
use tauri::State;

use crate::estado::Estado;

#[derive(Serialize)]
pub struct Telefono {
    id: i64,
    nombre: String,
    detalle: String,
}

/// `None`: no hay Raspberry o no contesta.
fn pedir(st: &State<'_, Estado>, orden: &str) -> Result<Option<String>, String> {
    let Some(r) = st.config()?.0.raspberry.clone() else {
        return Ok(None);
    };
    match r.telefono(orden) {
        Ok(t) => Ok(Some(t)),
        Err(Error::SinRaspberry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

const SIN_RED: &str = "La Raspberry no contesta. Vuelve a intentarlo cuando esté conectada.";

/// El código para escribir en el teléfono. No se guarda en la laptop.
#[tauri::command(async)]
pub fn vincular_telefono(st: State<'_, Estado>) -> Result<String, String> {
    let codigo = pedir(&st, "vincular-telefono")?.ok_or(SIN_RED)?;
    Ok(codigo.trim().to_string())
}

#[tauri::command(async)]
pub fn telefonos(st: State<'_, Estado>) -> Result<Option<Vec<Telefono>>, String> {
    Ok(pedir(&st, "telefonos")?.map(|t| t.lines().filter_map(leer).collect()))
}

#[tauri::command(async)]
pub fn desvincular_telefono(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    pedir(&st, &format!("desvincular-telefono {id}"))?.ok_or(SIN_RED)?;
    Ok(())
}

/// Un renglón de `motor telefonos`: número, nombre y fechas, separados por tabulador.
fn leer(renglon: &str) -> Option<Telefono> {
    let mut partes = renglon.split('\t');
    Some(Telefono {
        id: partes.next()?.parse().ok()?,
        nombre: partes.next()?.to_string(),
        detalle: partes.collect::<Vec<_>>().join(" · "),
    })
}

#[cfg(test)]
mod pruebas {
    use super::leer;

    #[test]
    fn lee_los_renglones_del_motor() {
        let t = leer("2\tAndroid\tvinculado el 3 ene\tentró el 4 ene").unwrap();
        assert_eq!((t.id, t.nombre.as_str()), (2, "Android"));
        assert_eq!(t.detalle, "vinculado el 3 ene · entró el 4 ene");
        assert!(leer("otra cosa").is_none());
    }
}
