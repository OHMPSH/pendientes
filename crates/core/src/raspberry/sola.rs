//! Qué hace la laptop cuando no encuentra la Raspberry, y cómo vuelven a juntarse.
//!
//! Sin conexión, la laptop corre su propio motor sobre su copia y anota en una bitácora solo lo
//! que hace el usuario. Al volver, la Raspberry se pone al día con el correo, recibe la bitácora
//! y la laptop cambia su copia por la de ella. Lo que hizo el motor de la laptop se descarta: la
//! Raspberry llega a lo mismo leyendo Gmail.

use std::fs::File;

use serde::{Deserialize, Serialize};

use super::{Raspberry, ULTIMO, cambiar_con, nuevo_id};
use crate::config::Config;
use crate::corrida::ResumenCorrida;
use crate::db::{BITACORA, Cambio, Db};
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

const AJUSTE: &str = "respaldo_laptop";
const SOLA: &str = "trabajo_sola";
const ACCESOS: &str = "accesos_por_mandar";
const SIN_JUNTAR: &str = "sin_juntar";
const INTENTOS: usize = 4;
/// La Raspberry revisa cada media hora; con más de esto, algo la detuvo.
const ATRASO: i64 = 60 * 60;

#[derive(Debug, Serialize, Deserialize)]
struct Entrada {
    id: String,
    cambios: Vec<Cambio>,
}

fn lista<T: for<'a> Deserialize<'a>>(db: &Db, clave: &str) -> Resultado<Vec<T>> {
    match db.meta_leer(clave)? {
        Some(t) => serde_json::from_str(&t).map_err(|e| Error::Raspberry(e.to_string())),
        None => Ok(Vec::new()),
    }
}

fn texto<T: Serialize>(v: &T) -> Resultado<String> {
    serde_json::to_string(v).map_err(|e| Error::Raspberry(e.to_string()))
}

/// «Si no encuentro la Raspberry, trabajar desde la laptop»: activado mientras no se apague.
pub fn automatico(db: &Db) -> Resultado<bool> {
    Ok(db.ajuste(AJUSTE)?.as_deref() != Some("0"))
}

pub fn fijar_automatico(db: &Db, si: bool) -> Resultado<()> {
    db.fijar_ajuste(AJUSTE, if si { "1" } else { "0" })
}

/// La laptop trabajó sola y todavía no se junta con la Raspberry.
pub fn trabaja_sola(db: &Db) -> Resultado<bool> {
    Ok(db.meta_leer(SOLA)?.as_deref() == Some("1"))
}

/// Lo que no se pudo juntar, para que el usuario lo revise.
pub fn sin_juntar(db: &Db) -> Resultado<Vec<String>> {
    lista(db, SIN_JUNTAR)
}

pub fn visto_sin_juntar(db: &Db) -> Resultado<()> {
    db.meta_escribir(SIN_JUNTAR, "[]")
}

/// La app y el motor son dos programas: solo uno a la vez cambia la copia. Se suelta al salir.
fn candado(cfg: &Config) -> Resultado<File> {
    let ruta = cfg.ruta_base_datos().with_extension("candado");
    let f = File::create(&ruta).map_err(|e| Error::archivo(&ruta, e))?;
    f.lock()?;
    Ok(f)
}

/// Antes de la primera copia que llega de la Raspberry, la base que había en la laptop se
/// aparta una sola vez.
fn guardar_anterior(cfg: &Config, db: &Db) -> Resultado<()> {
    let aparte = cfg
        .ruta_base_datos()
        .with_file_name("pendientes-antes-raspberry.db");
    if !aparte.exists() {
        std::fs::write(&aparte, db.a_bytes()?).map_err(|e| Error::archivo(&aparte, e))?;
    }
    Ok(())
}

/// Abre la base y hace un cambio en ella: en la Raspberry si está configurada y contesta, o aquí.
pub fn con_base<T>(cfg: &Config, mut f: impl FnMut(&Db) -> Resultado<T>) -> Resultado<T> {
    let mut db = Db::abrir(&cfg.ruta_base_datos())?;
    let Some(r) = &cfg.raspberry else {
        return f(&db);
    };
    let _candado = candado(cfg)?;
    guardar_anterior(cfg, &db)?;
    cambiar(&mut db, |c| r.enviar(c), f)
}

/// Un cambio del usuario: en la Raspberry, o en la laptop si está sola.
pub fn cambiar<T>(
    db: &mut Db,
    enviar: impl Fn(&[Cambio]) -> Resultado<Vec<u8>>,
    mut f: impl FnMut(&Db) -> Resultado<T>,
) -> Resultado<T> {
    let id = nuevo_id()?;
    if !trabaja_sola(db)? {
        match cambiar_con(db, enviar, &id, &mut f) {
            Err(Error::SinRaspberry) if automatico(db)? => {}
            otro => return otro,
        }
    }
    // El motor de la laptop puede estar escribiendo a la vez: si toca lo mismo, se rehace.
    for _ in 0..INTENTOS {
        let antes = db.clon()?;
        let nueva = antes.clon()?;
        let t = f(&nueva)?;
        let cambios = antes.diferencias(&nueva)?;
        if cambios.is_empty() {
            return Ok(t);
        }
        let mut bitacora: Vec<Entrada> = lista(db, BITACORA)?;
        let entrada = Entrada {
            id: id.clone(),
            cambios,
        };
        let cambios = entrada.cambios.clone();
        bitacora.push(entrada);
        db.meta_escribir(SOLA, "1")?;
        if db.aplicar_y_anotar(&cambios, Some(&texto(&bitacora)?))? {
            return Ok(t);
        }
    }
    Err(Error::Raspberry(
        "no se pudo guardar; vuelve a intentarlo".into(),
    ))
}

