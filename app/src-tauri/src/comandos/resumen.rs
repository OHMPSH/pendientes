//! Resumen de la mañana y la conexión con Claude que lo redacta.

use std::process::Command;
use std::sync::Mutex;
use std::thread::sleep;
use std::time::{Duration, Instant};

use pendientes_core::claude::Claude;
use pendientes_core::resumen_dia::{self, ResumenDia};
use pendientes_core::tiempo::{ahora, iso};
use tauri::{AppHandle, Manager, State};

use super::ajustes::motor;
use crate::estado::Estado;

const AJUSTE: &str = "resumen_claude";
/// Con una revisión más reciente que esto no se vuelve a pedir el correo.
const CORREO_RECIENTE: i64 = 120;
const ESPERA_CORREO: Duration = Duration::from_secs(40);
const ESPERA_CLAUDE: Duration = Duration::from_secs(90);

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
    st.con(|d| resumen_dia::guardado(&d.db, ahora()))
}

/// Revisa el correo, arma el resumen y lo guarda. Sin Claude, o si falla, sale de las reglas.
#[tauri::command]
pub async fn actualizar_resumen(app: AppHandle) -> Result<ResumenDia, String> {
    aparte(app, |st| {
        let Ok(_turno) = EN_CURSO.try_lock() else {
            return Err("El resumen ya se está haciendo.".into());
        };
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
            let datos = st.con(|d| resumen_dia::datos(&d.db, ahora()))?.to_string();
            Some(redactar(programa.as_deref(), &modelo, &datos))
        } else {
            None
        };
        st.con(|d| {
            let r = match redactado {
                Some(Ok(r)) => r,
                otro => ResumenDia {
                    nota: otro.and_then(Result::err),
                    ..resumen_dia::por_reglas(&d.db, ahora())?
                },
            };
            let r = resumen_dia::ligar(&d.db, r)?;
            let r = resumen_dia::con_pagos(&d.db, r, ahora())?;
            let r = resumen_dia::sin_postulaciones(&d.db, r)?;
            resumen_dia::guardar(&d.db, &r, ahora())?;
            Ok(r)
        })
    })
    .await
}

fn redactar(
    programa: Option<&std::path::Path>,
    modelo: &str,
    datos: &str,
) -> Result<ResumenDia, String> {
    let claude = Claude::buscar(programa).ok_or("No encontré Claude en esta computadora.")?;
    let texto = claude
        .preguntar(modelo, resumen_dia::INSTRUCCIONES, datos, ESPERA_CLAUDE)
        .map_err(|e| {
            if claude.con_sesion() {
                format!("{e}.")
            } else {
                "La sesión de Claude caducó. Conéctala de nuevo en Ajustes.".into()
            }
        })?;
    resumen_dia::interpretar(&texto, ahora())
        .ok_or_else(|| "Claude contestó algo que no se pudo leer.".into())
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

/// "conectado", "desconectado" o "no_instalado".
#[tauri::command]
pub async fn estado_claude(app: AppHandle) -> Result<&'static str, String> {
    aparte(app, |st| {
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
        let c = buscar(st)?.ok_or(
            "No encontré Claude en esta computadora. Instala Claude Code y vuelve a intentarlo.",
        )?;
        if !c.con_sesion() {
            inicio_de_sesion(&c)
                .status()
                .map_err(|e| format!("no se pudo abrir el inicio de sesión: {e}"))?;
            if !c.con_sesion() {
                return Err("No se terminó el inicio de sesión de Claude.".into());
            }
        }
        st.con(|d| d.db.fijar_ajuste(AJUSTE, "1"))
    })
    .await
}

/// Deja de mandar datos a Claude; la sesión de Claude no se toca.
#[tauri::command(async)]
pub fn desconectar_claude(st: State<'_, Estado>) -> Result<(), String> {
    st.con(|d| d.db.fijar_ajuste(AJUSTE, "0"))
}

/// El inicio de sesión va en su propia ventana de consola, por si pide pegar un código.
#[cfg(windows)]
fn inicio_de_sesion(c: &Claude) -> Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = Command::new("cmd");
    cmd.raw_arg(format!(
        "/c start \"Conectar Claude\" /wait \"{}\" auth login --claudeai",
        c.programa().display()
    ));
    cmd.creation_flags(0x0800_0000);
    cmd
}

#[cfg(not(windows))]
fn inicio_de_sesion(c: &Claude) -> Command {
    let mut cmd = Command::new(c.programa());
    cmd.args(["auth", "login", "--claudeai"]);
    cmd
}
