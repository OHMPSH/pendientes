//! Pendientes en el teléfono: una página ligera que guarda una copia y funciona sin conexión.
//!
//! `motor telefono` atiende una sola visita por la entrada y la salida estándar y termina. systemd
//! lo llama cuando Nginx le pasa una (`pendientes-telefono.socket`): sin visitas no hay nada
//! encendido. Solo entra un teléfono vinculado con un código que se pide en la laptop.

pub mod acceso;
pub mod datos;
mod dinero;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::avisos::push::Destino;
use crate::db::Db;
use crate::error::Resultado;
use acceso::{Accesos, hexa};

const MAX_CABECERA: u64 = 16 * 1024;
const MAX_CUERPO: usize = 64 * 1024;
/// `__Host-`: el navegador solo la acepta con HTTPS y no la comparte con otra dirección.
const GALLETA: &str = "__Host-pendientes";
/// 400 días, lo más que acepta el navegador. Se renueva en cada visita.
const DURACION: u32 = 400 * 86_400;

/// Lo que se instala en el teléfono: (ruta, tipo, contenido).
const PAGINA: &[(&str, &str, &[u8])] = &[
    (
        "/",
        "text/html; charset=utf-8",
        include_bytes!("web/index.html"),
    ),
    (
        "/app.js",
        "text/javascript; charset=utf-8",
        include_bytes!("web/app.js"),
    ),
    (
        "/presupuesto.js",
        "text/javascript; charset=utf-8",
        include_bytes!("web/presupuesto.js"),
    ),
    (
        "/avisos.js",
        "text/javascript; charset=utf-8",
        include_bytes!("web/avisos.js"),
    ),
    (
        "/estilo.css",
        "text/css; charset=utf-8",
        include_bytes!("web/estilo.css"),
    ),
    (
        "/manifest.webmanifest",
        "application/manifest+json",
        include_bytes!("web/manifest.webmanifest"),
    ),
    (
        "/onest.woff2",
        "font/woff2",
        include_bytes!("web/onest.woff2"),
    ),
    (
        "/icono-192.png",
        "image/png",
        include_bytes!("web/icono-192.png"),
    ),
    (
        "/icono-512.png",
        "image/png",
        include_bytes!("web/icono-512.png"),
    ),
];
/// Lleva la huella de todo lo anterior: si algo cambia, el teléfono se actualiza solo.
const GUARDIAN: &str = include_str!("web/sw.js");

const SEGURIDAD: &str = "Content-Security-Policy: default-src 'none'; script-src 'self'; \
style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; manifest-src 'self'; \
worker-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\n\
X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Robots-Tag: noindex, nofollow\r\n\
Strict-Transport-Security: max-age=31536000\r\n";

/// Dónde se guardan los teléfonos vinculados: junto a la base.
pub fn ruta_accesos(base: &Path) -> PathBuf {
    base.with_file_name("telefono.db")
}

struct Pedido {
    metodo: String,
    ruta: String,
    llave: Option<String>,
    /// Lo manda la propia página; otro sitio no puede ponerlo sin permiso.
    propio: bool,
    etiqueta: String,
    cuerpo: Vec<u8>,
}

struct Respuesta {
    codigo: &'static str,
    tipo: &'static str,
    extra: String,
    cuerpo: Vec<u8>,
}

impl Respuesta {
    fn json(codigo: &'static str, valor: serde_json::Value) -> Respuesta {
        Respuesta {
            codigo,
            tipo: "application/json",
            extra: "Cache-Control: no-store\r\n".into(),
            cuerpo: valor.to_string().into_bytes(),
        }
    }

    fn error(codigo: &'static str, motivo: &str) -> Respuesta {
        Respuesta::json(codigo, json!({"error": motivo}))
    }
}

fn leer(entrada: impl Read) -> std::io::Result<Option<Pedido>> {
    let mut entrada = BufReader::new(entrada).take(MAX_CABECERA);
    let mut linea = String::new();
    entrada.read_line(&mut linea)?;
    let mut partes = linea.split_whitespace();
    let (Some(metodo), Some(ruta)) = (partes.next(), partes.next()) else {
        return Ok(None);
    };
    let mut p = Pedido {
        metodo: metodo.into(),
        ruta: ruta.split('?').next().unwrap_or_default().into(),
        llave: None,
        propio: false,
        etiqueta: String::new(),
        cuerpo: Vec::new(),
    };
    let mut largo = 0usize;
    loop {
        let mut linea = String::new();
        // Cabecera cortada o demasiado larga.
        if entrada.read_line(&mut linea)? == 0 {
            return Ok(None);
        }
        let linea = linea.trim_end();
        if linea.is_empty() {
            break;
        }
        let Some((nombre, valor)) = linea.split_once(':') else {
            return Ok(None);
        };
        let valor = valor.trim();
        match nombre.to_ascii_lowercase().as_str() {
            "content-length" => match valor.parse() {
                Ok(n) if n <= MAX_CUERPO => largo = n,
                _ => return Ok(None),
            },
            "cookie" => {
                p.llave = valor
                    .split(';')
                    .filter_map(|c| c.trim().split_once('='))
                    .find(|(n, _)| *n == GALLETA)
                    .map(|(_, v)| v.to_string());
            }
            "x-pendientes" => p.propio = true,
            "if-none-match" => p.etiqueta = valor.into(),
            _ => {}
        }
    }
    p.cuerpo = vec![0; largo];
    entrada.set_limit(largo as u64);
    entrada.read_exact(&mut p.cuerpo)?;
    Ok(Some(p))
}

