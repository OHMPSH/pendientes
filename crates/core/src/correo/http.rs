//! Utilidades HTTP compartidas por OAuth y Gmail (ureq síncrono, sin tokio).

use std::time::Duration;

use serde_json::Value;

use crate::error::{Error, Resultado};

/// Cliente con tiempo límite; los códigos 4xx/5xx se tratan aquí para leer el mensaje.
pub fn agente() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .http_status_as_error(false)
        .build()
        .into()
}

/// Convierte una respuesta en JSON o en un error legible con el mensaje de Google.
pub fn json(
    respuesta: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Resultado<(u16, Value)> {
    let mut r = respuesta.map_err(|e| Error::Google(format!("sin conexión con Google: {e}")))?;
    let estado = r.status().as_u16();
    let cuerpo: Value = r
        .body_mut()
        .read_json()
        .map_err(|e| Error::Google(format!("respuesta inesperada (HTTP {estado}): {e}")))?;
    Ok((estado, cuerpo))
}

/// Mensaje de error de una respuesta de Google.
pub fn mensaje_error(cuerpo: &Value) -> String {
    cuerpo["error_description"]
        .as_str()
        .or_else(|| cuerpo["error"]["message"].as_str())
        .or_else(|| cuerpo["error"].as_str())
        .unwrap_or("error desconocido")
        .to_string()
}

/// Codifica para URL (RFC 3986: deja solo letras, dígitos y -._~).
pub fn codificar(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len() * 3);
    for b in texto.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                s.push(b as char)
            }
            _ => s.push_str(&format!("%{b:02X}")),
        }
    }
    s
}

/// Decodifica `%XX` y `+` de una cadena de consulta.
pub fn decodificar(texto: &str) -> String {
    let b = texto.as_bytes();
    let mut salida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => salida.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        salida.push(v);
                        i += 2;
                    }
                    Err(_) => salida.push(b'%'),
                }
            }
            otro => salida.push(otro),
        }
        i += 1;
    }
    String::from_utf8_lossy(&salida).into_owned()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let t = "after:123 a/b?c=d&é";
        assert_eq!(decodificar(&codificar(t)), t);
        assert_eq!(codificar("a b"), "a%20b");
        assert_eq!(decodificar("4%2F0Ab+x"), "4/0Ab x");
        assert_eq!(decodificar("100%"), "100%");
    }
}
