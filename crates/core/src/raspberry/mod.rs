//! La laptop con la base principal en la Raspberry. Se hablan por SSH: no hay otro puerto ni un
//! servidor encendido. La laptop lee de una copia local; un cambio se prueba en ella, se manda y
//! vuelve la base completa (pesa menos de 1 MB). Sin conexión, la laptop trabaja sola: `sola.rs`.

pub mod estreno;
pub mod fallas;
pub mod monitoreo;
pub mod sola;

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::config::Config;
use crate::corrida::{ResumenCorrida, escribir_cambios_en_espera};
use crate::db::{Cambio, Db};
use crate::error::{Error, Resultado};
use crate::excel::leer_hoja;
use crate::secretos;

pub use sola::{
    accesos_por_mandar, automatico, con_base, empezar_sola, fijar_automatico, revisar, sin_juntar,
    trabaja_sola, visto_sin_juntar,
};

/// Veces que se rehace un cambio si la Raspberry tenía algo más nuevo.
const INTENTOS: usize = 4;
const APLICADO: u8 = b'L';
const VIEJO: u8 = b'V';
/// Tamaño y fecha del Excel que ya se mandó.
const EXCEL_VISTO: &str = "excel_visto";
/// Identificador del último cambio que llegó de la laptop, para no aplicar dos veces uno cuya
/// respuesta se perdió.
pub const ULTIMO: &str = "ultimo_cambio";
/// Marca de la base que se pasó a la Raspberry.
const BASE: &str = "base_principal";
/// Códigos de salida que significan «ahí no hay motor»: `ssh` no se conectó (255), o la
/// Raspberry contesta pero ya no tiene el programa (126 y 127).
const SIN_MOTOR: [i32; 3] = [255, 126, 127];

/// `[raspberry]` en config.toml.
#[derive(Debug, Clone, Deserialize)]
pub struct Raspberry {
    /// "usuario@dirección".
    pub destino: String,
    /// Clave privada de SSH; sin ella, la predeterminada.
    pub clave: Option<PathBuf>,
    /// config.toml de la Raspberry, si no es el de siempre (pruebas).
    pub config: Option<String>,
    /// Dirección de su dashboard web, si no es https:// y la misma de `destino`.
    pub dashboard: Option<String>,
}

impl Raspberry {
    pub fn dashboard(&self) -> String {
        match &self.dashboard {
            Some(d) if d.starts_with("http://") || d.starts_with("https://") => d.clone(),
            _ => {
                let equipo = self.destino.rsplit('@').next().unwrap_or_default();
                format!("https://{equipo}")
            }
        }
    }

