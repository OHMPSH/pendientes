//! Correo: el tipo de mensaje que procesa el motor y la fuente de donde vienen.

pub mod gmail;
pub mod google;
pub(crate) mod http;
pub mod oauth;

use crate::error::Resultado;

/// Un correo recibido, con lo mínimo que necesitan las reglas.
#[derive(Debug, Clone)]
pub struct CorreoEntrante {
    /// Id del mensaje en la fuente (Gmail).
    pub id: String,
    /// Encabezado From completo, p. ej. "Computrabajo <postulaciones@computrabajo.com>".
    pub remitente: String,
    pub asunto: String,
    /// Fecha de recepción (segundos Unix).
    pub fecha: i64,
    /// Texto del cuerpo; solo se descarga si alguna regla lo necesita.
    pub cuerpo: Option<String>,
    /// Adelanto del texto que Gmail da junto con los encabezados.
    pub adelanto: String,
}

/// De dónde salen los correos. Gmail en producción; una lista fija en las pruebas.
pub trait FuenteCorreo {
    /// Ids de los mensajes recibidos desde `desde` (segundos Unix), del más antiguo al más nuevo.
    fn listar_desde(&mut self, desde: i64) -> Resultado<Vec<String>>;
    /// Ids de los recibidos desde `desde` que siguen sin abrir, en cualquier orden.
    fn sin_leer(&mut self, desde: i64) -> Resultado<Vec<String>>;
    /// Remitente, asunto y fecha (sin cuerpo).
    fn encabezados(&mut self, id: &str) -> Resultado<CorreoEntrante>;
    /// Texto plano del cuerpo.
    fn cuerpo(&mut self, id: &str) -> Resultado<String>;
}