fn escribir(mut salida: impl Write, r: &Respuesta, con_cuerpo: bool) -> std::io::Result<()> {
    write!(
        salida,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n{SEGURIDAD}{}\r\n",
        r.codigo,
        r.tipo,
        r.cuerpo.len(),
        r.extra
    )?;
    if con_cuerpo {
        salida.write_all(&r.cuerpo)?;
    }
    salida.flush()
}

/// Atiende una visita y termina.
pub fn atender(entrada: impl Read, salida: impl Write, base: &Path, ahora: i64) -> Resultado<()> {
    let (respuesta, con_cuerpo, falla) = match leer(entrada) {
        Ok(Some(p)) => {
            let con_cuerpo = p.metodo != "HEAD";
            match responder(&p, base, ahora) {
                Ok(r) => (r, con_cuerpo, None),
                // El motivo queda en la bitácora; afuera no se cuenta.
                Err(e) => (
                    Respuesta::error("503 Service Unavailable", "La Raspberry no pudo contestar."),
                    con_cuerpo,
                    Some(e),
                ),
            }
        }
        Ok(None) => (
            Respuesta::error("400 Bad Request", "No se entiende."),
            true,
            None,
        ),
        // Se fue a medias: no hay a quién contestarle.
        Err(_) => return Ok(()),
    };
    // Si el teléfono perdió la señal, no es un error de aquí.
    let _ = escribir(salida, &respuesta, con_cuerpo);
    falla.map_or(Ok(()), Err)
}

fn responder(p: &Pedido, base: &Path, ahora: i64) -> Resultado<Respuesta> {
    let leyendo = p.metodo == "GET" || p.metodo == "HEAD";
    if leyendo && let Some(r) = estatico(p) {
        return Ok(r);
    }
    let accesos = || Accesos::abrir(&ruta_accesos(base));
    match (p.metodo.as_str(), p.ruta.as_str()) {
        ("POST", "/vincular") if p.propio => vincular(p, &accesos()?, ahora),
        // Nginx pregunta antes de mostrar otra página de la Raspberry (auth_request).
        ("GET", "/acceso") if p.propio => {
            let llave = p.llave.as_deref().unwrap_or_default();
            Ok(if accesos()?.validar(llave, ahora)? {
                Respuesta::json("200 OK", json!({}))
            } else {
                Respuesta::error("401 Unauthorized", "Este dispositivo no está vinculado.")
            })
        }
        ("GET", "/datos") | ("POST", "/cambios" | "/resumen" | "/avisos") if p.propio => {
            let accesos = accesos()?;
            let llave = p.llave.as_deref().unwrap_or_default();
            if !accesos.validar(llave, ahora)? {
                return Ok(Respuesta::error(
                    "401 Unauthorized",
                    "Este dispositivo no está vinculado.",
                ));
            }
            let mut r = match p.ruta.as_str() {
                "/datos" => enviar(base, &accesos, p, ahora)?,
                "/avisos" => activar_avisos(&accesos, p)?,
                "/resumen" => {
                    datos::pedir_resumen(&Db::abrir_lectura(base)?, base, ahora)?;
                    Respuesta::json("200 OK", json!({}))
                }
                _ => cambiar(base, &accesos, p, ahora)?,
            };
            r.extra.push_str(&galleta(llave, DURACION));
            Ok(r)
        }
        _ => Ok(Respuesta::error("404 Not Found", "No existe.")),
    }
}

fn galleta(llave: &str, segundos: u32) -> String {
    format!(
        "Set-Cookie: {GALLETA}={llave}; Path=/; Max-Age={segundos}; Secure; HttpOnly; SameSite=Strict\r\n"
    )
}

