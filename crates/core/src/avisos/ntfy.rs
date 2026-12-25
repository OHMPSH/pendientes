//! Avisos al celular con ntfy (https://ntfy.sh): un POST JSON al servidor.
//! Solo transporta el aviso: título (asunto) y detalle de la vacante, nunca el cuerpo del correo.

use serde_json::{Value, json};

use crate::correo::http::agente;
use crate::error::{Error, Resultado};

/// Mensaje en el formato JSON de publicación de ntfy.
pub fn mensaje(tema: &str, titulo: &str, cuerpo: &str) -> Value {
    json!({
        "topic": tema,
        "title": titulo,
        "message": cuerpo,
        "priority": 4,
        "tags": ["briefcase"],
    })
}

/// El resumen del día: prioridad normal, para que no suene como algo urgente.
pub fn mensaje_resumen(tema: &str, cuerpo: &str) -> Value {
    json!({
        "topic": tema,
        "title": "Tu día",
        "message": cuerpo,
        "priority": 3,
        "tags": ["sunny"],
    })
}

/// Publica un aviso urgente. `servidor` es la raíz, p. ej. "https://ntfy.sh".
pub fn enviar(servidor: &str, tema: &str, titulo: &str, cuerpo: &str) -> Resultado<()> {
    publicar(servidor, &mensaje(tema, titulo, cuerpo))
}

pub fn publicar(servidor: &str, mensaje: &Value) -> Resultado<()> {
    let r = agente()
        .post(servidor.trim_end_matches('/'))
        .send_json(mensaje)
        .map_err(|e| Error::Aviso(format!("sin conexión con ntfy: {e}")))?;
    let estado = r.status().as_u16();
    if (200..300).contains(&estado) {
        Ok(())
    } else {
        Err(Error::Aviso(format!("ntfy respondió HTTP {estado}")))
    }
}

/// Título y texto de lo que salió en el canal en las últimas 12 horas (lo que ntfy conserva).
/// Sirve para no repetir lo que ya mandó la otra computadora.
pub fn recientes(servidor: &str, tema: &str) -> Resultado<Vec<(String, String)>> {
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
fn leer_recientes(texto: &str) -> Vec<(String, String)> {
    texto
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|m| m["event"] == "message")
        .map(|m| {
            let campo = |c: &str| m[c].as_str().unwrap_or_default().to_string();
            (campo("title"), campo("message"))
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_lo_que_ya_salio() {
        let t = "{\"event\":\"open\"}\n{\"event\":\"message\",\"title\":\"Entrevista\",\"message\":\"NEXO\"}\n";
        assert_eq!(leer_recientes(t), [("Entrevista".into(), "NEXO".into())]);
    }

    #[test]
    fn mensaje_ntfy_tiene_tema_titulo_y_prioridad() {
        let m = mensaje(
            "pendientes-abc",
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
