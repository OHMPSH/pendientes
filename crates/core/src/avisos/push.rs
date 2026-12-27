//! Avisos a la app del teléfono con Web Push: gratis y sin registro. El texto sale de aquí cifrado
//! con la llave de cada teléfono (RFC 8291); el servicio del navegador (Google, en Android) solo ve
//! a qué teléfono va. El teléfono no deja nada abierto: el sistema despierta la app para mostrarlo.

use std::time::Duration;

use aws_lc_rs::aead::{AES_128_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use aws_lc_rs::agreement::{self, ECDH_P256, PrivateKey, UnparsedPublicKey};
use aws_lc_rs::hkdf::{HKDF_SHA256, KeyType, Prk, Salt};
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::correo::http::agente;
use crate::error::{Error, Resultado};

/// Tamaño de registro que se anuncia; el aviso va en uno solo.
const REGISTRO: u32 = 4096;
/// Lo que cabe sin pasar de los 4096 bytes que aceptan los servicios.
const MAX_CUERPO: usize = 3_000;
/// Si el teléfono está apagado, el aviso lo espera medio día.
const ESPERA_SEGUNDOS: u32 = 12 * 3600;
const VIGENCIA_FIRMA: i64 = 12 * 3600;
/// Los únicos servicios de avisos de los navegadores: a otra dirección no se manda nada.
const SERVICIOS: [&str; 4] = [
    "fcm.googleapis.com",
    "updates.push.services.mozilla.com",
    ".push.apple.com",
    ".notify.windows.com",
];

/// Dónde y con qué llaves recibe un teléfono. Lo crea su navegador al activar las notificaciones.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Destino {
    pub direccion: String,
    pub llave: String,
    pub secreto: String,
}

/// Lo que hace falta para avisar: la clave con la que se firma y los teléfonos.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Canal {
    /// PKCS#8 en base64. Es secreta.
    pub firma: String,
    pub destinos: Vec<Destino>,
}

pub struct Mensaje<'a> {
    /// El mismo en la laptop y en la Raspberry: si las dos avisan, queda uno.
    pub id: &'a str,
    pub titulo: &'a str,
    pub cuerpo: &'a str,
}

/// Cómo terminó con un teléfono.
#[derive(Debug, PartialEq)]
pub enum Envio {
    Enviado,
    /// Desactivó las notificaciones o quitó la app: esa dirección ya no sirve.
    YaNoExiste,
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

fn mal(motivo: &str) -> Error {
    Error::Aviso(motivo.into())
}

fn bytes(texto: &str, largo: usize) -> Resultado<Vec<u8>> {
    B64.decode(texto.trim_end_matches('='))
        .ok()
        .filter(|b| b.len() == largo)
        .ok_or_else(|| mal("esa llave de avisos no es válida"))
}

/// "https://servicio" de una dirección permitida.
fn origen(direccion: &str) -> Option<&str> {
    let resto = direccion.strip_prefix("https://")?;
    let equipo = resto.split('/').next()?;
    let bueno = SERVICIOS.iter().any(|s| match s.strip_prefix('.') {
        Some(_) => equipo.ends_with(s),
        None => equipo == *s,
    });
    bueno.then(|| &direccion[.."https://".len() + equipo.len()])
}

impl Destino {
    /// Revisa lo que mandó el teléfono antes de guardarlo.
    pub fn validar(&self) -> Resultado<()> {
        let limpia =
            self.direccion.len() <= 1_000 && self.direccion.bytes().all(|b| b.is_ascii_graphic());
        if !limpia || origen(&self.direccion).is_none() {
            return Err(mal("ese servicio de avisos no se conoce"));
        }
        bytes(&self.llave, 65)?;
        bytes(&self.secreto, 16).map(|_| ())
    }
}

/// Una clave nueva para firmar. Se crea una vez y la usan la Raspberry y la laptop.
pub fn nueva_firma() -> Resultado<String> {
    let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &SystemRandom::new())
        .map_err(|_| mal("no se pudo crear la clave de avisos"))?;
    Ok(B64.encode(doc.as_ref()))
}

fn par(firma: &str) -> Resultado<EcdsaKeyPair> {
    B64.decode(firma)
        .ok()
        .and_then(|b| EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &b).ok())
        .ok_or_else(|| mal("la clave de avisos no se entiende"))
}

/// La parte pública, que necesita el teléfono para activar las notificaciones.
pub fn publica(firma: &str) -> Resultado<String> {
    Ok(B64.encode(par(firma)?.public_key().as_ref()))
}

