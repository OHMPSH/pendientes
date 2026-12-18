//! Token de Google guardado en el almacén seguro del sistema
//! (Credential Manager en Windows). Nunca se escribe en disco ni en el repo.

use crate::error::{Error, Resultado};

const SERVICIO: &str = "pendientes-google";

fn entrada(cuenta: &str) -> Resultado<keyring::Entry> {
    keyring::Entry::new(SERVICIO, cuenta).map_err(|e| Error::Secretos(e.to_string()))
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
