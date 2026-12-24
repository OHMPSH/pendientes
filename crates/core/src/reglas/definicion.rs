//! Formato de reglas.toml tal como se lee del archivo.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct ArchivoReglas {
    #[serde(rename = "regla", default)]
    pub reglas: Vec<ReglaToml>,
    #[serde(default)]
    pub calendario: CalendarioToml,
}

/// Sección `[calendario]`: palabras del título que mandan un evento a Postulaciones.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CalendarioToml {
    pub postulaciones: Vec<String>,
}

impl Default for CalendarioToml {
    fn default() -> Self {
        CalendarioToml {
            postulaciones: [
                "entrevista",
                "evaluacion",
                "psicometric",
                "reclutador",
                "reclutadora",
                "vacante",
            ]
            .map(String::from)
            .to_vec(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReglaToml {
    pub id: String,
    #[serde(default)]
    pub remitentes: Vec<String>,
    #[serde(default)]
    pub asunto: Vec<String>,
    #[serde(default)]
    pub cuerpo: Vec<String>,
    pub plataforma: Option<String>,
    #[serde(default)]
    pub capturar: Capturas,
    pub estado: Option<String>,
    pub pendiente: Option<String>,
    pub aviso: Option<String>,
    #[serde(default)]
    pub ignorar: bool,
    #[serde(default)]
    pub continuar: bool,
    /// pago | paquete | cita | seguridad; sin categoría es de postulaciones.
    pub categoria: Option<String>,
    #[serde(default)]
    pub importante: bool,
    #[serde(default)]
    pub extraer: Vec<ExtraerToml>,
    pub limite: Option<CapturaToml>,
}

/// Dato que se guarda con el correo, p. ej. "Monto" o "Guía".
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExtraerToml {
    pub etiqueta: String,
    pub campo: String,
    pub patron: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CapturaToml {
    pub campo: String,
    pub patron: String,
}

/// `capturar` puede ser una tabla o una lista de tablas (p. ej. puesto del asunto
/// y empresa del cuerpo).
#[derive(Debug, Deserialize, Default)]
#[serde(untagged)]
pub(super) enum Capturas {
    #[default]
    Ninguna,
    Una(CapturaToml),
    Varias(Vec<CapturaToml>),
}

impl Capturas {
    pub fn lista(self) -> Vec<CapturaToml> {
        match self {
            Capturas::Ninguna => Vec::new(),
            Capturas::Una(c) => vec![c],
            Capturas::Varias(v) => v,
        }
    }
}