/// Lleva la bitácora a la Raspberry y deja la copia al día. La copia de la laptop no se toca
/// hasta el final: si algo falla, sigue como estaba.
pub fn juntar(db: &mut Db, enviar: impl Fn(&[Cambio]) -> Resultado<Vec<u8>>) -> Resultado<()> {
    let bitacora: Vec<Entrada> = lista(db, BITACORA)?;
    // Su base de ahora: la de la laptop trae lo que hizo su propio motor.
    let mut suya = Db::en_memoria()?;
    if let Some(marca) = db.meta_leer(super::BASE)? {
        suya.meta_escribir(super::BASE, &marca)?;
    }
    super::recibir(&mut suya, &enviar(&[])?)?;
    let mut fuera = Vec::new();
    if let Some(ultima) = bitacora.last() {
        fuera = cambiar_con(&mut suya, enviar, &ultima.id, |d| {
            // Lo que ya llegó antes de que se cortara la conexión no se repite.
            let ultimo = d.meta_leer(ULTIMO)?;
            let hechas = bitacora
                .iter()
                .position(|e| ultimo.as_ref() == Some(&e.id))
                .map_or(0, |i| i + 1);
            let cambios: Vec<Cambio> = bitacora[hechas..]
                .iter()
                .flat_map(|e| e.cambios.clone())
                .collect();
            d.juntar(db, &cambios)
        })?;
    }
    db.reemplazar(&suya)?;
    if !fuera.is_empty() {
        let mut todos = sin_juntar(db)?;
        todos.extend(fuera);
        db.meta_escribir(SIN_JUNTAR, &texto(&todos)?)?;
    }
    db.meta_escribir(BITACORA, "[]")?;
    db.meta_escribir(SOLA, "0")
}

/// Las cuentas de Google cambiaron en la laptop: se mandan en la siguiente conexión.
pub fn accesos_por_mandar(db: &Db) -> Resultado<()> {
    db.meta_escribir(ACCESOS, "1")
}

/// Para la app, cuando otra orden acaba de descubrir que no hay conexión.
pub fn empezar_sola(db: &Db) -> Resultado<()> {
    db.meta_escribir(SOLA, "1")
}

/// La Raspberry lleva rato sin revisar, según la copia: se le pide que lo haga. Así también
/// funciona si estuvo apagada o si sus relojes están detenidos.
fn atrasada(db: &Db, ahora: i64) -> Resultado<bool> {
    let limite = iso(ahora - ATRASO);
    Ok(db
        .ultima_ejecucion()?
        .is_none_or(|(inicio, ..)| inicio < limite))
}

/// Lo que hace la laptop cada media hora: se junta con la Raspberry y pone al día el Excel. Con
/// `ahora_mismo` le pide además una revisión del correo. `None` si no contestó y toca que
/// trabaje la laptop.
pub fn revisar(
    cfg: &Config,
    r: &Raspberry,
    ahora_mismo: bool,
    ahora: i64,
    mut avisar: impl FnMut(&Error),
) -> Resultado<Option<ResumenCorrida>> {
    let mut db = Db::abrir(&cfg.ruta_base_datos())?;
    let sola = trabaja_sola(&db)?;
    let resultado = (|| {
        if db.meta_leer(ACCESOS)?.as_deref() == Some("1") {
            let activas: Vec<String> = db
                .cuentas_activas()?
                .into_iter()
                .map(|c| c.correo)
                .collect();
            r.mandar_accesos(&activas)?;
            db.meta_escribir(ACCESOS, "0")?;
        }
        if sola || ahora_mismo || atrasada(&db, ahora)? {
            // Que falle su revisión (por ejemplo, sin internet) no impide juntarse.
            match r.servicio("run") {
                Err(Error::SinRaspberry) => return Err(Error::SinRaspberry),
                Err(e) => avisar(&e),
                Ok(()) => {}
            }
        }
        let _candado = candado(cfg)?;
        guardar_anterior(cfg, &db)?;
        if trabaja_sola(&db)? {
            juntar(&mut db, |c| r.enviar(c))?;
        } else {
            r.traer(&mut db)?;
        }
        r.sincronizar(cfg, &mut db, ahora)
    })();
    match resultado {
        Ok(x) => Ok(Some(x)),
        Err(Error::SinRaspberry) if automatico(&db)? => {
            empezar_sola(&db)?;
            Ok(None)
        }
        Err(e) => Err(e),
    }
}
