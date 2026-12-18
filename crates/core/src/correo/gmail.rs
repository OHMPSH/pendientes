//! Cliente mínimo de la API de Gmail (solo lectura) que implementa `FuenteCorreo`.

use base64::Engine;
use base64::alphabet::URL_SAFE;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use serde_json::Value;
use std::time::Duration;

use super::http::{agente, codificar, decodificar, json, mensaje_error};
use super::oauth::token_acceso;
use super::{CorreoEntrante, FuenteCorreo};
use crate::config::ConfigGoogle;
use crate::error::{Error, Resultado};

const API: &str = "https://gmail.googleapis.com/gmail/v1/users/me";

/// Gmail entrega base64url con o sin relleno.
const BASE64_GMAIL: GeneralPurpose = GeneralPurpose::new(
    &URL_SAFE,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

pub struct Gmail {
    google: ConfigGoogle,
    refresh: String,
    acceso: String,
    agente: ureq::Agent,
    /// Cuentas personales: no se leen Promociones, Social ni Foros.
    excluir_categorias: bool,
}

impl Gmail {
    /// Conecta usando el token de actualización guardado.
    pub fn conectar(
        google: &ConfigGoogle,
        refresh: String,
        excluir_categorias: bool,
    ) -> Resultado<Gmail> {
        let acceso = token_acceso(google, &refresh)?;
        Ok(Gmail {
            google: google.clone(),
            refresh,
            acceso,
            agente: agente(),
            excluir_categorias,
        })
    }

    /// Correo de la cuenta con que se inició sesión.
    pub fn perfil(&mut self) -> Resultado<String> {
        let r = self.obtener(&format!("{API}/profile"))?;
        correo_de_perfil(&r)
            .ok_or_else(|| Error::Google("Gmail no dio el correo de la cuenta".into()))
    }

    /// GET con el token. Si caducó (401) se renueva una vez; si Google pide bajar
    /// el ritmo (límite por minuto) o falla de su lado, espera y reintenta.
    fn obtener(&mut self, url: &str) -> Resultado<Value> {
        let mut renovado = false;
        let mut esperas = 0;
        loop {
            let (estado, cuerpo) = json(
                self.agente
                    .get(url)
                    .header("Authorization", &format!("Bearer {}", self.acceso))
                    .call(),
            )?;
            if estado == 200 {
                return Ok(cuerpo);
            }
            if estado == 401 && !renovado {
                renovado = true;
                self.acceso = token_acceso(&self.google, &self.refresh)?;
                continue;
            }
            match espera_tras(estado, &cuerpo, esperas) {
                Some(t) => {
                    std::thread::sleep(t);
                    esperas += 1;
                }
                None => {
                    return Err(Error::Google(format!(
                        "Gmail HTTP {estado}: {}",
                        mensaje_error(&cuerpo)
                    )));
                }
            }
        }
    }
}

/// Máximo de esperas por solicitud (1+2+4+8+16+32 = 63 s en total).
const REINTENTOS: u32 = 6;

/// Cuánto esperar antes de reintentar, o `None` si esperar no sirve.
/// Reintenta ante 429, 403 por límite de ritmo y errores 5xx de Google.
pub fn espera_tras(estado: u16, cuerpo: &Value, intento: u32) -> Option<Duration> {
    let por_limite = || {
        let error = &cuerpo["error"];
        error["status"] == "RESOURCE_EXHAUSTED"
            || error["errors"].as_array().is_some_and(|es| {
                es.iter().any(|e| {
                    matches!(
                        e["reason"].as_str(),
                        Some("rateLimitExceeded" | "userRateLimitExceeded")
                    )
                })
            })
    };
    let reintentable =
        matches!(estado, 429 | 500 | 502 | 503 | 504) || (estado == 403 && por_limite());
    (reintentable && intento < REINTENTOS).then(|| Duration::from_secs(1 << intento))
}

impl FuenteCorreo for Gmail {
    fn listar_desde(&mut self, desde: i64) -> Resultado<Vec<String>> {
        let consulta = codificar(&consulta_lista(desde, self.excluir_categorias));
        let mut ids = Vec::new();
        let mut pagina: Option<String> = None;
        loop {
            let mut url = format!("{API}/messages?maxResults=500&q={consulta}");
            if let Some(p) = &pagina {
                url.push_str(&format!("&pageToken={}", codificar(p)));
            }
            let r = self.obtener(&url)?;
            ids.extend(ids_de_lista(&r));
            match r["nextPageToken"].as_str() {
                Some(p) => pagina = Some(p.to_string()),
                None => break,
            }
        }
        // Gmail lista del más nuevo al más viejo; se procesan en orden cronológico.
        ids.reverse();
        Ok(ids)
    }

    fn encabezados(&mut self, id: &str) -> Resultado<CorreoEntrante> {
        let url = format!(
            "{API}/messages/{}?format=metadata&metadataHeaders=From&metadataHeaders=Subject",
            codificar(id)
        );
        let r = self.obtener(&url)?;
        Ok(correo_de_metadatos(&r))
    }

    fn cuerpo(&mut self, id: &str) -> Resultado<String> {
        let r = self.obtener(&format!("{API}/messages/{}?format=raw", codificar(id)))?;
        let crudo = r["raw"].as_str().unwrap_or("");
        let bytes = BASE64_GMAIL
            .decode(crudo)
            .map_err(|e| Error::Google(format!("mensaje {id} ilegible: {e}")))?;
        Ok(texto_de_mime(&bytes))
    }
}

/// Búsqueda de Gmail para listar desde `desde`.
pub fn consulta_lista(desde: i64, excluir_categorias: bool) -> String {
    if excluir_categorias {
        format!("after:{desde} -category:promotions -category:social -category:forums")
    } else {
        format!("after:{desde}")
    }
}

/// Correo de una respuesta de `users/me/profile`.
pub fn correo_de_perfil(r: &Value) -> Option<String> {
    r["emailAddress"].as_str().map(str::to_string)
}

/// Ids de una respuesta de `messages.list`.
pub fn ids_de_lista(r: &Value) -> Vec<String> {
    r["messages"]
        .as_array()
        .map(|m| {
            m.iter()
                .filter_map(|x| x["id"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Convierte la respuesta `format=metadata` en un correo (sin cuerpo).
pub fn correo_de_metadatos(r: &Value) -> CorreoEntrante {
    let encabezado = |nombre: &str| {
        r["payload"]["headers"]
            .as_array()
            .and_then(|h| {
                h.iter().find(|x| {
                    x["name"]
                        .as_str()
                        .is_some_and(|n| n.eq_ignore_ascii_case(nombre))
                })
            })
            .and_then(|x| x["value"].as_str())
            .unwrap_or("")
            .to_string()
    };
    let fecha_ms: i64 = r["internalDate"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    CorreoEntrante {
        id: r["id"].as_str().unwrap_or("").to_string(),
        remitente: encabezado("From"),
        asunto: encabezado("Subject"),
        fecha: fecha_ms / 1000,
        cuerpo: None,
    }
}

/// Texto plano de un mensaje MIME (si solo hay HTML, mail-parser lo convierte).
/// Al final se agregan los enlaces del HTML ya decodificados: algunas plataformas
/// (p. ej. Computrabajo) solo indican el estado en el código de seguimiento del enlace.
pub fn texto_de_mime(bytes: &[u8]) -> String {
    let Some(m) = mail_parser::MessageParser::default().parse(bytes) else {
        return String::new();
    };
    let mut texto = m.body_text(0).map(|t| t.into_owned()).unwrap_or_default();
    if let Some(html) = m.body_html(0) {
        let enlaces = enlaces_de_html(&html);
        if !enlaces.is_empty() {
            texto.push_str("\n[enlaces]\n");
            texto.push_str(&enlaces.join("\n"));
        }
    }
    texto
}

/// Destinos `href` del HTML, decodificados y sin repetir.
fn enlaces_de_html(html: &str) -> Vec<String> {
    let mut salida: Vec<String> = Vec::new();
    for parte in html.split("href=\"").skip(1) {
        let Some(fin) = parte.find('"') else { continue };
        let url = decodificar(&decodificar(&parte[..fin].replace("&amp;", "&")));
        if url.starts_with("http") && !salida.contains(&url) {
            salida.push(url);
        }
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn consulta_lista_trabajo_lee_todo() {
        assert_eq!(consulta_lista(100, false), "after:100");
    }

    #[test]
    fn consulta_lista_personal_excluye_categorias() {
        assert_eq!(
            consulta_lista(100, true),
            "after:100 -category:promotions -category:social -category:forums"
        );
    }

    #[test]
    fn perfil_da_el_correo() {
        let r = serde_json::json!({"emailAddress": "a@x.com", "messagesTotal": 3});
        assert_eq!(correo_de_perfil(&r).as_deref(), Some("a@x.com"));
        assert_eq!(correo_de_perfil(&serde_json::json!({})), None);
    }

    #[test]
    fn metadatos() {
        let r: Value = serde_json::from_str(
            r#"{"id":"18c","internalDate":"1797000000123","payload":{"headers":[
                {"name":"Subject","value":"Proceso finalizado: Analista"},
                {"name":"From","value":"Computrabajo <postulaciones@computrabajo.com>"}]}}"#,
        )
        .unwrap();
        let c = correo_de_metadatos(&r);
        assert_eq!(c.id, "18c");
        assert_eq!(c.asunto, "Proceso finalizado: Analista");
        assert!(c.remitente.contains("computrabajo.com"));
        assert_eq!(c.fecha, 1_797_000_000);
    }

    #[test]
    fn espera_ante_limites_de_google() {
        let limite = serde_json::json!({"error":{"code":403,
            "errors":[{"reason":"userRateLimitExceeded"}],"status":"PERMISSION_DENIED"}});
        let sin_permiso = serde_json::json!({"error":{"code":403,
            "errors":[{"reason":"insufficientPermissions"}],"status":"PERMISSION_DENIED"}});
        let vacio = Value::Null;

        // Espera exponencial: 1, 2, 4, 8, 16, 32 s y luego se rinde.
        assert_eq!(espera_tras(429, &vacio, 0), Some(Duration::from_secs(1)));
        assert_eq!(espera_tras(429, &vacio, 3), Some(Duration::from_secs(8)));
        assert_eq!(espera_tras(429, &vacio, 5), Some(Duration::from_secs(32)));
        assert_eq!(espera_tras(429, &vacio, REINTENTOS), None);
        assert_eq!(espera_tras(403, &limite, 0), Some(Duration::from_secs(1)));
        assert_eq!(espera_tras(503, &vacio, 1), Some(Duration::from_secs(2)));
        // Errores que no se arreglan esperando.
        assert_eq!(espera_tras(403, &sin_permiso, 0), None);
        assert_eq!(espera_tras(400, &vacio, 0), None);
        assert_eq!(espera_tras(404, &vacio, 0), None);
    }

    #[test]
    fn lista() {
        let r: Value =
            serde_json::from_str(r#"{"messages":[{"id":"a"},{"id":"b"}],"nextPageToken":"x"}"#)
                .unwrap();
        assert_eq!(ids_de_lista(&r), ["a", "b"]);
        assert!(ids_de_lista(&serde_json::json!({"resultSizeEstimate":0})).is_empty());
    }

    #[test]
    fn cuerpo_html_a_texto() {
        let mime = b"From: a@b.c\r\nSubject: x\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Vacante: <b>T\xc3\xa9cnico RF</b></p>";
        let crudo = BASE64_GMAIL.encode(mime);
        let texto = texto_de_mime(&BASE64_GMAIL.decode(crudo).unwrap());
        assert!(texto.contains("Vacante: Técnico RF"), "{texto}");
    }

    #[test]
    fn agrega_enlaces_decodificados() {
        let mime = b"From: a@b.c\r\nSubject: x\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
            <p>Nuevo estado en Soporte</p><a href=\"https://go.ct.com/go?url=https%3A%2F%2Fct.com%2F%3Futm_campaign%3Dauto_cand_MatchDescartado&amp;lc=MailHanDescartadoTuCV\">Ver</a>\
            <a href=\"mailto:x@y.z\">x</a>";
        let texto = texto_de_mime(mime);
        assert!(texto.contains("Nuevo estado en Soporte"), "{texto}");
        assert!(
            texto.contains("utm_campaign=auto_cand_MatchDescartado"),
            "{texto}"
        );
        assert!(!texto.contains("mailto"), "{texto}");
        let n = crate::texto::normalizar(&texto);
        assert!(crate::texto::contiene_palabra(&n, "matchdescartado"));
    }
}
