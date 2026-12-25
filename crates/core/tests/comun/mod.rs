//! Utilidades de prueba: genera un .xlsx mínimo con la misma estructura que el
//! Excel del usuario (hoja Datos con celdas inlineStr y estilos, hoja Vacantes con fórmulas).

#![allow(dead_code)]

use std::io::Write;
use std::path::Path;

use zip::write::SimpleFileOptions;

const TIPOS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#;

const RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

pub const WORKBOOK: &str = r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Vacantes" sheetId="1" r:id="rId1"/><sheet name="Datos" sheetId="2" r:id="rId2"/></sheets><calcPr calcId="124519"/></workbook>"#;

// Una relación con ruta relativa y otra absoluta, como hace openpyxl.
const WORKBOOK_RELS: &str = r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml" Id="rId1"/><Relationship Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="/xl/worksheets/sheet2.xml" Id="rId2"/><Relationship Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml" Id="rId3"/><Relationship Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml" Id="rId4"/></Relationships>"#;

const ESTILOS: &str = r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="7"><xf/><xf/><xf/><xf/><xf/><xf/><xf/></cellXfs></styleSheet>"#;

// Cadena compartida 0 = "OCC", 1 = "Postulado" (Excel las usa al guardar).
const COMPARTIDAS: &str = r#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="2" uniqueCount="2"><si><t>OCC</t></si><si><t>Postulado</t></si></sst>"#;

pub const VACANTES: &str = r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>#</t></is></c></row><row r="2"><c r="A2"><f>COUNTIF(Datos!A2:A10,"S&#237;")</f><v>2</v></c></row></sheetData></worksheet>"#;

fn celda(r: &str, texto: &str) -> String {
    format!(r#"<c r="{r}" s="6" t="inlineStr"><is><t>{texto}</t></is></c>"#)
}

/// Hoja Datos: fila 2 completa, fila 3 sin celda J, fila 4 con cadenas compartidas.
pub fn hoja_datos() -> String {
    let encabezado = [
        "&#191;Sigue activa?",
        "Puesto",
        "Empresa",
        "Plataforma",
        "Lugar",
        "Sueldo mensual",
        "Horario / modalidad",
        "Lo que piden",
        "Estado",
        "Notas",
        "clave",
    ];
    let mut fila1 = String::from(r#"<row r="1">"#);
    for (i, t) in encabezado.iter().enumerate() {
        let col = (b'A' + i as u8) as char;
        fila1.push_str(&format!(
            r#"<c r="{col}1" s="1" t="inlineStr"><is><t>{t}</t></is></c>"#
        ));
    }
    fila1.push_str("</row>");

    let fila2 = format!(
        r#"<row r="2"><c r="A2" s="5" t="inlineStr"><is><t>S&#237;</t></is></c>{}{}{}{}{}{}{}{}{}<c r="K2"><f>IF(B2="","",ROW())</f><v>2</v></c></row>"#,
        celda("B2", "Ingeniero de Soporte N1"),
        celda("C2", "Nodo Claro"),
        celda("D2", "Computrabajo"),
        celda("E2", "Benito Ju&#225;rez"),
        celda("F2", "A convenir"),
        celda("G2", "Tiempo completo"),
        celda("H2", "Licenciatura"),
        celda("I2", "Postulado"),
        celda("J2", "Nota previa"),
    );
    let fila3 = format!(
        r#"<row r="3"><c r="A3" s="5" t="inlineStr"><is><t>S&#237;</t></is></c>{}{}{}{}{}<c r="K3"><f>IF(B3="","",ROW())</f><v>3</v></c></row>"#,
        celda("B3", "Operador de monitoreo"),
        celda("C3", "PRISMA"),
        celda("D3", "Computrabajo"),
        celda("F3", "$28,000 a $30,000"),
        celda("I3", "CV Visto"),
    );
    let fila4 = format!(
        r#"<row r="4"><c r="A4" s="5" t="inlineStr"><is><t>No</t></is></c>{}{}<c r="D4" s="6" t="s"><v>0</v></c><c r="I4" s="6" t="s"><v>1</v></c></row>"#,
        celda("B4", "Analista NOC"),
        celda("C4", "Acme Data"),
    );
    format!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><dimension ref="A1:K4"/><sheetData>{fila1}{fila2}{fila3}{fila4}<row r="5"><c r="K5" t="str"><f>IF(B5="","",ROW())</f><v></v></c></row></sheetData><autoFilter ref="A1:J4"/></worksheet>"#
    )
}

/// Escribe el .xlsx de prueba en `ruta`.
pub fn crear_excel(ruta: &Path) {
    crear_excel_con(ruta, &hoja_datos());
}

/// Como `crear_excel`, con otra hoja Datos.
pub fn crear_excel_con(ruta: &Path, datos: &str) {
    let archivo = std::fs::File::create(ruta).unwrap();
    let mut zip = zip::ZipWriter::new(archivo);
    let opciones = SimpleFileOptions::default();
    let partes: [(&str, String); 8] = [
        ("[Content_Types].xml", TIPOS.into()),
        ("_rels/.rels", RELS.into()),
        ("xl/workbook.xml", WORKBOOK.into()),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS.into()),
        ("xl/styles.xml", ESTILOS.into()),
        ("xl/sharedStrings.xml", COMPARTIDAS.into()),
        ("xl/worksheets/sheet1.xml", VACANTES.into()),
        ("xl/worksheets/sheet2.xml", datos.into()),
    ];
    for (nombre, contenido) in partes {
        zip.start_file(nombre, opciones).unwrap();
        zip.write_all(contenido.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

/// Contenido de una entrada del .xlsx como texto.
pub fn leer_entrada(ruta: &Path, nombre: &str) -> String {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(std::fs::File::open(ruta).unwrap()).unwrap();
    let mut s = String::new();
    zip.by_name(nombre).unwrap().read_to_string(&mut s).unwrap();
    s
}
