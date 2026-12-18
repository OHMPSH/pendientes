//! Formato de reglas.toml tal como se lee del archivo.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct ArchivoReglas {
    #[serde(rename = "regla", default)]
    pub reglas: Vec<ReglaToml>,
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
    pub capturar: Option<CapturaToml>,
    pub estado: Option<String>,
    pub pendiente: Option<String>,
    pub aviso: Option<String>,
    #[serde(default)]
    pub ignorar: bool,
    #[serde(default)]
    pub continuar: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CapturaToml {
    pub campo: String,
    pub patron: String,
}
