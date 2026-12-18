//! Escritura quirúrgica: reescribe solo el XML de una hoja (y la bandera de recálculo)
//! y copia en crudo todas las demás partes del archivo.

use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::xml::{fijar_celda, forzar_recalculo, ruta_hoja};
use crate::error::{Error, Resultado};

/// Un valor de texto para una celda, p. ej. A5 = "No".
#[derive(Debug, Clone)]
pub struct CambioCelda {
    pub celda: String,
    pub valor: String,
}

/// Escribe los cambios en la hoja `hoja`. Antes guarda un respaldo en `dir_respaldos`
/// y conserva solo los últimos `respaldos`. Si el archivo está abierto en Excel
/// devuelve `Error::ExcelBloqueado` sin modificar nada.
pub fn escribir_celdas(
    ruta: &Path,
    hoja: &str,
    cambios: &[CambioCelda],
    dir_respaldos: &Path,
    respaldos: usize,
) -> Resultado<()> {
    if cambios.is_empty() {
        return Ok(());
    }
    verificar_libre(ruta)?;

    let mut zin = ZipArchive::new(BufReader::new(
        File::open(ruta).map_err(|e| traducir(ruta, e))?,
    ))?;
    let workbook = leer_texto(&mut zin, "xl/workbook.xml")?;
    let relaciones = leer_texto(&mut zin, "xl/_rels/workbook.xml.rels")?;
    let nombre_hoja = ruta_hoja(&workbook, &relaciones, hoja)
        .ok_or_else(|| Error::Excel(format!("no existe la hoja «{hoja}»")))?;

    // Aplicar todos los cambios en memoria antes de tocar el disco.
    let mut xml = leer_texto(&mut zin, &nombre_hoja)?;
    for c in cambios {
        xml = fijar_celda(&xml, &c.celda, &c.valor)?;
    }
    let workbook_nuevo = forzar_recalculo(&workbook);

    let temporal = ruta_temporal(ruta);
    let resultado = (|| -> Resultado<()> {
        let mut zout = ZipWriter::new(BufWriter::new(File::create(&temporal)?));
        let opciones = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for i in 0..zin.len() {
            let entrada = zin.by_index_raw(i)?;
            let nombre = entrada.name()?.to_string();
            if nombre == nombre_hoja {
                drop(entrada);
                zout.start_file(nombre, opciones)?;
                zout.write_all(xml.as_bytes())?;
            } else if nombre == "xl/workbook.xml" && workbook_nuevo != workbook {
                drop(entrada);
                zout.start_file(nombre, opciones)?;
                zout.write_all(workbook_nuevo.as_bytes())?;
            } else {
                zout.raw_copy_file(entrada)?;
            }
        }
        zout.finish()?.flush()?;
        Ok(())
    })();
    drop(zin);
    if let Err(e) = resultado {
        let _ = fs::remove_file(&temporal);
        return Err(e);
    }

    respaldar(ruta, dir_respaldos, respaldos)?;
    fs::rename(&temporal, ruta).map_err(|e| {
        let _ = fs::remove_file(&temporal);
        traducir(ruta, e)
    })
}

/// Falla con `ExcelBloqueado` si otro programa tiene el archivo abierto sin compartir.
fn verificar_libre(ruta: &Path) -> Resultado<()> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .open(ruta)
        .map(drop)
        .map_err(|e| traducir(ruta, e))
}

/// Errores de "archivo en uso" de Windows (32 compartido, 33 bloqueado, 5 acceso) → ExcelBloqueado.
fn traducir(ruta: &Path, e: std::io::Error) -> Error {
    match e.raw_os_error() {
        Some(5 | 32 | 33) => Error::ExcelBloqueado,
        _ => Error::archivo(ruta, e),
    }
}

fn leer_texto<R: Read + std::io::Seek>(zip: &mut ZipArchive<R>, nombre: &str) -> Resultado<String> {
    let mut s = String::new();
    zip.by_name(nombre)?.read_to_string(&mut s)?;
    Ok(s)
}

fn ruta_temporal(ruta: &Path) -> PathBuf {
    let nombre = ruta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    ruta.with_file_name(format!(".~pendientes-{nombre}.tmp"))
}

/// Copia el archivo actual a la carpeta de respaldos y borra los más viejos.
fn respaldar(ruta: &Path, carpeta: &Path, conservar: usize) -> Resultado<()> {
    fs::create_dir_all(carpeta).map_err(|e| Error::archivo(carpeta, e))?;
    let base = ruta
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let marca = chrono::Local::now().format("%Y%m%d-%H%M%S%3f");
    let destino = carpeta.join(format!("{base}-{marca}.xlsx"));
    fs::copy(ruta, &destino).map_err(|e| traducir(ruta, e))?;

    let prefijo = format!("{base}-");
    let mut existentes: Vec<PathBuf> = fs::read_dir(carpeta)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .map(|n| n.to_string_lossy())
                .is_some_and(|n| n.starts_with(&prefijo) && n.ends_with(".xlsx"))
        })
        .collect();
    existentes.sort();
    let sobran = existentes.len().saturating_sub(conservar.max(1));
    for viejo in &existentes[..sobran] {
        let _ = fs::remove_file(viejo);
    }
    Ok(())
}
