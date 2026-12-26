//! Pruebas del Excel: lectura de la hoja Datos y edición sin tocar nada más.

mod comun;

use std::path::PathBuf;

#[cfg(windows)]
use pendientes_core::Error;
use pendientes_core::excel::{CambioCelda, escribir_celdas, leer_hoja};

fn preparar() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("Vacantes.xlsx");
    comun::crear_excel(&ruta);
    (dir, ruta)
}

fn cambio(celda: &str, valor: &str) -> CambioCelda {
    CambioCelda {
        celda: celda.into(),
        valor: valor.into(),
    }
}

#[test]
fn lee_la_hoja_datos_con_inline_y_compartidas() {
    let (_dir, ruta) = preparar();
    let hoja = leer_hoja(&ruta, "Datos").unwrap();
    assert_eq!(hoja.filas.len(), 3);
    let f = &hoja.filas[0];
    assert_eq!(f.fila, 2);
    assert!(f.activa);
    assert_eq!(f.puesto, "Ingeniero de Soporte N1");
    assert_eq!(f.empresa, "Nodo Claro");
    assert_eq!(f.estado, "Postulado");
    assert_eq!(f.notas, "Nota previa");
    assert_eq!(hoja.filas[1].notas, "");
    let f4 = &hoja.filas[2];
    assert!(!f4.activa);
    assert_eq!(f4.plataforma, "OCC");
    assert_eq!(f4.estado, "Postulado");
    assert_eq!(
        (
            hoja.col_activa.as_str(),
            hoja.col_estado.as_str(),
            hoja.col_notas.as_str()
        ),
        ("A", "I", "J")
    );
}

#[test]
fn hoja_inexistente_da_error() {
    let (_dir, ruta) = preparar();
    assert!(leer_hoja(&ruta, "NoExiste").is_err());
}

#[test]
fn escribe_solo_las_celdas_indicadas_y_conserva_estilos() {
    let (dir, ruta) = preparar();
    let respaldos = dir.path().join("respaldos");
    let antes_vacantes = comun::leer_entrada(&ruta, "xl/worksheets/sheet1.xml");
    let antes_estilos = comun::leer_entrada(&ruta, "xl/styles.xml");

    escribir_celdas(
        &ruta,
        "Datos",
        &[
            cambio("A2", "No"),
            cambio("I2", "Finalizado"),
            cambio(
                "J2",
                "Nota previa\n[18 dic] Computrabajo: Proceso finalizado",
            ),
        ],
        &respaldos,
        5,
    )
    .unwrap();

    let datos = comun::leer_entrada(&ruta, "xl/worksheets/sheet2.xml");
    assert!(
        datos.contains(r#"<c r="A2" s="5" t="inlineStr"><is><t>No</t></is></c>"#),
        "{datos}"
    );
    assert!(datos.contains(r#"<c r="I2" s="6" t="inlineStr"><is><t>Finalizado</t></is></c>"#));
    assert!(datos.contains("[18 dic] Computrabajo: Proceso finalizado"));
    // Lo demás de la hoja sigue igual.
    assert!(datos.contains(r#"<c r="K2"><f>IF(B2="","",ROW())</f><v>2</v></c>"#));
    assert!(datos.contains(r#"<autoFilter ref="A1:J4"/>"#));
    // Las otras partes quedan idénticas byte por byte.
    assert_eq!(
        comun::leer_entrada(&ruta, "xl/worksheets/sheet1.xml"),
        antes_vacantes
    );
    assert_eq!(comun::leer_entrada(&ruta, "xl/styles.xml"), antes_estilos);
    // Excel recalcula las fórmulas al abrir.
    assert!(comun::leer_entrada(&ruta, "xl/workbook.xml").contains(r#"fullCalcOnLoad="1""#));

    // Y se vuelve a leer bien.
    let hoja = leer_hoja(&ruta, "Datos").unwrap();
    assert!(!hoja.filas[0].activa);
    assert_eq!(hoja.filas[0].estado, "Finalizado");
}

#[test]
fn inserta_celda_inexistente_en_orden() {
    let (dir, ruta) = preparar();
    escribir_celdas(
        &ruta,
        "Datos",
        &[cambio("J3", "nueva nota")],
        &dir.path().join("r"),
        5,
    )
    .unwrap();
    let datos = comun::leer_entrada(&ruta, "xl/worksheets/sheet2.xml");
    let i = datos.find(r#"<c r="I3""#).unwrap();
    let j = datos.find(r#"<c r="J3""#).unwrap();
    let k = datos.find(r#"<c r="K3""#).unwrap();
    assert!(i < j && j < k, "J3 debe quedar entre I3 y K3");
    assert_eq!(
        leer_hoja(&ruta, "Datos").unwrap().filas[1].notas,
        "nueva nota"
    );
}

#[test]
fn reemplaza_celdas_de_cadena_compartida() {
    let (dir, ruta) = preparar();
    escribir_celdas(
        &ruta,
        "Datos",
        &[cambio("I4", "Rechazado")],
        &dir.path().join("r"),
        5,
    )
    .unwrap();
    let datos = comun::leer_entrada(&ruta, "xl/worksheets/sheet2.xml");
    assert!(datos.contains(r#"<c r="I4" s="6" t="inlineStr"><is><t>Rechazado</t></is></c>"#));
    assert_eq!(
        leer_hoja(&ruta, "Datos").unwrap().filas[2].estado,
        "Rechazado"
    );
}

#[test]
fn escapa_caracteres_especiales() {
    let (dir, ruta) = preparar();
    escribir_celdas(
        &ruta,
        "Datos",
        &[cambio("J2", "A & B <ok>")],
        &dir.path().join("r"),
        5,
    )
    .unwrap();
    assert_eq!(
        leer_hoja(&ruta, "Datos").unwrap().filas[0].notas,
        "A & B <ok>"
    );
}

#[test]
fn fila_inexistente_da_error_y_no_toca_el_archivo() {
    let (dir, ruta) = preparar();
    let antes = std::fs::read(&ruta).unwrap();
    assert!(
        escribir_celdas(
            &ruta,
            "Datos",
            &[cambio("A99", "No")],
            &dir.path().join("r"),
            5
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&ruta).unwrap(), antes);
}

#[test]
fn guarda_respaldos_y_conserva_los_ultimos() {
    let (dir, ruta) = preparar();
    let respaldos = dir.path().join("respaldos");
    for i in 0..7 {
        escribir_celdas(
            &ruta,
            "Datos",
            &[cambio("J2", &format!("v{i}"))],
            &respaldos,
            5,
        )
        .unwrap();
    }
    let n = std::fs::read_dir(&respaldos).unwrap().count();
    assert_eq!(n, 5);
}

#[cfg(windows)]
#[test]
fn excel_abierto_da_error_de_bloqueo() {
    use std::os::windows::fs::OpenOptionsExt;
    let (dir, ruta) = preparar();
    // Abrir sin compartir, como hace Excel con el archivo abierto.
    let _bloqueo = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&ruta)
        .unwrap();
    let r = escribir_celdas(
        &ruta,
        "Datos",
        &[cambio("A2", "No")],
        &dir.path().join("r"),
        5,
    );
    assert!(matches!(r, Err(Error::ExcelBloqueado)), "{r:?}");
}