fn estatico(p: &Pedido) -> Option<Respuesta> {
    let (tipo, cuerpo) = if p.ruta == "/sw.js" {
        let mut suma = Sha256::new();
        for (_, _, c) in PAGINA {
            suma.update(c);
        }
        let version = hexa(&suma.finalize()[..8]);
        let texto = GUARDIAN.replace("{version}", &version);
        ("text/javascript; charset=utf-8", texto.into_bytes())
    } else {
        let (_, tipo, c) = PAGINA.iter().find(|(ruta, ..)| *ruta == p.ruta)?;
        (*tipo, c.to_vec())
    };
    Some(con_etiqueta(p, "no-cache", tipo, cuerpo))
}

/// Si el teléfono ya tiene exactamente eso, solo se le dice que sigue igual.
fn con_etiqueta(p: &Pedido, cache: &str, tipo: &'static str, cuerpo: Vec<u8>) -> Respuesta {
    let etiqueta = hexa(&Sha256::digest(&cuerpo)[..12]);
    let igual = p.etiqueta.contains(&etiqueta);
    Respuesta {
        codigo: if igual { "304 Not Modified" } else { "200 OK" },
        tipo,
        extra: format!("Cache-Control: {cache}\r\nETag: \"{etiqueta}\"\r\n"),
        cuerpo: if igual { Vec::new() } else { cuerpo },
    }
}

/// Los datos y si este teléfono recibe avisos.
fn todo(db: &Db, base: &Path, accesos: &Accesos, p: &Pedido, ahora: i64) -> Resultado<Value> {
    let mut todo = datos::datos(db, base, ahora)?;
    let (clave, activo) = accesos.avisos_de(p.llave.as_deref().unwrap_or_default())?;
    todo["avisos"] = json!({"clave": clave, "activo": activo});
    Ok(todo)
}

/// Guarda dónde recibe avisos este teléfono; con `{}` se quitan.
fn activar_avisos(accesos: &Accesos, p: &Pedido) -> Resultado<Respuesta> {
    let llave = p.llave.as_deref().unwrap_or_default();
    if p.cuerpo.trim_ascii() == b"{}" {
        accesos.guardar_avisos(llave, None)?;
        return Ok(Respuesta::json("200 OK", json!({})));
    }
    match serde_json::from_slice::<Destino>(&p.cuerpo) {
        Ok(d) if d.validar().is_ok() => {
            accesos.guardar_avisos(llave, Some(&d))?;
            Ok(Respuesta::json("200 OK", json!({})))
        }
        _ => Ok(Respuesta::error(
            "400 Bad Request",
            "Esa dirección de avisos no se acepta.",
        )),
    }
}

fn enviar(base: &Path, accesos: &Accesos, p: &Pedido, ahora: i64) -> Resultado<Respuesta> {
    let cuerpo = todo(&Db::abrir_lectura(base)?, base, accesos, p, ahora)?
        .to_string()
        .into_bytes();
    // private: lo guarda la página, nunca un intermediario.
    Ok(con_etiqueta(
        p,
        "private, no-cache",
        "application/json",
        cuerpo,
    ))
}

fn cambiar(base: &Path, accesos: &Accesos, p: &Pedido, ahora: i64) -> Resultado<Respuesta> {
    let Ok(cambios) = serde_json::from_slice::<Vec<datos::Cambio>>(&p.cuerpo) else {
        return Ok(Respuesta::error(
            "400 Bad Request",
            "Ese cambio no se entiende.",
        ));
    };
    let db = Db::abrir(base)?;
    let rechazados = datos::aplicar(&db, accesos, &cambios, ahora)?;
    let mut todo = todo(&db, base, accesos, p, ahora)?;
    todo["rechazados"] = json!(rechazados);
    Ok(Respuesta::json("200 OK", todo))
}

fn vincular(p: &Pedido, accesos: &Accesos, ahora: i64) -> Resultado<Respuesta> {
    #[derive(Deserialize)]
    struct Pide {
        codigo: String,
        #[serde(default)]
        nombre: String,
    }
    let Ok(pide) = serde_json::from_slice::<Pide>(&p.cuerpo) else {
        return Ok(Respuesta::error("400 Bad Request", "Falta el código."));
    };
    let codigo: String = pide.codigo.chars().filter(char::is_ascii_digit).collect();
    let nombre: String = pide
        .nombre
        .chars()
        .filter(|c| !c.is_control())
        .take(40)
        .collect();
    let nombre = if nombre.trim().is_empty() {
        "Teléfono"
    } else {
        nombre.trim()
    };
    Ok(match accesos.vincular(&codigo, nombre, ahora)? {
        Some(llave) => {
            let mut r = Respuesta::json("200 OK", json!({"vinculado": true}));
            r.extra.push_str(&galleta(&llave, DURACION));
            r
        }
        None => Respuesta::error("403 Forbidden", "Ese código no es, ya venció o se agotó."),
    })
}
