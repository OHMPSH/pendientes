//! Fallas de los servicios de la Raspberry. Su monitoreo (fuera de este repo) los revisa cada
//! 5 minutos, decide qué es una falla y la escribe en `~/monitoreo/fallas.json`. Aquí se copian a
//! la base, y así llegan a la laptop con la copia de siempre.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::db::Db;
use crate::error::{Error, Resultado};
use crate::modelo::NivelAviso;
use crate::tiempo::{dia_mes_iso, iso};

const FALLAS: &str = "fallas_raspberry";
/// Hasta cuándo las vio el usuario. Va aparte porque la escribe la laptop.
const VISTAS: &str = "fallas_vistas";
const VERSION: u32 = 1;

#[derive(Deserialize)]
struct Archivo {
    version: u32,
    fallas: Vec<Anotada>,
}

#[derive(Deserialize)]
struct Anotada {
    id: String,
    nombre: String,
    #[serde(default)]
    detalle: String,
    desde: String,
    hasta: Option<String>,
    #[serde(default)]
    avisado: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Falla {
    pub id: String,
    pub nombre: String,
    pub detalle: String,
    pub desde: String,
    /// Vacío mientras sigue.
    pub hasta: Option<String>,
    /// Cuándo se guardó, que puede ser después de que empezó.
    pub anotada: String,
    /// Ya salió al celular, por aquí o por el propio monitoreo.
    pub avisada: bool,
}

impl Falla {
    pub fn titulo(&self) -> String {
        if self.nombre == "Raspberry" {
            return "Falla en la Raspberry".into();
        }
        format!("Falla en la Raspberry: {}", self.nombre)
    }

    /// Lleva las horas porque, sin internet, puede salir más tarde.
    pub fn cuerpo(&self) -> String {
        let hora = |t: &str| t.get(11..16).unwrap_or_default().to_string();
        let (desde, dia) = (hora(&self.desde), dia_mes_iso(&self.desde));
        let cuando = match &self.hasta {
            None => format!("Desde las {desde} del {dia}."),
            Some(h) => format!("Ya volvió: de {desde} a {} del {dia}.", hora(h)),
        };
        match self.detalle.trim().trim_end_matches('.') {
            "" => cuando,
            d => format!("{d}. {cuando}"),
        }
    }
}

/// Solo existe en la Raspberry.
pub fn archivo() -> Option<PathBuf> {
    let ruta = std::env::home_dir()?.join("monitoreo").join("fallas.json");
    ruta.exists().then_some(ruta)
}

pub fn todas(db: &Db) -> Resultado<Vec<Falla>> {
    let texto = db.meta_leer(FALLAS)?.unwrap_or_else(|| "[]".into());
    serde_json::from_str(&texto).map_err(|e| Error::Raspberry(format!("fallas guardadas: {e}")))
}

fn guardar(db: &Db, fallas: &[Falla]) -> Resultado<()> {
    let texto = serde_json::to_string(fallas).map_err(|e| Error::Raspberry(e.to_string()))?;
    db.meta_escribir(FALLAS, &texto)
}

/// Deja la base igual que el archivo. Solo escribe si algo cambió. Una falla nueva también crea su
/// aviso, para que salga en la pantalla de la laptop.
pub fn copiar(db: &Db, texto: &str, ahora: i64) -> Resultado<()> {
    let a: Archivo = serde_json::from_str(texto)
        .map_err(|e| Error::Raspberry(format!("no se entiende fallas.json: {e}")))?;
    if a.version != VERSION {
        return Err(Error::Raspberry(format!(
            "fallas.json es de la versión {}",
            a.version
        )));
    }
    let antes = todas(db)?;
    let mut fallas = Vec::new();
    for f in a.fallas {
        let previa = antes.iter().find(|p| p.id == f.id);
        let falla = Falla {
            anotada: previa.map_or_else(|| iso(ahora), |p| p.anotada.clone()),
            avisada: f.avisado || previa.is_some_and(|p| p.avisada),
            id: f.id,
            nombre: f.nombre,
            detalle: f.detalle,
            desde: f.desde,
            hasta: f.hasta,
        };
        if previa.is_none() {
            let (titulo, cuerpo) = (falla.titulo(), falla.cuerpo());
            let id = db.crear_aviso(NivelAviso::Urgente, &titulo, &cuerpo, None, None, ahora)?;
            // Al celular lo manda `motor aviso-falla`; `motor run` no debe repetirlo.
            db.marcar_avisos_notificados(&[id])?;
        }
        fallas.push(falla);
    }
    if fallas != antes {
        guardar(db, &fallas)?;
    }
    Ok(())
}

pub fn marcar_avisada(db: &Db, id: &str) -> Resultado<()> {
    let mut fallas = todas(db)?;
    for f in fallas.iter_mut().filter(|f| f.id == id) {
        f.avisada = true;
    }
    guardar(db, &fallas)
}

/// Lo que se marca en la app: lo que sigue fallando y lo que el usuario no ha visto. Primero lo
/// más nuevo.
pub fn por_ver(db: &Db) -> Resultado<Vec<Falla>> {
    let vistas = db.meta_leer(VISTAS)?.unwrap_or_default();
    let mut f = todas(db)?;
    f.retain(|f| f.hasta.is_none() || f.anotada > vistas);
    f.sort_by(|a, b| b.desde.cmp(&a.desde));
    Ok(f)
}

/// El usuario ya las vio. Las que siguen fallando se quedan marcadas hasta que se arreglen.
pub fn vistas(db: &Db) -> Resultado<()> {
    match todas(db)?.into_iter().map(|f| f.anotada).max() {
        Some(ultima) => db.meta_escribir(VISTAS, &ultima),
        None => Ok(()),
    }
}
