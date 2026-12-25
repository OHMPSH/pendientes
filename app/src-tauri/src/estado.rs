//! Datos que comparten los comandos: configuración, base y reglas, tras un `Mutex`.
//! rusqlite no es `Sync`, así que un solo candado basta y las consultas son breves.

use std::sync::{Arc, Mutex, MutexGuard};

use pendientes_core::config::{Config, carpeta_config};
use pendientes_core::db::Db;
use pendientes_core::reglas::MotorReglas;
use pendientes_core::{Error, Resultado, raspberry, tiempo, trabajo};

/// Color de la cuenta principal (la del motor) en la lista de cuentas.
const COLOR_TRABAJO: &str = "#b7a6d9";

struct Datos {
    cfg: Arc<Config>,
    db: Db,
    reglas: Arc<MotorReglas>,
}

/// Lo que ve cada comando. La base es la de esta computadora o, al cambiar algo con la Raspberry
/// configurada, una copia de trabajo.
pub struct Vista<'a> {
    pub cfg: &'a Config,
    pub db: &'a Db,
    pub reglas: &'a MotorReglas,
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

    /// Ejecuta `f` con los datos abiertos y convierte cualquier error en texto. Para leer, o para
    /// ajustes que son solo de esta computadora; lo demás se guarda con `cambiar`.
    pub fn con<T>(&self, f: impl FnOnce(&Vista) -> Resultado<T>) -> Result<T, String> {
        let guardia = self.abierto()?;
        let d = guardia.as_ref().map_err(Clone::clone)?;
        f(&Vista {
            cfg: &d.cfg,
            db: &d.db,
            reglas: &d.reglas,
        })
        .map_err(|e| e.to_string())
    }

    /// Guarda un cambio del usuario: en la Raspberry si está configurada y contesta, o aquí.
    /// `f` puede correr más de una vez, siempre sobre datos recién leídos.
    pub fn cambiar<T>(&self, mut f: impl FnMut(&Vista) -> Resultado<T>) -> Result<T, String> {
        let (cfg, reglas) = self.config()?;
        if cfg.raspberry.is_none() {
            return self.con(f);
        }
        // Sin el candado: mientras contesta la Raspberry, la app sigue leyendo.
        raspberry::con_base(&cfg, |db| {
            f(&Vista {
                cfg: &cfg,
                db,
                reglas: &reglas,
            })
        })
        .map_err(|e| e.to_string())
    }

    /// Configuración y reglas, para lo que tarda y no debe detener a los demás comandos.
    pub fn config(&self) -> Result<(Arc<Config>, Arc<MotorReglas>), String> {
        let guardia = self.abierto()?;
        let d = guardia.as_ref().map_err(Clone::clone)?;
        Ok((d.cfg.clone(), d.reglas.clone()))
    }

    fn abierto(&self) -> Result<MutexGuard<'_, Result<Datos, String>>, String> {
        self.0
            .lock()
            .map_err(|_| "la app tuvo un error interno; ciérrala y vuelve a abrirla".to_string())
    }
}

/// Abre config.toml, la base y las reglas, igual que lo hace el motor.
fn abrir() -> Resultado<Datos> {
    let cfg = Config::cargar(&carpeta_config().join("config.toml"))?;
    let ruta_reglas = cfg.ruta_reglas();
    let texto =
        std::fs::read_to_string(&ruta_reglas).map_err(|e| Error::archivo(&ruta_reglas, e))?;
    let reglas = MotorReglas::desde_toml(&texto)?;
    let db = Db::abrir(&cfg.ruta_base_datos())?;
    // Con la Raspberry, la base de aquí es su copia: solo cambia con lo que ella manda.
    if cfg.raspberry.is_none() {
        db.asegurar_cuenta("Trabajo", &cfg.google.correo, COLOR_TRABAJO)?;
        // Si el Excel no se puede leer ahora, la siguiente revisión lo hace.
        let _ = trabajo::completar_sueldos(&cfg, &db, tiempo::ahora());
    }
    Ok(Datos {
        cfg: Arc::new(cfg),
        db,
        reglas: Arc::new(reglas),
    })
}
