//! Ajustes, "Revisar ahora" y "Abrir Excel".

use std::process::Command;

use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use pendientes_core::config::carpeta_de_prueba;
use pendientes_core::{horario, raspberry, secretos, tiempo};

use crate::dto::{Ajustes, Cuenta};
use crate::estado::Estado;
use crate::programada::Despertador;

/// Hora del resumen si nunca se ha cambiado.
pub const HORA_POR_DEFECTO: &str = "07:30";

/// "HH:MM" con hora 0–23 y minutos 0–59.
pub fn hora_valida(h: &str) -> bool {
    let mut partes = h.split(':');
    let (Some(hh), Some(mm), None) = (partes.next(), partes.next(), partes.next()) else {
        return false;
    };
    hh.len() == 2
        && mm.len() == 2
        && hh.parse::<u8>().is_ok_and(|x| x < 24)
        && mm.parse::<u8>().is_ok_and(|x| x < 60)
}

#[tauri::command(async)]
pub fn ajustes(app: AppHandle, st: State<'_, Estado>) -> Result<Ajustes, String> {
    // El arranque se lee de Windows, que es lo que manda; el ajuste guardado es respaldo.
    let arranque = app.autolaunch().is_enabled().ok();
    st.con(|d| {
        Ok(Ajustes {
            hora_resumen: d
                .db
                .ajuste("hora_resumen")?
                .unwrap_or_else(|| HORA_POR_DEFECTO.into()),
            horas_resumen: horario::horas(d.db)?,
            cuentas: d
                .db
                .cuentas_activas()?
                .into_iter()
                .map(|c| {
                    // Hay token y Google no lo ha rechazado en la última revisión.
                    let sesion = secretos::leer_token(&c.correo).is_ok()
                        && !d.db.sin_sesion(&c.correo).unwrap_or(false);
                    Cuenta::de(c, &d.cfg.google.correo, sesion)
                })
                .collect(),
            ruta_excel: d.cfg.excel.ruta.to_string_lossy().into_owned(),
            ntfy_tema: d.cfg.avisos.ntfy_tema.clone(),
            arranque_windows: match arranque {
                Some(activo) => activo,
                None => d.db.ajuste("arranque")?.as_deref() == Some("1"),
            },
        })
    })
}

/// Guarda la hora del resumen y el arranque con Windows. El tema de ntfy y la ruta del
/// Excel viven en config.toml y no se cambian desde aquí.
#[tauri::command(async)]
pub fn guardar_ajustes(
    app: AppHandle,
    st: State<'_, Estado>,
    despertador: State<'_, Despertador>,
    a: Ajustes,
) -> Result<(), String> {
    if !hora_valida(&a.hora_resumen) {
        return Err(format!(
            "«{}» no es una hora válida (HH:MM)",
            a.hora_resumen
        ));
    }
    if let Some(mala) = a.horas_resumen.iter().find(|h| !horario::valida(h)) {
        return Err(format!(
            "«{mala}» no sirve para el resumen: va de 07:00 a 23:00, en punto o y media"
        ));
    }
    // Arranque con Windows: el plugin escribe o borra la entrada de inicio del usuario.
    // Solo se toca si cambia: borrar una entrada que no existe da error en Windows.
    let inicio = app.autolaunch();
    if carpeta_de_prueba().is_none() && inicio.is_enabled().unwrap_or(false) != a.arranque_windows {
        let cambio = if a.arranque_windows {
            inicio.enable()
        } else {
            inicio.disable()
        };
        cambio.map_err(|e| format!("no se pudo cambiar el arranque con Windows: {e}"))?;
    }
    // El arranque es de esta computadora; las horas se comparten.
    st.con(|d| {
        d.db.fijar_ajuste("arranque", if a.arranque_windows { "1" } else { "0" })
    })?;
    st.cambiar(|d| {
        d.db.fijar_ajuste("hora_resumen", &a.hora_resumen)?;
        horario::fijar(d.db, &a.horas_resumen, tiempo::ahora())
    })?;
    // El hilo de la apertura programada recalcula con la hora nueva.
    despertador.avisar();
    Ok(())
}

