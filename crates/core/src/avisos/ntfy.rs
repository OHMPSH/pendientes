//! Avisos al celular con ntfy (https://ntfy.sh): un POST JSON al servidor.
//! Solo transporta el aviso: título (asunto) y detalle de la vacante, nunca el cuerpo del correo.

use std::time::Duration;

use serde_json::{Value, json};

use crate::correo::http::agente;
use crate::error::{Error, Resultado};

/// Mensaje en el formato JSON de publicación de ntfy. `id` es el mismo en la laptop y en la
/// Raspberry: si las dos lo mandan, el teléfono cambia uno por otro en vez de sumar dos.
pub fn mensaje(tema: &str, id: &str, titulo: &str, cuerpo: &str) -> Value {
    json!({
        "topic": tema,
        "sequence_id": id,
        "title": titulo,
        "message": cuerpo,
        "priority": 4,
        "tags": ["briefcase"],
    })
}

/// El resumen del día: prioridad normal, para que no suene como algo urgente.
pub fn mensaje_resumen(tema: &str, id: &str, titulo: &str, cuerpo: &str) -> Value {
    json!({
        "topic": tema,
        "sequence_id": id,
        "title": titulo,
        "message": cuerpo,
        "priority": 3,
        "tags": ["spiral_notepad"],
    })
}

/// Una falla de la Raspberry.
pub fn mensaje_falla(tema: &str, id: &str, titulo: &str, cuerpo: &str) -> Value {
    let mut m = mensaje(tema, id, titulo, cuerpo);
    m["tags"] = json!(["warning"]);
    m
}

/// Publica un aviso urgente. `servidor` es la raíz, p. ej. "https://ntfy.sh".
pub fn enviar(servidor: &str, tema: &str, id: &str, titulo: &str, cuerpo: &str) -> Resultado<()> {
    publicar(servidor, &mensaje(tema, id, titulo, cuerpo))
}

pub fn publicar(servidor: &str, mensaje: &Value) -> Resultado<()> {
    publicar_en(servidor, mensaje, Duration::from_secs(30))
}

/// Como `publicar`, sin esperar más de `limite`.
pub fn publicar_en(servidor: &str, mensaje: &Value, limite: Duration) -> Resultado<()> {
    let r = agente()
        .post(servidor.trim_end_matches('/'))
        .config()
        .timeout_global(Some(limite))
        .build()
        .send_json(mensaje)
        .map_err(|e| Error::Aviso(format!("sin conexión con ntfy: {e}")))?;
    let estado = r.status().as_u16();
    if (200..300).contains(&estado) {
        Ok(())
    } else {
        Err(Error::Aviso(format!("ntfy respondió HTTP {estado}")))
    }
}

/// Identificador de un aviso a partir de lo que lo distingue (FNV-1a, igual en todos lados).
/// No deja ver el contenido.
pub fn id_de(partes: &[&str]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in partes.join("\u{1f}").bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("pendientes-{h:016x}")
}

/// Identificadores de lo que salió en el canal en las últimas 12 horas (lo que ntfy conserva).
/// Sirve para no repetir lo que ya mandó la otra computadora.
pub fn recientes(servidor: &str, tema: &str) -> Resultado<Vec<String>> {
    let url = format!(
        "{}/{}/json?poll=1&since=12h",
        servidor.trim_end_matches('/'),
        crate::correo::http::codificar(tema)
    );
    let mut r = agente()
        .get(url)
        .call()
        .map_err(|e| Error::Aviso(format!("sin conexión con ntfy: {e}")))?;
    if r.status().as_u16() != 200 {
        return Err(Error::Aviso(format!("ntfy respondió HTTP {}", r.status())));
    }
    let texto = r
        .body_mut()
        .read_to_string()
        .map_err(|e| Error::Aviso(e.to_string()))?;
    Ok(leer_recientes(&texto))
}

/// Un mensaje JSON por línea.
fn leer_recientes(texto: &str) -> Vec<String> {
    texto
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|m| m["event"] == "message")
        .filter_map(|m| m["sequence_id"].as_str().map(str::to_string))
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_lo_que_ya_salio() {
        let t = "{\"event\":\"open\"}\n{\"event\":\"message\",\"sequence_id\":\"pendientes-1\"}\n{\"event\":\"message\",\"id\":\"sin\"}\n";
        assert_eq!(leer_recientes(t), ["pendientes-1"]);
    }

    #[test]
    fn el_id_distingue_avisos_y_ntfy_lo_acepta() {
        let a = id_de(&["18c", "Entrevista"]);
        assert_eq!(a, id_de(&["18c", "Entrevista"]));
        assert_ne!(a, id_de(&["18cE", "ntrevista"]));
        assert!(a.len() <= 64 && a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    }

    #[test]
    fn mensaje_ntfy_tiene_tema_titulo_y_prioridad() {
        let m = mensaje(
            "pendientes-abc",
            "x1",
            "Entrevista: Técnico RF 📞",
            "Soporte — NEXO",
        );
        assert_eq!(m["topic"], "pendientes-abc");
        assert_eq!(m["title"], "Entrevista: Técnico RF 📞");
        assert_eq!(m["message"], "Soporte — NEXO");
        assert_eq!(m["priority"], 4);
        assert_eq!(m["tags"][0], "briefcase");
    }
}
