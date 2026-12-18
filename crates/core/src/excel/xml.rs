//! Manipulación mínima del XML de SpreadsheetML, por texto, sin reescribir lo demás.

use crate::error::{Error, Resultado};

/// Valor de un atributo dentro de una etiqueta de apertura, p. ej. `r="A5"`.
pub fn atributo<'a>(etiqueta: &'a str, nombre: &str) -> Option<&'a str> {
    let patron = format!(" {nombre}=\"");
    let ini = etiqueta.find(&patron)? + patron.len();
    let fin = etiqueta[ini..].find('"')? + ini;
    Some(&etiqueta[ini..fin])
}

/// Escapa texto para meterlo dentro de un elemento XML.
pub fn escapar(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Deshace las entidades XML (nombradas y numéricas).
pub fn desescapar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find('&') {
        salida.push_str(&resto[..i]);
        let tras = &resto[i..];
        let Some(fin) = tras.find(';') else {
            salida.push_str(tras);
            return salida;
        };
        let entidad = &tras[1..fin];
        let c = match entidad {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if entidad.starts_with("#x") => u32::from_str_radix(&entidad[2..], 16)
                .ok()
                .and_then(char::from_u32),
            _ if entidad.starts_with('#') => entidad[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match c {
            Some(c) => salida.push(c),
            None => salida.push_str(&tras[..=fin]),
        }
        resto = &tras[fin + 1..];
    }
    salida.push_str(resto);
    salida
}

/// Separa "J12" en ("J", 12).
pub fn separar_referencia(celda: &str) -> Resultado<(String, u32)> {
    let corte = celda
        .find(|c: char| c.is_ascii_digit())
        .unwrap_or(celda.len());
    let (col, fila) = celda.split_at(corte);
    match (col.is_empty(), fila.parse::<u32>()) {
        (false, Ok(f)) if col.chars().all(|c| c.is_ascii_uppercase()) => Ok((col.into(), f)),
        _ => Err(Error::Excel(format!(
            "referencia de celda inválida «{celda}»"
        ))),
    }
}

/// "A" → 1, "Z" → 26, "AA" → 27.
pub fn numero_columna(col: &str) -> u32 {
    col.bytes().fold(0, |n, b| n * 26 + u32::from(b - b'A' + 1))
}

/// 1 → "A", 27 → "AA".
pub fn letra_columna(mut n: u32) -> String {
    let mut s = Vec::new();
    while n > 0 {
        let r = (n - 1) % 26;
        s.push(b'A' + r as u8);
        n = (n - 1) / 26;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// Ruta dentro del ZIP de la hoja llamada `nombre`, usando workbook.xml y sus relaciones.
pub fn ruta_hoja(workbook: &str, relaciones: &str, nombre: &str) -> Option<String> {
    let rid = etiquetas(workbook, "sheet")
        .find(|e| atributo(e, "name").map(desescapar).as_deref() == Some(nombre))
        .and_then(|e| atributo(e, "r:id"))?;
    let destino = etiquetas(relaciones, "Relationship").find(|e| atributo(e, "Id") == Some(rid))?;
    let destino = atributo(destino, "Target")?;
    Some(match destino.strip_prefix('/') {
        Some(absoluta) => absoluta.to_string(),
        None => format!("xl/{destino}"),
    })
}

/// Etiquetas de apertura `<nombre ...>` (sin el contenido).
fn etiquetas<'a>(xml: &'a str, nombre: &str) -> impl Iterator<Item = &'a str> {
    let patron = format!("<{nombre} ");
    xml.match_indices(patron.as_str())
        .filter_map(|(i, _)| {
            let fin = xml[i..].find('>')? + i;
            Some(&xml[i..=fin])
        })
        .collect::<Vec<_>>()
        .into_iter()
}

/// Pone `fullCalcOnLoad="1"` para que Excel recalcule las fórmulas al abrir.
pub fn forzar_recalculo(workbook: &str) -> String {
    if workbook.contains("fullCalcOnLoad=\"1\"") {
        return workbook.to_string();
    }
    if let Some(i) = workbook.find("<calcPr") {
        let tras = i + "<calcPr".len();
        let mut s = workbook.to_string();
        s.insert_str(tras, " fullCalcOnLoad=\"1\"");
        return s.replacen("fullCalcOnLoad=\"0\"", "", 1);
    }
    workbook.replacen(
        "</workbook>",
        "<calcPr fullCalcOnLoad=\"1\"/></workbook>",
        1,
    )
}

/// Cambia (o crea) una celda de texto en el XML de una hoja, conservando su estilo.
pub fn fijar_celda(hoja: &str, celda: &str, valor: &str) -> Resultado<String> {
    let (col, fila) = separar_referencia(celda)?;
    let num_col = numero_columna(&col);
    let no_existe = || Error::Excel(format!("la fila {fila} no existe en la hoja"));

    // Localizar la fila.
    let patron = format!("<row r=\"{fila}\"");
    let ini_fila = hoja
        .match_indices(&patron)
        .map(|(i, _)| i)
        .find(|&i| {
            matches!(
                hoja.as_bytes().get(i + patron.len()),
                Some(b' ' | b'>' | b'/')
            )
        })
        .ok_or_else(no_existe)?;
    let fin_apertura = hoja[ini_fila..].find('>').ok_or_else(no_existe)? + ini_fila;

    // Fila vacía `<row r="5"/>`: se abre para poder meter la celda.
    if hoja.as_bytes()[fin_apertura - 1] == b'/' {
        let apertura = &hoja[ini_fila..fin_apertura - 1];
        return Ok(format!(
            "{}{}>{}</row>{}",
            &hoja[..ini_fila],
            apertura.trim_end(),
            nueva_celda(celda, None, valor),
            &hoja[fin_apertura + 1..]
        ));
    }
    let fin_fila = hoja[fin_apertura..].find("</row>").ok_or_else(no_existe)? + fin_apertura;

    // Recorrer las celdas de la fila en orden.
    let mut pos = fin_apertura + 1;
    while let Some(rel) = hoja[pos..fin_fila].find("<c ") {
        let ini_c = pos + rel;
        let fin_etq = hoja[ini_c..].find('>').ok_or_else(no_existe)? + ini_c;
        let etiqueta = &hoja[ini_c..=fin_etq];
        let fin_c = if etiqueta.ends_with("/>") {
            fin_etq + 1
        } else {
            hoja[fin_etq..].find("</c>").ok_or_else(no_existe)? + fin_etq + 4
        };
        let col_c = atributo(etiqueta, "r")
            .and_then(|r| separar_referencia(r).ok())
            .map(|(c, _)| numero_columna(&c))
            .unwrap_or(0);
        if col_c == num_col {
            let nueva = nueva_celda(celda, atributo(etiqueta, "s"), valor);
            return Ok(format!("{}{nueva}{}", &hoja[..ini_c], &hoja[fin_c..]));
        }
        if col_c > num_col {
            return Ok(format!(
                "{}{}{}",
                &hoja[..ini_c],
                nueva_celda(celda, None, valor),
                &hoja[ini_c..]
            ));
        }
        pos = fin_c;
    }
    // Va al final de la fila.
    Ok(format!(
        "{}{}{}",
        &hoja[..fin_fila],
        nueva_celda(celda, None, valor),
        &hoja[fin_fila..]
    ))
}

fn nueva_celda(celda: &str, estilo: Option<&str>, valor: &str) -> String {
    let s = estilo.map(|s| format!(" s=\"{s}\"")).unwrap_or_default();
    let espacio = if valor.starts_with(char::is_whitespace) || valor.ends_with(char::is_whitespace)
    {
        " xml:space=\"preserve\""
    } else {
        ""
    };
    format!(
        "<c r=\"{celda}\"{s} t=\"inlineStr\"><is><t{espacio}>{}</t></is></c>",
        escapar(valor)
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn columnas() {
        assert_eq!(numero_columna("A"), 1);
        assert_eq!(numero_columna("AA"), 27);
        assert_eq!(letra_columna(27), "AA");
        assert_eq!(letra_columna(10), "J");
    }

    #[test]
    fn entidades() {
        assert_eq!(desescapar("S&#237; &amp; &#xF1;o &lt;"), "Sí & ño <");
    }

    #[test]
    fn fila_vacia_se_abre() {
        let x = fijar_celda(r#"<sheetData><row r="5"/></sheetData>"#, "A5", "No").unwrap();
        assert_eq!(
            x,
            r#"<sheetData><row r="5"><c r="A5" t="inlineStr"><is><t>No</t></is></c></row></sheetData>"#
        );
    }

    #[test]
    fn no_confunde_fila_5_con_50() {
        let x = fijar_celda(
            r#"<row r="50"><c r="A50"/></row><row r="5"><c r="A5"/></row>"#,
            "A5",
            "x",
        )
        .unwrap();
        assert!(x.starts_with(r#"<row r="50"><c r="A50"/></row>"#));
        assert!(x.contains(r#"<c r="A5" t="inlineStr"><is><t>x</t></is></c>"#));
    }
}
