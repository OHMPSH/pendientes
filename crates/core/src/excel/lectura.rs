//! Lectura de la hoja Datos con calamine (entiende celdas inline y compartidas).

use std::path::Path;

use calamine::{Data, Reader, Xlsx, open_workbook};

use super::xml::letra_columna;
use crate::error::{Error, Resultado};
use crate::modelo::FilaDatos;
use crate::texto::normalizar;

/// Contenido de la hoja Datos y la letra de las columnas que el motor modifica.
#[derive(Debug, Clone)]
pub struct HojaDatos {
    pub filas: Vec<FilaDatos>,
    pub col_activa: String,
    pub col_estado: String,
    pub col_notas: String,
}

/// Lee la hoja `nombre`. Las columnas se ubican por su encabezado (fila 1),
/// así que no importa si el usuario las reordena.
pub fn leer_hoja(ruta: &Path, nombre: &str) -> Resultado<HojaDatos> {
    let mut libro: Xlsx<_> = open_workbook(ruta)?;
    let rango = libro.worksheet_range(nombre)?;
    let (fila0, col0) = rango
        .start()
        .ok_or_else(|| Error::Excel(format!("la hoja «{nombre}» está vacía")))?;

    let mut filas_iter = rango.rows();
    let encabezado: Vec<String> = filas_iter
        .next()
        .map(|f| f.iter().map(|c| normalizar(&c.to_string())).collect())
        .unwrap_or_default();
    let indice = |nombre_col: &str| {
        encabezado
            .iter()
            .position(|h| h == nombre_col)
            .ok_or_else(|| {
                Error::Excel(format!("no encontré la columna «{nombre_col}» en la hoja"))
            })
    };
    let (i_act, i_pue, i_emp, i_pla, i_est, i_not) = (
        indice("sigue activa")?,
        indice("puesto")?,
        indice("empresa")?,
        indice("plataforma")?,
        indice("estado")?,
        indice("notas")?,
    );

    // Es opcional: el motor funciona aunque el usuario quite la columna.
    let i_sue = encabezado.iter().position(|h| h == "sueldo mensual");

    let texto = |fila: &[Data], i: usize| {
        fila.get(i)
            .map(|c| c.to_string().trim().to_string())
            .unwrap_or_default()
    };
    let filas = filas_iter
        .enumerate()
        .filter_map(|(n, fila)| {
            let puesto = texto(fila, i_pue);
            (!puesto.is_empty()).then(|| FilaDatos {
                // +2: la fila 0 del iterador es la segunda del rango (la primera es el encabezado).
                fila: fila0 + n as u32 + 2,
                activa: normalizar(&texto(fila, i_act)) == "si",
                puesto,
                empresa: texto(fila, i_emp),
                plataforma: texto(fila, i_pla),
                estado: texto(fila, i_est),
                notas: texto(fila, i_not),
                sueldo: i_sue.map(|i| texto(fila, i)).unwrap_or_default(),
            })
        })
        .collect();

    let letra = |i: usize| letra_columna(col0 + i as u32 + 1);
    Ok(HojaDatos {
        filas,
        col_activa: letra(i_act),
        col_estado: letra(i_est),
        col_notas: letra(i_not),
    })
}