    /// Corre una orden en la Raspberry y devuelve lo que escribió.
    fn ssh(&self, orden: &str, entrada: Vec<u8>) -> Resultado<Vec<u8>> {
        let mut c = Command::new("ssh");
        c.args(["-T", "-C", "-o", "BatchMode=yes", "-o", "ConnectTimeout=5"]);
        c.args(["-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=3"]);
        if let Some(clave) = &self.clave {
            c.arg("-i").arg(clave);
        }
        c.args(["--", &self.destino, orden])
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

    fn motor(&self, comando: &str) -> String {
        match &self.config {
            Some(ruta) => format!("/usr/local/bin/motor {comando} --config '{ruta}'"),
            None => format!("/usr/local/bin/motor {comando}"),
        }
    }

    fn enviar(&self, cambios: &[Cambio]) -> Resultado<Vec<u8>> {
        let json = serde_json::to_vec(cambios).map_err(|e| Error::Raspberry(e.to_string()))?;
        self.ssh(&self.motor("intercambiar"), json)
    }

    fn traer(&self, db: &mut Db) -> Resultado<()> {
        recibir(db, &self.enviar(&[])?).map(|_| ())
    }

    /// Corre ahora un servicio de la Raspberry (`run` o `redactar`) y espera a que termine.
    pub fn servicio(&self, cual: &str) -> Resultado<()> {
        let orden = match &self.config {
            // Base de prueba: sin systemd ni los accesos de verdad.
            Some(_) => self.motor(cual),
            None => format!("sudo -n systemctl start pendientes@{cual}.service"),
        };
        self.ssh(&orden, Vec::new()).map(|_| ())
    }

    /// Órdenes de los teléfonos vinculados (`vincular-telefono`, `telefonos`...).
    pub fn telefono(&self, orden: &str) -> Resultado<String> {
        let r = self.ssh(&self.motor(orden), Vec::new())?;
        Ok(String::from_utf8_lossy(&r).into_owned())
    }

    /// Manda los accesos de Google de esas cuentas. Viajan por SSH y se cifran al llegar; nunca
    /// quedan escritos en claro.
    fn mandar_accesos(&self, cuentas: &[String]) -> Resultado<()> {
        if self.config.is_some() {
            return Ok(());
        }
        let json = secretos::exportar(cuentas)?;
        // Se cifra aparte y se cambia de nombre al final: un corte no deja el archivo a medias.
        self.ssh(
            "sudo -n sh -c 'umask 077 && cd /etc/pendientes && \
             systemd-creds encrypt --name=google - google.nuevo && mv google.nuevo google.cred'",
            json.into_bytes(),
        )
        .map(|_| ())
    }

    /// Orden que abre el inicio de sesión de Claude en la Raspberry, para una consola.
    pub fn sesion_de_claude(&self) -> String {
        let clave = match &self.clave {
            Some(c) => format!("-i \"{}\" ", c.display()),
            None => String::new(),
        };
        format!(
            "ssh -t {clave}{} .local/bin/claude auth login --claudeai",
            self.destino
        )
    }

    /// ¿Claude tiene sesión en la Raspberry? None si no está instalado.
    pub fn claude(&self) -> Resultado<Option<bool>> {
        let r = self.ssh(&self.motor("claude"), Vec::new())?;
        Ok(match String::from_utf8_lossy(&r).trim() {
            "conectado" => Some(true),
            "desconectado" => Some(false),
            _ => None,
        })
    }

    /// Con la copia recién traída, le cuenta a la Raspberry lo que dice el Excel y escribe en él los cierres
    /// que esperaban. El Excel solo se lee si cambió o si hay algo que escribir.
    fn sincronizar(&self, cfg: &Config, db: &mut Db, ahora: i64) -> Resultado<ResumenCorrida> {
        let visto = huella(cfg)?;
        if db.cambios_excel_pendientes()?.is_empty()
            && db.meta_leer(EXCEL_VISTO)?.as_ref() == Some(&visto)
        {
            return Ok(ResumenCorrida::default());
        }
        let r = cambiar_con(
            db,
            |c| self.enviar(c),
            &nuevo_id()?,
            |d| excel_al_dia(cfg, d, ahora),
        )?;
        // Si el Excel cambia otra vez, la huella ya no coincide y se vuelve a mandar.
        db.meta_escribir(EXCEL_VISTO, &visto)?;
        Ok(r)
    }
}

fn huella(cfg: &Config) -> Resultado<String> {
    let ruta = &cfg.excel.ruta;
    let m = std::fs::metadata(ruta).map_err(|e| Error::archivo(ruta, e))?;
    let fecha = m
        .modified()?
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    Ok(format!("{}:{}", m.len(), fecha.as_nanos()))
}

/// Refleja el Excel en la base y escribe en él los cierres en espera.
pub fn excel_al_dia(cfg: &Config, db: &Db, ahora: i64) -> Resultado<ResumenCorrida> {
    let hoja = leer_hoja(&cfg.excel.ruta, &cfg.excel.hoja)?;
    db.sincronizar_vacantes(&hoja.filas, ahora)?;
    escribir_cambios_en_espera(cfg, db, ahora)
}

/// Un identificador que no se repite.
pub fn nuevo_id() -> Resultado<String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| Error::Raspberry(e.to_string()))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// Lee la respuesta de la Raspberry y actualiza la copia. Devuelve si el cambio se aplicó.
pub fn recibir(db: &mut Db, respuesta: &[u8]) -> Resultado<bool> {
    match respuesta.split_first() {
        Some((r @ (&APLICADO | &VIEJO), base)) => {
            let suya = Db::de_bytes(base)?;
            // Otra base (una tarjeta nueva, por ejemplo) nunca reemplaza a la copia: se trabaja
            // aquí, como si no hubiera Raspberry.
            if let Some(marca) = db.meta_leer(BASE)?
                && suya.meta_leer(BASE)?.as_ref() != Some(&marca)
            {
                return Err(Error::SinRaspberry);
            }
            db.reemplazar(&suya)?;
            Ok(*r == APLICADO)
        }
        _ => Err(Error::Raspberry("contestó algo que no se entiende".into())),
    }
}

/// `f` trabaja sobre una copia en memoria: si algo falla, la de la laptop queda como estaba.
/// Puede correr más de una vez.
pub fn cambiar_con<T>(
    db: &mut Db,
    enviar: impl Fn(&[Cambio]) -> Resultado<Vec<u8>>,
    id: &str,
    mut f: impl FnMut(&Db) -> Resultado<T>,
) -> Resultado<T> {
    for _ in 0..INTENTOS {
        let nueva = db.clon()?;
        let t = f(&nueva)?;
        if db.diferencias(&nueva)?.is_empty() {
            return Ok(t);
        }
        nueva.meta_escribir(ULTIMO, id)?;
        if recibir(db, &enviar(&db.diferencias(&nueva)?)?)? {
            return Ok(t);
        }
    }
    Err(Error::Raspberry(
        "está cambiando los mismos datos; vuelve a intentarlo".into(),
    ))
}

/// Lo que hace la Raspberry con `motor intercambiar`: aplica los cambios y contesta con la base.
pub fn atender(db: &mut Db, mut entrada: impl Read, mut salida: impl Write) -> Resultado<()> {
    let mut texto = Vec::new();
    entrada.read_to_end(&mut texto)?;
    let cambios: Vec<Cambio> = serde_json::from_slice(&texto)
        .map_err(|_| Error::Raspberry("ese cambio no se entiende".into()))?;
    let aplicado = cambios.is_empty() || db.aplicar_cambios(&cambios)?;
    salida.write_all(&[if aplicado { APLICADO } else { VIEJO }])?;
    salida.write_all(&db.a_bytes()?)?;
    salida.flush()?;
    Ok(())
}
