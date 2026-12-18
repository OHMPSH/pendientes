//! Ajustes propios de la app, guardados en `meta` con el prefijo `app.`.

use super::Db;
use crate::error::Resultado;

const PREFIJO: &str = "app.";

impl Db {
    pub fn ajuste(&self, clave: &str) -> Resultado<Option<String>> {
        self.meta_leer(&format!("{PREFIJO}{clave}"))
    }

    pub fn fijar_ajuste(&self, clave: &str, valor: &str) -> Resultado<()> {
        self.meta_escribir(&format!("{PREFIJO}{clave}"), valor)
    }
}
