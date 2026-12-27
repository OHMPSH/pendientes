//! Órdenes por SSH: primero a la dirección de casa y, si no contesta, a la de fuera.

use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::Raspberry;
use crate::error::{Error, Resultado};

/// Códigos de salida que significan «ahí no hay motor»: `ssh` no se conectó (255), o la
/// Raspberry contesta pero ya no tiene el programa (126 y 127).
const SIN_MOTOR: [i32; 3] = [255, 126, 127];
/// En casa contesta en milésimas; fuera, esto es lo que se pierde antes de probar la otra.
const ESPERA_CASA: Duration = Duration::from_millis(1_500);
/// `ssh` se rindió antes de entrar, así que la orden no llegó a correr. Una conexión que se corta
/// después no está aquí: repetirla podría hacer dos veces lo mismo.
const NO_ENTRO: [&str; 8] = [
    "Host key verification failed",
    "REMOTE HOST IDENTIFICATION HAS CHANGED",
    "Permission denied",
    "Could not resolve hostname",
    "Connection refused",
    "Connection timed out",
    "No route to host",
    "banner exchange",
];
/// La última vez contestó en la dirección de fuera.
static FUERA: AtomicBool = AtomicBool::new(false);

pub(super) fn equipo(destino: &str) -> &str {
    destino.rsplit('@').next().unwrap_or_default()
}

/// ¿Hay algo que atienda SSH en esa dirección? Que sea la Raspberry lo comprueba `ssh`.
fn contesta(equipo: &str) -> bool {
    (equipo, 22)
        .to_socket_addrs()
        .is_ok_and(|mut d| d.any(|d| TcpStream::connect_timeout(&d, ESPERA_CASA).is_ok()))
}

fn no_entro(s: &Output) -> bool {
    let texto = String::from_utf8_lossy(&s.stderr);
    s.status.code() == Some(255) && NO_ENTRO.iter().any(|m| texto.contains(m))
}

impl Raspberry {
    /// Corre una orden en la Raspberry y devuelve lo que escribió.
    pub(super) fn ssh(&self, orden: &str, entrada: Vec<u8>) -> Resultado<Vec<u8>> {
        let Some(fuera) = &self.fuera else {
            return leer(self.intento(&self.destino, orden, entrada)?);
        };
        if contesta(equipo(&self.destino)) {
            let salida = self.intento(&self.destino, orden, entrada.clone())?;
            // En otra red, la misma IP puede ser de otro equipo: su clave no coincide.
            if !no_entro(&salida) {
                FUERA.store(false, Ordering::Relaxed);
                return leer(salida);
            }
        }
        let salida = self.intento(fuera, orden, entrada)?;
        FUERA.store(true, Ordering::Relaxed);
        leer(salida)
    }

    /// ¿La laptop está en la misma red que ella? Lo pregunta en ese momento.
    pub(super) fn en_casa(&self) -> bool {
        self.ssh("true", Vec::new()).is_err() || !FUERA.load(Ordering::Relaxed)
    }

    fn intento(&self, destino: &str, orden: &str, entrada: Vec<u8>) -> Resultado<Output> {
        let mut c = Command::new("ssh");
        c.args(["-T", "-C", "-o", "BatchMode=yes", "-o", "ConnectTimeout=5"]);
        c.args(["-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=3"]);
        if destino != self.destino {
            // Tiene que presentar la misma clave de equipo que en casa.
            let alias = format!("HostKeyAlias={}", equipo(&self.destino));
            c.args(["-o", &alias, "-o", "StrictHostKeyChecking=yes"]);
        }
        if let Some(clave) = &self.clave {
            c.arg("-i").arg(clave);
        }
        c.args(["--", destino, orden])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: sin consola parpadeando.
            c.creation_flags(0x0800_0000);
        }
        let mut hijo = c
            .spawn()
            .map_err(|e| Error::Raspberry(format!("no se pudo usar ssh: {e}")))?;
        let dentro = hijo.stdin.take();
        // Escribir va en otro hilo: así ninguna tubería llena detiene a la otra.
        let escribe = std::thread::spawn(move || dentro.map(|mut d| d.write_all(&entrada)));
        let salida = hijo.wait_with_output()?;
        let _ = escribe.join();
        Ok(salida)
    }
}

fn leer(salida: Output) -> Resultado<Vec<u8>> {
    if salida.status.success() {
        return Ok(salida.stdout);
    }
    if salida.status.code().is_some_and(|c| SIN_MOTOR.contains(&c)) {
        return Err(Error::SinRaspberry);
    }
    let texto = String::from_utf8_lossy(&salida.stderr);
    Err(Error::Raspberry(
        texto.trim().lines().last().unwrap_or("falló").to_string(),
    ))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Con una Raspberry de verdad: `PRUEBA_SSH="casa|fuera|clave" cargo test -- --ignored rutas`.
    #[test]
    #[ignore = "necesita una Raspberry"]
    fn rutas() {
        let v = std::env::var("PRUEBA_SSH").unwrap();
        let p: Vec<&str> = v.split('|').collect();
        let r = Raspberry {
            destino: p[0].into(),
            fuera: Some(p[1].into()),
            clave: Some(p[2].into()),
            config: None,
            dashboard: None,
            dashboard_fuera: Some("https://fuera.ejemplo".into()),
        };
        let antes = std::time::Instant::now();
        let s = r.ssh("cat", b"hola".to_vec());
        println!(
            "{:?} fuera={} en {} ms, dashboard {}",
            s.map(|s| String::from_utf8_lossy(&s).into_owned()),
            FUERA.load(Ordering::Relaxed),
            antes.elapsed().as_millis(),
            r.dashboard()
        );
    }
}
