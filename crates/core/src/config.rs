//! Lectura de config.toml y rutas por defecto del sistema.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Resultado};
use crate::raspberry::Raspberry;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub google: ConfigGoogle,
    #[serde(default)]
    pub revision: ConfigRevision,
    pub excel: ConfigExcel,
    #[serde(default)]
    pub rutas: ConfigRutas,
    #[serde(default)]
    pub avisos: ConfigAvisos,
    #[serde(default)]
    pub enlaces: ConfigEnlaces,
    #[serde(default)]
    pub resumen: ConfigResumen,
    /// Solo en la laptop: dónde está la base principal. Sin esto, la base es la local.
    pub raspberry: Option<Raspberry>,
    /// Carpeta donde está config.toml (se llena al cargar).
    #[serde(skip)]
    pub carpeta: PathBuf,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigGoogle {
    pub client_id: String,
    pub client_secret: String,
    pub correo: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigRevision {
    #[serde(default = "dias_por_defecto")]
    pub dias_iniciales: u32,
}

impl Default for ConfigRevision {
    fn default() -> Self {
        ConfigRevision {
            dias_iniciales: dias_por_defecto(),
        }
    }
}

fn dias_por_defecto() -> u32 {
    90
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigExcel {
    /// Vacía si el Excel vive en otra computadora (`remoto`).
    #[serde(default)]
    pub ruta: PathBuf,
    /// El Excel está en la laptop: aquí no se abre y los cierres quedan en espera.
    #[serde(default)]
    pub remoto: bool,
    #[serde(default = "hoja_por_defecto")]
    pub hoja: String,
    #[serde(default = "respaldos_por_defecto")]
    pub respaldos: usize,
}

fn hoja_por_defecto() -> String {
    "Datos".into()
}

fn respaldos_por_defecto() -> usize {
    5
}

/// Avisos al celular con ntfy (opcional: sin tema no se envía nada).
#[derive(Debug, Clone, Deserialize)]
pub struct ConfigAvisos {
    pub ntfy_tema: Option<String>,
    #[serde(default = "ntfy_por_defecto")]
    pub ntfy_servidor: String,
    /// Cuánto del resumen del día se manda al celular (`motor resumen`).
    #[serde(default)]
    pub resumen: AvisoResumen,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AvisoResumen {
    /// Solo cuántas cosas hay: "Tienes 2 pendientes para hoy".
    #[default]
    Corto,
    /// También lo que se explica de cada correo, sin montos.
    Completo,
    No,
}

impl Default for ConfigAvisos {
    fn default() -> Self {
        ConfigAvisos {
            ntfy_tema: None,
            ntfy_servidor: ntfy_por_defecto(),
            resumen: AvisoResumen::default(),
        }
    }
}

fn ntfy_por_defecto() -> String {
    "https://ntfy.sh".into()
}

/// Con qué se abren los correos.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConfigEnlaces {
    /// Ruta del navegador; sin ella se usa el predeterminado.
    pub navegador: Option<PathBuf>,
}

/// Quién redacta el resumen de la mañana cuando Claude está conectado.
#[derive(Debug, Clone, Deserialize)]
pub struct ConfigResumen {
    /// Modelo de Claude; por defecto el más económico.
    #[serde(default = "modelo_por_defecto")]
    pub modelo: String,
    /// Ruta de claude; sin ella se busca.
    pub programa: Option<PathBuf>,
}

impl Default for ConfigResumen {
    fn default() -> Self {
        ConfigResumen {
            modelo: modelo_por_defecto(),
            programa: None,
        }
    }
}

fn modelo_por_defecto() -> String {
    "haiku".into()
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ConfigRutas {
    pub base_datos: Option<PathBuf>,
    pub reglas: Option<PathBuf>,
    pub respaldos: Option<PathBuf>,
}

impl Config {
    /// Lee y valida config.toml.
    pub fn cargar(ruta: &Path) -> Resultado<Config> {
        let texto = std::fs::read_to_string(ruta).map_err(|e| Error::archivo(ruta, e))?;
        let carpeta = ruta.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut cfg = Config::desde_toml(&texto, &carpeta).map_err(|e| match e {
            Error::Config { detalle, .. } => Error::Config {
                ruta: ruta.into(),
                detalle,
            },
            otro => otro,
        })?;
        // La app de prueba nunca toca la base de verdad: solo una de prueba con su propia ruta.
        if carpeta_de_prueba().is_some() {
            cfg.raspberry = cfg.raspberry.filter(|r| r.config.is_some());
        }
        Ok(cfg)
    }

    /// Interpreta el texto de config.toml; `carpeta` es donde se buscan reglas.toml por defecto.
    pub fn desde_toml(texto: &str, carpeta: &Path) -> Resultado<Config> {
        let mut cfg: Config = toml::from_str(texto).map_err(|e| Error::Config {
            ruta: carpeta.into(),
            detalle: e.to_string(),
        })?;
        if !cfg.excel.remoto && cfg.excel.ruta.as_os_str().is_empty() {
            return Err(Error::Config {
                ruta: carpeta.into(),
                detalle: "falta la ruta del Excel en [excel]".into(),
            });
        }
        cfg.carpeta = carpeta.to_path_buf();
        Ok(cfg)
    }

    /// Base de datos: la indicada o %LOCALAPPDATA%\Pendientes\pendientes.db.
    pub fn ruta_base_datos(&self) -> PathBuf {
        self.rutas
            .base_datos
            .clone()
            .unwrap_or_else(|| carpeta_datos().join("pendientes.db"))
    }

    /// reglas.toml: la indicada o junto a config.toml.
    pub fn ruta_reglas(&self) -> PathBuf {
        self.rutas
            .reglas
            .clone()
            .unwrap_or_else(|| self.carpeta.join("reglas.toml"))
    }

    /// Carpeta de respaldos del Excel.
    pub fn ruta_respaldos(&self) -> PathBuf {
        self.rutas
            .respaldos
            .clone()
            .unwrap_or_else(|| carpeta_datos().join("respaldos"))
    }
}

/// Carpeta única de la app de prueba (`probar.ps1`): configuración, base y Excel copiados,
/// para probar sin tocar los datos de verdad.
pub fn carpeta_de_prueba() -> Option<PathBuf> {
    std::env::var_os("PENDIENTES_PRUEBA")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// %APPDATA%\Pendientes (Windows) o ~/.config/pendientes (Linux).
pub fn carpeta_config() -> PathBuf {
    if let Some(prueba) = carpeta_de_prueba() {
        return prueba;
    }
    directories::ProjectDirs::from("", "", "Pendientes")
        .map(|d| sin_subcarpeta(d.config_dir()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// %LOCALAPPDATA%\Pendientes (Windows) o ~/.local/share/pendientes (Linux).
pub fn carpeta_datos() -> PathBuf {
    if let Some(prueba) = carpeta_de_prueba() {
        return prueba;
    }
    directories::ProjectDirs::from("", "", "Pendientes")
        .map(|d| sin_subcarpeta(d.data_local_dir()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// En Windows `directories` agrega `\config` o `\data` al final; se quita para que
/// todo quede directamente en `...\Pendientes`, como dice la documentación.
fn sin_subcarpeta(ruta: &Path) -> PathBuf {
    if cfg!(windows) {
        ruta.parent().unwrap_or(ruta).to_path_buf()
    } else {
        ruta.to_path_buf()
    }
}

#[cfg(all(test, windows))]
mod pruebas {
    #[test]
    fn carpetas_terminan_en_pendientes() {
        assert!(super::carpeta_config().ends_with("Pendientes"));
        assert!(super::carpeta_datos().ends_with("Pendientes"));
    }
}
