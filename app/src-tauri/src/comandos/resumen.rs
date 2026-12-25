//! Resumen de la mañana y la conexión con Claude que lo redacta.

use std::process::Command;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

use pendientes_core::Error;
use pendientes_core::claude::Claude;
use pendientes_core::raspberry::{self, Raspberry};
use pendientes_core::redactar::{self, AJUSTE};
use pendientes_core::resumen_dia::{self, ResumenDia};
use pendientes_core::tiempo::{ahora, iso};
use tauri::{AppHandle, Manager, State};

use super::ajustes::motor;
use crate::estado::Estado;

/// Con una revisión más reciente que esto no se vuelve a pedir el correo.
const CORREO_RECIENTE: i64 = 120;
const ESPERA_CORREO: Duration = Duration::from_secs(40);

/// Uno a la vez: dos clics no gastan dos veces.
static EN_CURSO: Mutex<()> = Mutex::new(());

/// Corre algo tardado fuera de los hilos de la interfaz.
async fn aparte<T: Send + 'static>(
    app: AppHandle,
    f: impl FnOnce(&Estado) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || f(&app.state::<Estado>()))
        .await
        .map_err(|e| e.to_string())?
}

/// El de hoy, si ya se hizo.
#[tauri::command(async)]
pub fn resumen_dia(st: State<'_, Estado>) -> Result<Option<ResumenDia>, String> {
    st.con(|d| resumen_dia::guardado(d.db, ahora()))
}

/// Revisa el correo, arma el resumen y lo guarda. Sin Claude, o si falla, sale de las reglas.
#[tauri::command]
pub async fn actualizar_resumen(app: AppHandle) -> Result<ResumenDia, String> {
    aparte(app, |st| {
        let Ok(_turno) = EN_CURSO.try_lock() else {
            return Err("El resumen ya se está haciendo.".into());
        };
        if en_la_raspberry(st)? {
            return st
                .con(|d| resumen_dia::guardado(d.db, ahora()))?
                .ok_or_else(|| "La Raspberry no terminó el resumen.".into());
        }
        traer_correo(st)?;
        // La base se suelta mientras Claude escribe: la app sigue respondiendo.
        let (activo, modelo, programa) = st.con(|d| {
            Ok((
                d.db.ajuste(AJUSTE)?.as_deref() == Some("1"),
                d.cfg.resumen.modelo.clone(),
                d.cfg.resumen.programa.clone(),
            ))
        })?;
        let redactado = if activo {
            let datos = st.con(|d| resumen_dia::datos(d.db, ahora()))?.to_string();
            Some(redactar::con_claude(programa.as_deref(), &modelo, &datos))
        } else {
            None
        };
        st.con(|d| redactar::terminar(d.db, redactado, ahora()))
    })
    .await
}

/// La Raspberry revisa el correo, rehace el resumen y manda su base. Devuelve false si lo tiene
/// que hacer esta computadora.
fn en_la_raspberry(st: &Estado) -> Result<bool, String> {
    let (cfg, _) = st.config()?;
    let Some(r) = &cfg.raspberry else {
        return Ok(false);
    };
    if st.con(|d| raspberry::trabaja_sola(d.db))? {
        return Ok(false);
    }
    match r.servicio("redactar") {
        Ok(()) => {}
        Err(Error::SinRaspberry) if st.con(|d| raspberry::automatico(d.db))? => {
            st.con(|d| raspberry::empezar_sola(d.db))?;
            return Ok(false);
        }
        Err(e) => return Err(e.to_string()),
    }
    motor("sincronizar")?.status().map_err(|e| e.to_string())?;
    Ok(true)
}

/// Pide una revisión y espera a que termine, si la última ya no es reciente. Sin red o sin
/// motor el resumen se hace con lo que ya hay.
fn traer_correo(st: &Estado) -> Result<(), String> {
    let ultima = || st.con(|d| d.db.ultima_ejecucion());
    let antes = ultima()?.map(|e| e.0).unwrap_or_default();
    if antes >= iso(ahora() - CORREO_RECIENTE) {
        return Ok(());
    }
    let Ok(mut hijo) = motor("run").and_then(|mut c| c.spawn().map_err(|e| e.to_string())) else {
        return Ok(());
    };
    let inicio = Instant::now();
    while inicio.elapsed() < ESPERA_CORREO {
        // El proceso puede seguir vivo un rato por las notificaciones: basta con que la
        // revisión haya terminado.
        let lista = ultima()?.is_some_and(|(i, estado, _)| i > antes && estado != "en_curso");
        if lista || hijo.try_wait().map_or(true, |x| x.is_some()) {
            break;
        }
        sleep(Duration::from_millis(400));
    }
    Ok(())
}