/// Prueba ante el servicio que el aviso viene de quien activó el teléfono (RFC 8292).
fn autorizacion(firma: &str, origen: &str, ahora: i64) -> Resultado<String> {
    let par = par(firma)?;
    let cabeza = B64.encode(json!({"typ": "JWT", "alg": "ES256"}).to_string());
    // Sin datos de contacto: no se dan a un servicio de afuera.
    let datos = json!({"aud": origen, "exp": ahora + VIGENCIA_FIRMA, "sub": "https://example.com"});
    let texto = format!("{cabeza}.{}", B64.encode(datos.to_string()));
    let sello = par
        .sign(&SystemRandom::new(), texto.as_bytes())
        .map_err(|_| mal("no se pudo firmar el aviso"))?;
    Ok(format!(
        "vapid t={texto}.{}, k={}",
        B64.encode(sello.as_ref()),
        B64.encode(par.public_key().as_ref())
    ))
}

struct Largo(usize);
impl KeyType for Largo {
    fn len(&self) -> usize {
        self.0
    }
}

fn derivar<const N: usize>(prk: &Prk, info: &[&[u8]]) -> Resultado<[u8; N]> {
    let mut b = [0u8; N];
    prk.expand(info, Largo(N))
        .and_then(|o| o.fill(&mut b))
        .map_err(|_| mal("no se pudo cifrar el aviso"))?;
    Ok(b)
}

fn cifrar(texto: &[u8], d: &Destino, propia: &PrivateKey, sal: [u8; 16]) -> Resultado<Vec<u8>> {
    let falla = |_| mal("no se pudo cifrar el aviso");
    let suya = bytes(&d.llave, 65)?;
    let mia = propia.compute_public_key().map_err(falla)?;
    let comun: [u8; 32] = agreement::agree(
        propia,
        UnparsedPublicKey::new(&ECDH_P256, &suya),
        mal("no se pudo cifrar el aviso"),
        |s| s.try_into().map_err(|_| mal("no se pudo cifrar el aviso")),
    )?;
    let prk = Salt::new(HKDF_SHA256, &bytes(&d.secreto, 16)?).extract(&comun);
    let material: [u8; 32] = derivar(&prk, &[b"WebPush: info\0", &suya, mia.as_ref()])?;
    let prk = Salt::new(HKDF_SHA256, &sal).extract(&material);
    let clave: [u8; 16] = derivar(&prk, &[b"Content-Encoding: aes128gcm\0"])?;
    let numero: [u8; 12] = derivar(&prk, &[b"Content-Encoding: nonce\0"])?;

    let mut cifrado = texto.to_vec();
    // Marca de último registro.
    cifrado.push(2);
    LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &clave).map_err(falla)?)
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(numero),
            Aad::empty(),
            &mut cifrado,
        )
        .map_err(falla)?;
    let mut todo = Vec::with_capacity(86 + cifrado.len());
    todo.extend_from_slice(&sal);
    todo.extend_from_slice(&REGISTRO.to_be_bytes());
    todo.push(mia.as_ref().len() as u8);
    todo.extend_from_slice(mia.as_ref());
    todo.append(&mut cifrado);
    Ok(todo)
}

/// Corta sin partir una letra y avisa que hay más.
fn recortar(texto: &str) -> String {
    if texto.len() <= MAX_CUERPO {
        return texto.into();
    }
    let mut fin = MAX_CUERPO;
    while !texto.is_char_boundary(fin) {
        fin -= 1;
    }
    format!("{}…", texto[..fin].trim_end())
}

impl Canal {
    /// Para pasarlo de la Raspberry a la laptop. Lleva la clave secreta.
    pub fn a_texto(&self) -> Resultado<String> {
        serde_json::to_string(self).map_err(|e| Error::Secretos(e.to_string()))
    }

    pub fn de_texto(texto: &str) -> Resultado<Canal> {
        // Sin el motivo: podría traer parte de la clave.
        serde_json::from_str(texto)
            .map_err(|_| mal("los teléfonos con notificaciones no se entienden"))
    }

    /// Lo manda a cada teléfono; cada quien con su resultado, en el mismo orden.
    pub fn enviar(&self, m: &Mensaje, limite: Duration, ahora: i64) -> Vec<Resultado<Envio>> {
        let texto =
            json!({"id": m.id, "titulo": m.titulo, "cuerpo": recortar(m.cuerpo)}).to_string();
        self.destinos
            .iter()
            .map(|d| self.a_uno(d, texto.as_bytes(), m.id, limite, ahora))
            .collect()
    }