/// Las sesiones de Google se comparten con la app instalada: la de prueba no las cambia.
fn sin_tocar_sesiones() -> Result<(), String> {
    match carpeta_de_prueba() {
        Some(_) => Err("En la app de prueba no se conectan ni se quitan cuentas.".into()),
        None => Ok(()),
    }
}

/// `motor.exe <arg>` junto a la app, sin ventana de consola.
pub(super) fn motor(arg: &str) -> Result<Command, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let motor = exe.with_file_name(if cfg!(windows) { "motor.exe" } else { "motor" });
    if !motor.exists() {
        return Err("No encontré motor.exe junto a la app.".into());
    }
    let mut cmd = Command::new(&motor);
    cmd.arg(arg);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: sin consola parpadeando.
        cmd.creation_flags(0x0800_0000);
    }
    Ok(cmd)
}

/// Lanza `motor.exe revisar-ahora` sin esperar a que termine.
#[tauri::command(async)]
pub fn revisar_ahora() -> Result<(), String> {
    motor("revisar-ahora")?
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("no se pudo iniciar el motor: {e}"))
}

/// Corre `motor login` (abre el navegador) y espera a que termine. El motor se rinde solo
/// a los 5 minutos si no terminas; la espera va en un hilo aparte para no bloquear la app.
#[tauri::command]
pub async fn conectar_cuenta() -> Result<(), String> {
    sin_tocar_sesiones()?;
    let mut cmd = motor("login")?;
    let estado = tauri::async_runtime::spawn_blocking(move || cmd.status())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("no se pudo iniciar el motor: {e}"))?;
    if estado.success() {
        Ok(())
    } else {
        Err("No se conectó la cuenta. Si Google rechazó el acceso, revisa que la cuenta esté en los usuarios de prueba.".into())
    }
}

/// Borra la sesión de una cuenta personal y deja de revisarla; sus correos se quedan.
#[tauri::command(async)]
pub fn quitar_cuenta(st: State<'_, Estado>, correo: String) -> Result<(), String> {
    sin_tocar_sesiones()?;
    let trabajo = st.con(|d| Ok(d.cfg.google.correo.clone()))?;
    if correo.eq_ignore_ascii_case(&trabajo) {
        return Err("La cuenta de trabajo se quita con motor logout.".into());
    }
    secretos::borrar_token(&correo).map_err(|e| e.to_string())?;
    st.cambiar(|d| d.db.quitar_cuenta(&correo))?;
    if st.config()?.0.raspberry.is_some() {
        // La Raspberry se entera ahora o en la siguiente conexión.
        st.con(|d| raspberry::accesos_por_mandar(d.db))?;
        super::raspberry::sincronizar()?;
    }
    Ok(())
}

/// Lugar de la cuenta en el navegador, para abrir sus correos sin elegirla cada vez.
#[tauri::command(async)]
pub fn posicion_gmail(
    st: State<'_, Estado>,
    correo: String,
    posicion: Option<i64>,
) -> Result<(), String> {
    st.cambiar(|d| d.db.fijar_posicion_gmail(&correo, posicion))
}

#[tauri::command(async)]
pub fn abrir_excel(app: AppHandle, st: State<'_, Estado>) -> Result<(), String> {
    let ruta = st.con(|d| Ok(d.cfg.excel.ruta.clone()))?;
    if !ruta.exists() {
        return Err(format!("No encontré el Excel en {}", ruta.display()));
    }
    app.opener()
        .open_path(ruta.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::hora_valida;

    #[test]
    fn valida_horas() {
        assert!(hora_valida("07:30"));
        assert!(hora_valida("23:59"));
        assert!(!hora_valida("24:00"));
        assert!(!hora_valida("7:30"));
        assert!(!hora_valida("07:60"));
        assert!(!hora_valida("07:30:00"));
        assert!(!hora_valida(""));
    }
}