fn buscar(st: &Estado) -> Result<Option<Claude>, String> {
    st.con(|d| Ok(Claude::buscar(d.cfg.resumen.programa.as_deref())))
}

/// La Raspberry, si es ella la que redacta el resumen ahora.
fn raspberry_activa(st: &Estado) -> Result<Option<Raspberry>, String> {
    st.con(|d| {
        Ok(if raspberry::trabaja_sola(d.db)? {
            None
        } else {
            d.cfg.raspberry.clone()
        })
    })
}

/// "conectado", "desconectado" o "no_instalado".
#[tauri::command]
pub async fn estado_claude(app: AppHandle) -> Result<&'static str, String> {
    aparte(app, |st| {
        if let Some(r) = raspberry_activa(st)? {
            let activo = st.con(|d| Ok(d.db.ajuste(AJUSTE)?.as_deref() == Some("1")))?;
            match r.claude() {
                Ok(None) => return Ok("no_instalado"),
                Ok(Some(true)) if activo => return Ok("conectado"),
                Ok(Some(_)) => return Ok("desconectado"),
                // Sin conexión, el resumen lo haría esta computadora.
                Err(Error::SinRaspberry) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        let Some(c) = buscar(st)? else {
            return Ok("no_instalado");
        };
        let activo = st.con(|d| Ok(d.db.ajuste(AJUSTE)?.as_deref() == Some("1")))?;
        Ok(if activo && c.con_sesion() {
            "conectado"
        } else {
            "desconectado"
        })
    })
    .await
}

/// Abre el inicio de sesión de Claude, si hace falta, y activa el resumen con Claude.
#[tauri::command]
pub async fn conectar_claude(app: AppHandle) -> Result<(), String> {
    aparte(app, |st| {
        if let Some(r) = raspberry_activa(st)? {
            let sesion = || r.claude().map_err(|e| e.to_string());
            if sesion()? == Some(false) {
                en_consola(&r.sesion_de_claude())
                    .status()
                    .map_err(|e| format!("no se pudo abrir el inicio de sesión: {e}"))?;
            }
            if sesion()? != Some(true) {
                return Err("No se terminó el inicio de sesión de Claude en la Raspberry.".into());
            }
            return st.cambiar(|d| d.db.fijar_ajuste(AJUSTE, "1"));
        }
        let c = buscar(st)?.ok_or(
            "No encontré Claude en esta computadora. Instala Claude Code y vuelve a intentarlo.",
        )?;
        if !c.con_sesion() {
            let programa = c.programa().display();
            en_consola(&format!("\"{programa}\" auth login --claudeai"))
                .status()
                .map_err(|e| format!("no se pudo abrir el inicio de sesión: {e}"))?;
            if !c.con_sesion() {
                return Err("No se terminó el inicio de sesión de Claude.".into());
            }
        }
        st.cambiar(|d| d.db.fijar_ajuste(AJUSTE, "1"))
    })
    .await
}

/// Deja de mandar datos a Claude; la sesión de Claude no se toca.
#[tauri::command(async)]
pub fn desconectar_claude(st: State<'_, Estado>) -> Result<(), String> {
    st.cambiar(|d| d.db.fijar_ajuste(AJUSTE, "0"))
}

/// El inicio de sesión va en su propia ventana de consola, por si pide pegar un código.
#[cfg(windows)]
fn en_consola(orden: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd");
    cmd.raw_arg(format!("/c start \"Conectar Claude\" /wait {orden}"));
    cmd.creation_flags(0x0800_0000);
    cmd
}

#[cfg(not(windows))]
fn en_consola(orden: &str) -> Command {
    let mut cmd = Command::new("sh");
    cmd.args(["-c", orden]);
    cmd
}