    fn a_uno(
        &self,
        d: &Destino,
        texto: &[u8],
        id: &str,
        limite: Duration,
        ahora: i64,
    ) -> Resultado<Envio> {
        d.validar()?;
        let servicio = origen(&d.direccion).unwrap_or_default();
        let mut sal = [0u8; 16];
        getrandom::fill(&mut sal).map_err(|e| Error::Aviso(e.to_string()))?;
        let propia =
            PrivateKey::generate(&ECDH_P256).map_err(|_| mal("no se pudo cifrar el aviso"))?;
        let cuerpo = cifrar(texto, d, &propia, sal)?;
        let r = agente()
            .post(&d.direccion)
            .config()
            .timeout_global(Some(limite))
            .build()
            .header("Authorization", autorizacion(&self.firma, servicio, ahora)?)
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .header("TTL", ESPERA_SEGUNDOS.to_string())
            // Urgente: es lo que despierta la pantalla apagada.
            .header("Urgency", "high")
            // Si no se ha entregado, el nuevo reemplaza al anterior con el mismo id.
            .header("Topic", id)
            .send(&cuerpo[..])
            // La dirección del teléfono no se escribe en la bitácora.
            .map_err(|_| mal("sin conexión con el servicio de notificaciones"))?;
        match r.status().as_u16() {
            200..=299 => Ok(Envio::Enviado),
            404 | 410 => Ok(Envio::YaNoExiste),
            n => Err(Error::Aviso(format!(
                "el servicio de notificaciones respondió HTTP {n}"
            ))),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey as Verificar};

    fn destino() -> Destino {
        Destino {
            direccion: "https://fcm.googleapis.com/fcm/send/x".into(),
            llave: "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4".into(),
            secreto: "BTBZMqHH6r4Tts7J_aSIgg".into(),
        }
    }

    /// El ejemplo completo del RFC 8291, apéndice A.
    #[test]
    fn cifra_igual_que_el_ejemplo_del_estandar() {
        let mia = PrivateKey::from_private_key(
            &ECDH_P256,
            &bytes("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw", 32).unwrap(),
        )
        .unwrap();
        let sal = bytes("DGv6ra1nlYgDCS1FRnbzlw", 16)
            .unwrap()
            .try_into()
            .unwrap();
        let r = cifrar(
            b"When I grow up, I want to be a watermelon",
            &destino(),
            &mia,
            sal,
        )
        .unwrap();
        assert_eq!(
            B64.encode(r),
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN"
        );
    }

    #[test]
    fn la_firma_se_puede_comprobar_y_no_lleva_datos_personales() {
        let firma = nueva_firma().unwrap();
        let a = autorizacion(&firma, "https://fcm.googleapis.com", 1_000).unwrap();
        let (t, k) = a
            .strip_prefix("vapid t=")
            .unwrap()
            .split_once(", k=")
            .unwrap();
        assert_eq!(k, publica(&firma).unwrap());
        let (texto, sello) = t.rsplit_once('.').unwrap();
        Verificar::new(&ECDSA_P256_SHA256_FIXED, B64.decode(k).unwrap())
            .verify(texto.as_bytes(), &B64.decode(sello).unwrap())
            .unwrap();
        let datos =
            String::from_utf8(B64.decode(texto.split_once('.').unwrap().1).unwrap()).unwrap();
        assert!(datos.contains("\"aud\":\"https://fcm.googleapis.com\"") && !datos.contains('@'));
    }

    /// `Topic` admite 32 caracteres: letras, números, guion y guion bajo.
    #[test]
    fn el_id_distingue_avisos_y_cabe_en_la_cabecera() {
        let a = id_de(&["18c", "Entrevista"]);
        assert_eq!(a, id_de(&["18c", "Entrevista"]));
        assert_ne!(a, id_de(&["18cE", "ntrevista"]));
        assert!(a.len() <= 32 && a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    }

    #[test]
    fn solo_acepta_servicios_de_avisos() {
        assert!(destino().validar().is_ok());
        for mala in [
            "http://fcm.googleapis.com/x",
            "https://192.168.1.1/x",
            "https://fcm.googleapis.com.malo.com/x",
            "https://fcm.googleapis.com@malo.com/x",
            "https://malo.com/fcm.googleapis.com",
            "https://fcm.googleapis.com:8080/x",
            "https://fcm.googleapis.com/x\r\nA: b",
        ] {
            let d = Destino {
                direccion: mala.into(),
                ..destino()
            };
            assert!(d.validar().is_err(), "{mala}");
        }
        assert!(
            Destino {
                llave: "corta".into(),
                ..destino()
            }
            .validar()
            .is_err()
        );
    }

    #[test]
    fn recorta_sin_partir_letras() {
        let r = recortar(&"ñ".repeat(4_000));
        assert!(r.ends_with('…') && r.len() <= MAX_CUERPO + 3);
        assert_eq!(recortar("corto"), "corto");
    }
}
