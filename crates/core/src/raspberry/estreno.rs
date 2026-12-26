//! Pasar los datos de la laptop a una Raspberry recién instalada. Se hace una sola vez.

use std::path::Path;

use toml::{Table, Value};

use super::{BASE, Raspberry, nuevo_id};
use crate::config::Config;
use crate::db::Db;
use crate::error::{Error, Resultado};

/// config.toml de la Raspberry a partir del de la laptop: lo mismo, sin las rutas de Windows y
/// con el Excel marcado como remoto.
pub fn config_para_la_raspberry(texto: &str) -> Resultado<String> {
    let fallo = |e: String| Error::Raspberry(format!("config.toml: {e}"));
    let mut t: Table = texto
        .parse()
        .map_err(|e: toml::de::Error| fallo(e.to_string()))?;
    for seccion in ["raspberry", "rutas", "enlaces"] {
        t.remove(seccion);
    }
    if let Some(Value::Table(r)) = t.get_mut("resumen") {
        r.remove("programa");
    }
    if let Some(Value::Table(x)) = t.get_mut("excel") {
        x.remove("ruta");
        x.insert("remoto".into(), Value::Boolean(true));
    }
    toml::to_string(&t).map_err(|e| fallo(e.to_string()))
}

impl Raspberry {
    /// Copia base, reglas, configuración y accesos. No pisa nada: si allá ya hay una base, se
    /// detiene. Los relojes no se tocan.
    pub fn estrenar(&self, ruta_config: &Path, cfg: &Config) -> Resultado<()> {
        let leer = |r: &Path| std::fs::read_to_string(r).map_err(|e| Error::archivo(r, e));
        let mut config = config_para_la_raspberry(&leer(ruta_config)?)?;
        let reglas = leer(&cfg.ruta_reglas())?;
        let db = Db::abrir(&cfg.ruta_base_datos())?;
        // Con esta marca la laptop sabe que habla con su base y no con otra vacía.
        if db.meta_leer(BASE)?.is_none() {
            db.meta_escribir(BASE, &nuevo_id()?)?;
        }
        let (dir_config, dir_datos) = match &self.config {
            Some(c) => {
                let d = c.rsplit_once('/').map_or(".", |x| x.0).to_string();
                (d.clone(), d)
            }
            None => (
                "$HOME/.config/pendientes".to_string(),
                "$HOME/.local/share/pendientes".to_string(),
            ),
        };
        let base = format!("{dir_datos}/pendientes.db");
        if self.config.is_some() {
            // Las pruebas no usan la carpeta de siempre.
            config.push_str(&format!("\n[rutas]\nbase_datos = '{base}'\n"));
        }
        self.ssh(
            &format!("umask 077; mkdir -p \"{dir_config}\" \"{dir_datos}\"; test ! -e \"{base}\""),
            Vec::new(),
        )
        .map_err(|e| match e {
            Error::SinRaspberry => e,
            _ => Error::Raspberry("ya tiene una base de Pendientes; no la toqué".into()),
        })?;
        self.poner(&base, db.a_bytes()?)?;
        self.poner(&format!("{dir_config}/reglas.toml"), reglas.into_bytes())?;
        let correos: Vec<String> = db
            .cuentas_activas()?
            .into_iter()
            .map(|c| c.correo)
            .collect();
        self.mandar_accesos(&correos)?;
        // Al final: sin configuración el motor de allá todavía no trabaja.
        self.poner(&format!("{dir_config}/config.toml"), config.into_bytes())
    }

    /// Escribe un archivo que solo puede leer su dueño; un corte no lo deja a medias.
    fn poner(&self, ruta: &str, datos: Vec<u8>) -> Resultado<()> {
        self.ssh(
            &format!("umask 077; cat > \"{ruta}.nuevo\" && mv \"{ruta}.nuevo\" \"{ruta}\""),
            datos,
        )
        .map(|_| ())
    }
}
