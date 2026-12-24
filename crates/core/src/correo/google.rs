//! Acceso con token a las APIs de Google, compartido por Gmail y Calendar.

use serde_json::Value;
use std::time::Duration;

use super::http::{agente, json};
use super::oauth::token_acceso;
use crate::config::ConfigGoogle;
use crate::error::Resultado;

#[derive(Clone)]
pub struct ClienteGoogle {
    google: ConfigGoogle,
    refresh: String,
    acceso: String,
    agente: ureq::Agent,
}

impl ClienteGoogle {
    /// Conecta usando el token de actualización guardado.
    pub fn conectar(google: &ConfigGoogle, refresh: String) -> Resultado<ClienteGoogle> {
        let acceso = token_acceso(google, &refresh)?;
        Ok(ClienteGoogle {
            google: google.clone(),
            refresh,
            acceso,
            agente: agente(),
        })
    }

    /// GET con el token; devuelve el código HTTP y el cuerpo. Si el token caducó (401) se
    /// renueva una vez; si Google pide bajar el ritmo (límite por minuto) o falla de su
    /// lado, espera y reintenta.
    pub(crate) fn respuesta(&mut self, url: &str) -> Resultado<(u16, Value)> {
        let mut renovado = false;
        let mut esperas = 0;
        loop {
            let (estado, cuerpo) = json(
                self.agente
                    .get(url)
                    .header("Authorization", &format!("Bearer {}", self.acceso))
                    .call(),
            )?;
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
                None => return Ok((estado, cuerpo)),
            }
        }
    }
}

/// Razones de un error de Google, en su formato viejo (`errors`) y nuevo (`details`).
pub(crate) fn razones(cuerpo: &Value) -> Vec<&str> {
    ["errors", "details"]
        .iter()
        .filter_map(|lista| cuerpo["error"][*lista].as_array())
        .flatten()
        .filter_map(|e| e["reason"].as_str())
        .collect()
}

/// Máximo de esperas por solicitud (1+2+4+8+16+32 = 63 s en total).
const REINTENTOS: u32 = 6;

/// Cuánto esperar antes de reintentar, o `None` si esperar no sirve.
/// Reintenta ante 429, 403 por límite de ritmo y errores 5xx de Google.
pub fn espera_tras(estado: u16, cuerpo: &Value, intento: u32) -> Option<Duration> {
    let por_limite = || {
        cuerpo["error"]["status"] == "RESOURCE_EXHAUSTED"
            || razones(cuerpo)
                .iter()
                .any(|r| matches!(*r, "rateLimitExceeded" | "userRateLimitExceeded"))
    };
    let reintentable =
        matches!(estado, 429 | 500 | 502 | 503 | 504) || (estado == 403 && por_limite());
    (reintentable && intento < REINTENTOS).then(|| Duration::from_secs(1 << intento))
}

#[cfg(test)]
mod pruebas {
    use super::*;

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
}
