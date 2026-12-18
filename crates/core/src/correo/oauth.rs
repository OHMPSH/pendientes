//! Inicio de sesión con Google para apps de escritorio: PKCE + redirección a
//! 127.0.0.1 en un puerto libre. Sin servidor externo ni dependencias pesadas.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

use super::http::{agente, codificar, decodificar, json, mensaje_error};
use crate::config::ConfigGoogle;
use crate::error::{Error, Resultado};

/// Solo lectura de correo y calendario.
pub const ALCANCES: &str = "https://www.googleapis.com/auth/gmail.readonly https://www.googleapis.com/auth/calendar.readonly";
const URL_AUTORIZACION: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const URL_TOKEN: &str = "https://oauth2.googleapis.com/token";

/// Par verificador/desafío de PKCE.
pub struct Pkce {
    pub verificador: String,
    pub desafio: String,
}

/// 32 bytes aleatorios → verificador base64url (43 caracteres).
pub fn generar_pkce() -> Resultado<Pkce> {
    let verificador = aleatorio()?;
    Ok(Pkce {
        desafio: desafio_de(&verificador),
        verificador,
    })
}

/// desafío = base64url(sha256(verificador)), método S256.
pub fn desafio_de(verificador: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verificador.as_bytes()))
}

fn aleatorio() -> Resultado<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|e| Error::Google(format!("sin aleatoriedad del sistema: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// URL que se abre en el navegador para que el usuario autorice.
pub fn url_autorizacion(client_id: &str, redireccion: &str, desafio: &str, estado: &str) -> String {
    let p = [
        ("client_id", client_id),
        ("redirect_uri", redireccion),
        ("response_type", "code"),
        ("scope", ALCANCES),
        ("code_challenge", desafio),
        ("code_challenge_method", "S256"),
        ("access_type", "offline"),
        ("prompt", "consent"),
        ("state", estado),
    ];
    let consulta: Vec<String> = p
        .iter()
        .map(|(k, v)| format!("{k}={}", codificar(v)))
        .collect();
    format!("{URL_AUTORIZACION}?{}", consulta.join("&"))
}

/// Cuánto se espera a que termines de iniciar sesión en el navegador.
const ESPERA_LOGIN: Duration = Duration::from_secs(5 * 60);

/// Cuando no se termina el inicio de sesión a tiempo.
pub const LOGIN_SIN_RESPUESTA: &str =
    "No terminaste de iniciar sesión en el navegador a tiempo. Vuelve a intentarlo.";

/// Lo que se muestra cuando Google rechaza el inicio de sesión.
pub const ACCESO_DENEGADO: &str = "Google rechazó el acceso. Si tu proyecto de Google Cloud está en modo de prueba, agrega esta cuenta como usuario de prueba en la pantalla de consentimiento.";

/// Saca el código de la primera línea de la petición, p. ej.
/// `GET /?state=abc&code=4%2F0A&scope=... HTTP/1.1`. Verifica `state`.
pub fn extraer_codigo(linea: &str, estado: &str) -> Resultado<Option<String>> {
    let ruta = linea.split_whitespace().nth(1).unwrap_or("");
    let Some((_, consulta)) = ruta.split_once('?') else {
        return Ok(None); // p. ej. /favicon.ico
    };
    let mut codigo = None;
    let mut estado_ok = false;
    for par in consulta.split('&') {
        let (k, v) = par.split_once('=').unwrap_or((par, ""));
        match k {
            "code" => codigo = Some(decodificar(v)),
            "state" => estado_ok = decodificar(v) == estado,
            "error" if decodificar(v) == "access_denied" => {
                return Err(Error::Google(ACCESO_DENEGADO.into()));
            }
            "error" => {
                return Err(Error::Google(format!(
                    "autorización cancelada ({})",
                    decodificar(v)
                )));
            }
            _ => {}
        }
    }
    if !estado_ok {
        return Err(Error::Google(
            "respuesta de autorización no válida (state)".into(),
        ));
    }
    Ok(codigo)
}

/// Espera la redirección de Google en `oyente` hasta `limite`. Sin respuesta (pestaña
/// cerrada, inicio abandonado) termina con error en lugar de esperar para siempre.
fn esperar_codigo(oyente: &TcpListener, estado: &str, limite: Duration) -> Resultado<String> {
    oyente.set_nonblocking(true)?;
    let fin = Instant::now() + limite;
    loop {
        let mut conexion = match oyente.accept() {
            Ok((c, _)) => c,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= fin {
                    return Err(Error::Google(LOGIN_SIN_RESPUESTA.into()));
                }
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
            Err(e) => return Err(e.into()),
        };
        conexion.set_nonblocking(false)?;
        let mut linea = String::new();
        BufReader::new(&conexion).read_line(&mut linea)?;
        let resultado = extraer_codigo(&linea, estado);
        let html = match &resultado {
            Ok(Some(_)) => "<h2>Listo. Ya puedes cerrar esta pestaña y volver a Pendientes.</h2>",
            Ok(None) => "",
            Err(_) => "<h2>No se pudo iniciar sesión. Vuelve a intentarlo.</h2>",
        };
        let _ = write!(
            conexion,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<!doctype html><meta charset=utf-8><body style=\"font-family:Segoe UI,sans-serif;padding:3em\">{html}</body>"
        );
        match resultado {
            Ok(Some(c)) => return Ok(c),
            Ok(None) => continue,
            Err(e) => return Err(e),
        }
    }
}

/// Abre el navegador, espera la autorización y devuelve el token de actualización.
/// `abrir` recibe la URL (para abrir el navegador o mostrarla).
pub fn iniciar_sesion(g: &ConfigGoogle, abrir: impl Fn(&str)) -> Resultado<String> {
    let oyente = TcpListener::bind("127.0.0.1:0")?;
    let redireccion = format!("http://127.0.0.1:{}", oyente.local_addr()?.port());
    let pkce = generar_pkce()?;
    let estado = aleatorio()?;
    abrir(&url_autorizacion(
        &g.client_id,
        &redireccion,
        &pkce.desafio,
        &estado,
    ));

    let codigo = esperar_codigo(&oyente, &estado, ESPERA_LOGIN)?;

    let (estado_http, cuerpo) = json(agente().post(URL_TOKEN).send_form([
        ("code", codigo.as_str()),
        ("client_id", g.client_id.as_str()),
        ("client_secret", g.client_secret.as_str()),
        ("redirect_uri", redireccion.as_str()),
        ("grant_type", "authorization_code"),
        ("code_verifier", pkce.verificador.as_str()),
    ]))?;
    if estado_http != 200 {
        return Err(Error::Google(format!(
            "no se obtuvo el token: {}",
            mensaje_error(&cuerpo)
        )));
    }
    cuerpo["refresh_token"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| Error::Google("Google no devolvió token de actualización; revoca el acceso en tu cuenta y repite `motor login`".into()))
}

/// Cambia el token de actualización por uno de acceso (válido ~1 hora).
pub fn token_acceso(g: &ConfigGoogle, refresh: &str) -> Resultado<String> {
    let (estado, cuerpo) = json(agente().post(URL_TOKEN).send_form([
        ("client_id", g.client_id.as_str()),
        ("client_secret", g.client_secret.as_str()),
        ("refresh_token", refresh),
        ("grant_type", "refresh_token"),
    ]))?;
    match (estado, cuerpo["access_token"].as_str()) {
        (200, Some(t)) => Ok(t.to_string()),
        // Token revocado o caducado: hay que volver a iniciar sesión.
        (400 | 401, _) if cuerpo["error"] == "invalid_grant" => Err(Error::SinSesion),
        _ => Err(Error::Google(mensaje_error(&cuerpo))),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn login_abandonado_termina_por_tiempo() {
        let oyente = TcpListener::bind("127.0.0.1:0").unwrap();
        let inicio = std::time::Instant::now();
        match esperar_codigo(&oyente, "xyz", Duration::from_millis(300)) {
            Err(Error::Google(m)) => assert_eq!(m, LOGIN_SIN_RESPUESTA),
            otro => panic!("esperaba tiempo agotado, vino {otro:?}"),
        }
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn acceso_denegado_explica_usuarios_de_prueba() {
        match extraer_codigo("GET /?error=access_denied&state=xyz HTTP/1.1", "xyz") {
            Err(Error::Google(m)) => assert_eq!(m, ACCESO_DENEGADO),
            otro => panic!("esperaba acceso denegado, vino {otro:?}"),
        }
    }

    #[test]
    fn pkce_rfc7636() {
        // Ejemplo del apéndice B de RFC 7636.
        assert_eq!(
            desafio_de("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        let p = generar_pkce().unwrap();
        assert_eq!(p.verificador.len(), 43);
    }

    #[test]
    fn extrae_codigo_y_valida_state() {
        let l = "GET /?state=xyz&code=4%2F0AbC&scope=a HTTP/1.1";
        assert_eq!(extraer_codigo(l, "xyz").unwrap().as_deref(), Some("4/0AbC"));
        assert!(extraer_codigo(l, "otro").is_err());
        assert_eq!(
            extraer_codigo("GET /favicon.ico HTTP/1.1", "xyz").unwrap(),
            None
        );
        assert!(extraer_codigo("GET /?state=xyz&error=access_denied HTTP/1.1", "xyz").is_err());
    }

    #[test]
    fn url_lleva_lo_necesario() {
        let u = url_autorizacion("id.apps", "http://127.0.0.1:5000", "DESAFIO", "E");
        assert!(u.starts_with(URL_AUTORIZACION));
        assert!(u.contains("code_challenge=DESAFIO"));
        assert!(u.contains("access_type=offline"));
        assert!(u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5000"));
        assert!(u.contains("gmail.readonly"));
    }
}
