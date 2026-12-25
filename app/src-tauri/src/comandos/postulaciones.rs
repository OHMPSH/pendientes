//! Postulaciones: resumen, vacantes, historial y revisión de correos.

use pendientes_core::error::Error;
use pendientes_core::modelo::Plataforma;
use pendientes_core::{consultas, navegador, revision, tiempo, trabajo};
use tauri::State;

use crate::dto::{
    Accesos, Cambio, CorreoLigado, ResultadoAsignar, Resumen, Revision, Sugerencia, Vacante,
};
use crate::estado::Estado;

/// Nombre para el saludo: el ajuste `nombre` o el usuario del sistema.
fn nombre(db: &pendientes_core::db::Db) -> pendientes_core::Resultado<String> {
    Ok(match db.ajuste("nombre")? {
        Some(n) => n,
        None => std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_default(),
    })
}

#[tauri::command(async)]
pub fn resumen(st: State<'_, Estado>) -> Result<Resumen, String> {
    st.con(|d| {
        let r = consultas::resumen(d.db, &super::hoy())?;
        Ok(Resumen::desde(r, nombre(d.db)?))
    })
}

/// Con trabajo, solo las que pagan más.
#[tauri::command(async)]
pub fn vacantes(st: State<'_, Estado>) -> Result<Vec<Vacante>, String> {
    st.con(|d| {
        Ok(trabajo::postulaciones(d.db)?
            .into_iter()
            .map(Into::into)
            .collect())
    })
}

#[tauri::command(async)]
pub fn historial(st: State<'_, Estado>, id: i64) -> Result<Vec<Cambio>, String> {
    st.con(|d| Ok(d.db.historial(id)?.into_iter().map(Into::into).collect()))
}

/// Su último correo y si se puede abrir la página de la plataforma.
#[tauri::command(async)]
pub fn accesos(st: State<'_, Estado>, id: i64) -> Result<Accesos, String> {
    st.con(|d| {
        let v = d.db.vacante(id)?;
        Ok(Accesos {
            correo: d.db.ultimo_correo(id)?.map(|c| CorreoLigado {
                id: c.id,
                asunto: c.asunto,
                fecha: c.fecha,
            }),
            pagina: Plataforma::desde_texto(&v.plataforma)
                .pagina_postulaciones()
                .is_some(),
        })
    })
}

/// Abre «Mis postulaciones» de la plataforma donde se hizo esta.
#[tauri::command(async)]
pub fn abrir_plataforma(st: State<'_, Estado>, id: i64) -> Result<(), String> {
    st.con(|d| {
        let v = d.db.vacante(id)?;
        let pagina = Plataforma::desde_texto(&v.plataforma)
            .pagina_postulaciones()
            .ok_or_else(|| {
                Error::NoExiste(format!("no conozco la página de «{}»", v.plataforma))
            })?;
        navegador::abrir(pagina, d.cfg.enlaces.navegador.as_deref())
    })
}

#[tauri::command(async)]
pub fn por_revisar(st: State<'_, Estado>) -> Result<Vec<Revision>, String> {
    st.con(|d| {
        let lista = revision::lista(d.db, d.reglas)?;
        Ok(lista
            .into_iter()
            .map(|(ev, sug)| Revision {
                estado: d
                    .reglas
                    .efecto_de(&ev.reglas)
                    .0
                    .map(|e| e.como_texto().to_string()),
                id: ev.id,
                fecha: ev.fecha,
                remitente: ev.remitente,
                asunto: ev.asunto,
                motivo: ev.resultado,
                sugerencias: sug
                    .into_iter()
                    .map(|v| Sugerencia {
                        fila: v.fila_excel.unwrap_or(0),
                        puesto: v.puesto,
                        empresa: v.empresa,
                        estado: v.estado,
                        activa: v.activa,
                    })
                    .collect(),
            })
            .collect())
    })
}

#[tauri::command(async)]
pub fn asignar(st: State<'_, Estado>, evento: i64, fila: u32) -> Result<ResultadoAsignar, String> {
    let (cfg, reglas) = st.config()?;
    let r = revision::asignar_en_base(&cfg, &reglas, evento, fila, tiempo::ahora())
        .map_err(|e| e.to_string())?;
    // Un cierre que no se pudo escribir por otra razón que el Excel abierto se informa.
    if !r.escrito_en_excel && !r.en_espera && !r.errores.is_empty() {
        return Err(r.errores.join("; "));
    }
    Ok(ResultadoAsignar {
        estado: r.estado.map(|e| e.como_texto().to_string()),
        escrito_en_excel: r.escrito_en_excel,
        en_espera: r.en_espera,
    })
}

#[tauri::command(async)]
pub fn descartar(st: State<'_, Estado>, evento: i64) -> Result<(), String> {
    st.cambiar(|d| revision::descartar(d.db, evento))
}

/// Vacía la lista de una vez; devuelve los que cambió, para «Deshacer».
#[tauri::command(async)]
pub fn descartar_todos(st: State<'_, Estado>, eventos: Vec<i64>) -> Result<Vec<i64>, String> {
    st.cambiar(|d| revision::descartar_todos(d.db, &eventos))
}

#[tauri::command(async)]
pub fn recuperar(st: State<'_, Estado>, evento: i64, motivo: String) -> Result<(), String> {
    st.cambiar(|d| revision::recuperar(d.db, evento, &motivo))
}
