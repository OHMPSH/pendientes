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

const AJUSTE: &str = "respaldo_laptop";
const SOLA: &str = "trabajo_sola";
const LOTE: &str = "lote";
const SIN_JUNTAR: &str = "sin_juntar";
const INTENTOS: usize = 4;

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

/// Lleva la bitácora a la Raspberry y deja la copia al día.
pub fn juntar(db: &mut Db, enviar: impl Fn(&[Cambio]) -> Resultado<Vec<u8>>) -> Resultado<()> {
    let bitacora: Vec<Entrada> = lista(db, BITACORA)?;
    let laptop = db.clon()?;
    // El mismo número en cada intento: si la respuesta se pierde, no se aplica dos veces.
    let lote = match db.meta_leer(LOTE)?.filter(|l| !l.is_empty()) {
        Some(l) => l,
        None => {
            let l = nuevo_id()?;
            db.meta_escribir(LOTE, &l)?;
            l
        }
    };
    // Primero su base de ahora: la de la laptop trae lo que hizo su propio motor.
    super::recibir(db, &enviar(&[])?)?;
    let mut fuera = Vec::new();
    if !bitacora.is_empty() {
        fuera = cambiar_con(db, enviar, &lote, |d| {
            let ultimo = d.meta_leer(ULTIMO)?;
            if ultimo.as_ref() == Some(&lote) {
                return Ok(Vec::new());
            }
            // El primero pudo llegar antes de que se cortara la conexión.
            let cambios: Vec<Cambio> = bitacora
                .iter()
                .filter(|e| ultimo.as_ref() != Some(&e.id))
                .flat_map(|e| e.cambios.clone())
                .collect();
            d.juntar(&laptop, &cambios)
        })
        .inspect_err(|_| {
            // Se vuelve a la copia de la laptop: la bitácora sigue en espera.
            let _ = db.reemplazar(&laptop);
        })?;
    }
    if !fuera.is_empty() {
        let mut todos = sin_juntar(db)?;
        todos.extend(fuera);
        db.meta_escribir(SIN_JUNTAR, &texto(&todos)?)?;
    }
    for (clave, valor) in [(BITACORA, "[]"), (LOTE, ""), (SOLA, "0")] {
        db.meta_escribir(clave, valor)?;
    }
    Ok(())
}

/// Actualiza la copia si la Raspberry contesta. Lo que hizo la laptop sola no se pisa.
pub fn traer(cfg: &Config) -> Resultado<()> {
    let Some(r) = &cfg.raspberry else {
        return Ok(());
    };
    let _candado = candado(cfg)?;
    let mut db = Db::abrir(&cfg.ruta_base_datos())?;
    if trabaja_sola(&db)? {
        return Ok(());
    }
    guardar_anterior(cfg, &db)?;
    r.traer(&mut db)
}

/// Lo que hace la laptop cada hora: se junta con la Raspberry y pone al día el Excel. Con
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
        if sola || ahora_mismo {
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
            db.meta_escribir(SOLA, "1")?;
            Ok(None)
        }
        Err(e) => Err(e),
    }
}
