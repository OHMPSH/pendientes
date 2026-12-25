//! Correos con ofertas que interesan en el modo «Tengo trabajo».
//! Resultado `oferta` = por ver; `oferta_vista` = ya la quitó de la lista.

use rusqlite::params;
use serde::{Deserialize, Serialize};

use super::Db;
use crate::correo::CorreoEntrante;
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

/// Una vacante como se guarda en `datos`. `etiqueta` y `valor` son lo que muestra Correo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OfertaGuardada {
    pub etiqueta: String,
    pub valor: String,
    pub puesto: String,
    pub empresa: String,
    pub sueldo: String,
    pub paga_mas: bool,
    pub reconocida: bool,
    /// Para reconocer la misma vacante en otra alerta.
    pub clave: String,
}

#[derive(Debug, Clone)]
pub struct CorreoOferta {
    pub id: i64,
    /// Fecha ISO del correo.
    pub fecha: String,
    pub remitente: String,
    pub asunto: String,
    pub ofertas: Vec<OfertaGuardada>,
}

impl Db {
    /// Las que faltan por ver, de la más nueva a la más vieja.
    pub fn ofertas(&self) -> Resultado<Vec<CorreoOferta>> {
        let mut st = self.conn.prepare(
            "SELECT id, fecha, remitente, asunto, datos FROM eventos_correo
             WHERE resultado = 'oferta' ORDER BY fecha DESC, id DESC",
        )?;
        let filas = st.query_map([], |f| {
            Ok(CorreoOferta {
                id: f.get(0)?,
                fecha: f.get(1)?,
                remitente: f.get(2)?,
                asunto: f.get(3)?,
                ofertas: serde_json::from_str(&f.get::<_, String>(4)?).unwrap_or_default(),
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Claves de las vacantes que ya se mostraron desde `desde`: las alertas las repiten a diario.
    pub fn claves_de_ofertas(&self, desde: i64) -> Resultado<Vec<String>> {
        let mut st = self.conn.prepare(
            "SELECT datos FROM eventos_correo
             WHERE resultado IN ('oferta', 'oferta_vista') AND fecha >= ?1",
        )?;
        let mut claves = Vec::new();
        for datos in st.query_map([iso(desde)], |f| f.get::<_, String>(0))? {
            let lista: Vec<OfertaGuardada> = serde_json::from_str(&datos?).unwrap_or_default();
            claves.extend(lista.into_iter().map(|o| o.clave));
        }
        Ok(claves)
    }

    /// Correos que no se tomaron en cuenta desde `desde`, sin cuerpo, del más viejo al más nuevo.
    pub fn no_tomados(&self, cuenta_id: i64, desde: i64) -> Resultado<Vec<(i64, CorreoEntrante)>> {
        let mut st = self.conn.prepare(
            "SELECT id, gmail_id, remitente, asunto FROM eventos_correo
             WHERE resultado IN ('ignorado', 'sin_regla') AND cuenta_id = ?1 AND fecha >= ?2
             ORDER BY fecha, id",
        )?;
        let filas = st.query_map(params![cuenta_id, iso(desde)], |f| {
            Ok((
                f.get(0)?,
                CorreoEntrante {
                    id: f.get(1)?,
                    remitente: f.get(2)?,
                    asunto: f.get(3)?,
                    fecha: 0,
                    cuerpo: None,
                },
            ))
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    pub fn guardar_ofertas(&self, evento_id: i64, ofertas: &[OfertaGuardada]) -> Resultado<()> {
        let datos = serde_json::to_string(ofertas).unwrap_or_else(|_| "[]".into());
        self.conn.execute(
            "UPDATE eventos_correo SET resultado = 'oferta', categoria = 'postulacion', datos = ?2
             WHERE id = ?1",
            params![evento_id, datos],
        )?;
        Ok(())
    }

    /// Quita una oferta de la lista, o la devuelve si `vista` es falso.
    pub fn marcar_oferta_vista(&self, evento_id: i64, vista: bool) -> Resultado<()> {
        let (de, a) = if vista {
            ("oferta", "oferta_vista")
        } else {
            ("oferta_vista", "oferta")
        };
        let n = self.conn.execute(
            "UPDATE eventos_correo SET resultado = ?3 WHERE id = ?1 AND resultado = ?2",
            params![evento_id, de, a],
        )?;
        if n == 0 {
            return Err(Error::Revision("esa oferta ya no está en la lista".into()));
        }
        Ok(())
    }
}
