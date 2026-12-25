//! Datos que comparten los comandos: configuración, base y reglas, tras un `Mutex`.
//! rusqlite no es `Sync`, así que un solo candado basta y las consultas son breves.

use std::sync::Mutex;

use pendientes_core::config::{Config, carpeta_config};
use pendientes_core::db::Db;
use pendientes_core::reglas::MotorReglas;
use pendientes_core::{Error, Resultado, tiempo, trabajo};

/// Color de la cuenta principal (la del motor) en la lista de cuentas.
const COLOR_TRABAJO: &str = "#b7a6d9";

pub struct Datos {
    pub cfg: Config,
    pub db: Db,
    pub reglas: MotorReglas,
}

/// Estado de la app: los datos o el motivo por el que no se pudieron abrir.
pub struct Estado(Mutex<Result<Datos, String>>);

impl Estado {
    pub fn iniciar() -> Estado {
        Estado(Mutex::new(abrir().map_err(|e| e.to_string())))
    }

    /// Error de apertura, si lo hubo (para el aviso de Hoy).
    pub fn error(&self) -> Option<String> {
        self.0.lock().ok()?.as_ref().err().cloned()
    }

    /// Ejecuta `f` con los datos abiertos y convierte cualquier error en texto.
    pub fn con<T>(&self, f: impl FnOnce(&Datos) -> Resultado<T>) -> Result<T, String> {
        let guardia = self
            .0
            .lock()
            .map_err(|_| "la app tuvo un error interno; ciérrala y vuelve a abrirla".to_string())?;
        let datos = guardia.as_ref().map_err(Clone::clone)?;
        f(datos).map_err(|e| e.to_string())
    }
}

/// Abre config.toml, la base y las reglas, igual que lo hace el motor.
pub fn abrir() -> Resultado<Datos> {
    let cfg = Config::cargar(&carpeta_config().join("config.toml"))?;
    let ruta_reglas = cfg.ruta_reglas();
    let texto =
        std::fs::read_to_string(&ruta_reglas).map_err(|e| Error::archivo(&ruta_reglas, e))?;
    let reglas = MotorReglas::desde_toml(&texto)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    db.asegurar_cuenta("Trabajo", &cfg.google.correo, COLOR_TRABAJO)?;
    // Si el Excel no se puede leer ahora, la siguiente revisión lo hace.
    let _ = trabajo::completar_sueldos(&cfg, &db, tiempo::ahora());
    Ok(Datos { cfg, db, reglas })
}
