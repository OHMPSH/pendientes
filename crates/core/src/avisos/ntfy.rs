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

#[cfg(test)]
mod pruebas {
    use super::*;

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
