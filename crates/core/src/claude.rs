//! Claude por línea de comandos (`claude -p`), con el plan del propio usuario.
//!
//! Corre sin herramientas, sin servidores MCP y sin la configuración del usuario: solo recibe
//! texto y devuelve texto. Nunca usa una clave de API, para que no haya cobros aparte.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::error::{Error, Resultado};

/// Lo que haría que Claude cobrara por API o usara otro servicio.
const VARIABLES_FUERA: [&str; 6] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "CLAUDE_CODE_USE_FOUNDRY",
];

pub struct Claude {
    programa: PathBuf,
}

fn fallo(texto: &str) -> Error {
    Error::Claude(texto.into())
}

impl Claude {
    /// El de config.toml, el instalado en la carpeta del usuario o el que trae la app de Claude.
    pub fn buscar(indicado: Option<&Path>) -> Option<Claude> {
        let nombre = if cfg!(windows) {
            "claude.exe"
        } else {
            "claude"
        };
        let propio = directories::BaseDirs::new()
            .map(|b| b.home_dir().join(".local").join("bin").join(nombre));
        indicado
            .map(Path::to_path_buf)
            .into_iter()
            .chain(propio)
            .find(|r| r.is_file())
            .or_else(de_la_app)
            .map(|programa| Claude { programa })
    }

    pub fn programa(&self) -> &Path {
        &self.programa
    }

    fn comando(&self) -> Command {
        let mut c = Command::new(&self.programa);
        for v in VARIABLES_FUERA {
            c.env_remove(v);
        }
        // Fuera de cualquier proyecto, para que no lea archivos de instrucciones.
        c.current_dir(std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: sin consola parpadeando.
            c.creation_flags(0x0800_0000);
        }
        c
    }

    /// Hay sesión iniciada con un plan de Claude.
    pub fn con_sesion(&self) -> bool {
        let mut c = self.comando();
        c.args(["auth", "status"]);
        correr(c, "", Duration::from_secs(20))
            .ok()
            .and_then(|(_, t)| serde_json::from_str::<serde_json::Value>(&t).ok())
            .is_some_and(|v| v["loggedIn"] == true)
    }

    /// Una pregunta y su respuesta, sin herramientas ni sesión guardada.
    pub fn preguntar(
        &self,
        modelo: &str,
        instrucciones: &str,
        texto: &str,
        limite: Duration,
    ) -> Resultado<String> {
        let mut c = self.comando();
        c.args(["-p", "--model", modelo, "--system-prompt", instrucciones])
            .args(["--tools", "", "--strict-mcp-config"])
            .args(["--setting-sources", "", "--disable-slash-commands"])
            .args(["--no-session-persistence", "--output-format", "text"]);
        let (bien, salida) = correr(c, texto, limite)?;
        if !bien || salida.trim().is_empty() {
            return Err(fallo("Claude no contestó"));
        }
        Ok(salida)
    }
}

/// Corre un programa con `entrada` y lo termina si pasa del límite.
fn correr(mut c: Command, entrada: &str, limite: Duration) -> Resultado<(bool, String)> {
    let mut hijo = c.spawn()?;
    // Escribir y leer van en hilos: así ninguna de las dos tuberías llena detiene a la otra.
    let mut dentro = hijo.stdin.take().ok_or_else(|| fallo("sin entrada"))?;
    let entrada = entrada.to_owned();
    std::thread::spawn(move || {
        // Si el programa terminó antes de leer todo, su salida ya lo dirá.
        let _ = dentro.write_all(entrada.as_bytes());
    });
    let mut fuera = hijo.stdout.take().ok_or_else(|| fallo("sin salida"))?;
    let lector = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = fuera.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let inicio = Instant::now();
    let estado = loop {
        if let Some(e) = hijo.try_wait()? {
            break e;
        }
        if inicio.elapsed() > limite {
            let _ = hijo.kill();
            let _ = hijo.wait();
            return Err(fallo("Claude tardó demasiado"));
        }
        std::thread::sleep(Duration::from_millis(150));
    };
    let salida = lector.join().map_err(|_| fallo("no se pudo leer"))?;
    Ok((estado.success(), salida))
}

/// La copia más reciente que trae la app de escritorio de Claude.
#[cfg(windows)]
fn de_la_app() -> Option<PathBuf> {
    let base = directories::BaseDirs::new()?
        .data_local_dir()
        .join("Claude-Data");
    let carpetas = |r: PathBuf| {
        std::fs::read_dir(r)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
    };
    carpetas(base)
        .flat_map(|perfil| carpetas(perfil.join("claude-code")))
        .flat_map(carpetas)
        .map(|c| c.join("claude.exe"))
        .filter(|r| r.is_file())
        .max_by_key(|r| r.metadata().and_then(|m| m.modified()).ok())
}

#[cfg(not(windows))]
fn de_la_app() -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn consola(orden: &str) -> Command {
        let mut c = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.args(["/c", orden]);
            c
        } else {
            let mut c = Command::new("sh");
            c.args(["-c", orden]);
            c
        };
        c.stdin(Stdio::piped()).stdout(Stdio::piped());
        c
    }

    #[test]
    fn devuelve_lo_que_escribe_el_programa() {
        let (bien, t) = correr(consola("echo hola"), "", Duration::from_secs(10)).unwrap();
        assert!(bien);
        assert_eq!(t.trim(), "hola");
    }

    #[test]
    fn termina_al_pasar_del_limite() {
        let orden = if cfg!(windows) {
            "ping -n 6 127.0.0.1"
        } else {
            "sleep 5"
        };
        let inicio = Instant::now();
        assert!(correr(consola(orden), "", Duration::from_millis(300)).is_err());
        assert!(inicio.elapsed() < Duration::from_secs(4));
    }
}
