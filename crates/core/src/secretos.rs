//! Accesos de Google, un token por cuenta. Nunca se escriben en claro en disco ni en el repo.
//!
//! En Windows viven en el Credential Manager. En la Raspberry están en un solo archivo cifrado
//! (`/etc/pendientes/google.cred`) que systemd descifra en memoria al arrancar el servicio; aquí
//! solo se leen: se conectan en la laptop y se pasan con `motor exportar-sesiones`.

use std::collections::BTreeMap;

use crate::error::{Error, Resultado};

/// Token de una cuenta dentro de `{"correo": "token"}`.
#[cfg(any(test, not(windows)))]
fn token_de(json: &str, cuenta: &str) -> Resultado<String> {
    let mut todos: BTreeMap<String, String> = serde_json::from_str(json.trim())
        .map_err(|_| Error::Secretos("el archivo de accesos no se entiende".into()))?;
    todos.remove(cuenta).ok_or(Error::SinSesion)
}

/// Los accesos de esas cuentas como `{"correo": "token"}`; las que no tienen sesión se omiten.
pub fn exportar(cuentas: &[String]) -> Resultado<String> {
    let mut todos = BTreeMap::new();
    for c in cuentas {
        match leer_token(c) {
            Ok(t) => todos.insert(c, t),
            Err(Error::SinSesion) => continue,
            Err(e) => return Err(e),
        };
    }
    if todos.is_empty() {
        return Err(Error::SinSesion);
    }
    serde_json::to_string(&todos).map_err(|e| Error::Secretos(e.to_string()))
}

#[cfg(windows)]
mod sistema {
    use super::{Error, Resultado};

    const SERVICIO: &str = "pendientes-google";

    fn entrada(cuenta: &str) -> Resultado<keyring::Entry> {
        keyring::Entry::new(SERVICIO, cuenta).map_err(|e| Error::Secretos(e.to_string()))
    }

    /// Copia de los teléfonos con notificaciones y su clave, para avisar sin la Raspberry.
    fn avisos() -> Resultado<keyring::Entry> {
        keyring::Entry::new("pendientes-avisos", "telefonos")
            .map_err(|e| Error::Secretos(e.to_string()))
    }

    pub fn guardar_avisos(texto: &str) -> Resultado<()> {
        // Como bytes caben el doble que como texto.
        avisos()?
            .set_secret(texto.as_bytes())
            .map_err(|e| Error::Secretos(e.to_string()))
    }

    pub fn leer_avisos() -> Resultado<Option<String>> {
        match avisos()?.get_secret() {
            Ok(b) => Ok(String::from_utf8(b).ok()),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(Error::Secretos(e.to_string())),
        }
    }

    pub fn guardar_token(cuenta: &str, token: &str) -> Resultado<()> {
        entrada(cuenta)?
            .set_password(token)
            .map_err(|e| Error::Secretos(e.to_string()))
    }

    /// Token de actualización guardado; `Error::SinSesion` si no hay.
    pub fn leer_token(cuenta: &str) -> Resultado<String> {
        match entrada(cuenta)?.get_password() {
            Ok(t) => Ok(t),
            Err(keyring::Error::NoEntry) => Err(Error::SinSesion),
            Err(e) => Err(Error::Secretos(e.to_string())),
        }
    }

    pub fn borrar_token(cuenta: &str) -> Resultado<()> {
        match entrada(cuenta)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(Error::Secretos(e.to_string())),
        }
    }
}

#[cfg(not(windows))]
mod sistema {
    use super::{Error, Resultado, token_de};

    /// Nombre de la credencial en `LoadCredentialEncrypted=` del servicio.
    const CREDENCIAL: &str = "google";

    fn en_la_laptop<T>() -> Resultado<T> {
        Err(Error::Secretos(
            "aquí los accesos son de solo lectura; conecta o quita la cuenta en la laptop".into(),
        ))
    }

    pub fn guardar_token(_cuenta: &str, _token: &str) -> Resultado<()> {
        en_la_laptop()
    }

    /// Token de la cuenta; `Error::SinSesion` si no está o si no lo arrancó systemd.
    pub fn leer_token(cuenta: &str) -> Resultado<String> {
        let carpeta = std::env::var_os("CREDENTIALS_DIRECTORY").ok_or(Error::SinSesion)?;
        let ruta = std::path::Path::new(&carpeta).join(CREDENCIAL);
        let json = std::fs::read_to_string(&ruta).map_err(|e| Error::archivo(&ruta, e))?;
        token_de(&json, cuenta)
    }

    pub fn borrar_token(_cuenta: &str) -> Resultado<()> {
        en_la_laptop()
    }
}

pub use sistema::{borrar_token, guardar_token, leer_token};
#[cfg(windows)]
pub use sistema::{guardar_avisos, leer_avisos};

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_el_token_de_cada_cuenta() {
        // PowerShell agrega un salto de línea al pasar el texto por «|».
        let json = "{\"a@x.com\":\"uno\",\"b@x.com\":\"dos\"}\r\n";
        assert_eq!(token_de(json, "b@x.com").unwrap(), "dos");
        assert!(matches!(token_de(json, "c@x.com"), Err(Error::SinSesion)));
    }

    #[test]
    fn un_archivo_roto_no_ensena_su_contenido() {
        let e = token_de("{\"a@x.com\": clave-123", "a@x.com").unwrap_err();
        assert!(!e.to_string().contains("clave-123"));
    }
}
