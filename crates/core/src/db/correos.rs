//! Correo para la app: lista de correos procesados con su categoría y lo extraído.

use rusqlite::{OptionalExtension, ToSql, params};

use super::Db;
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

#[derive(Debug, Clone)]
pub struct Correo {
    pub id: i64,
    pub cuenta_id: Option<i64>,
    /// pago | paquete | cita | seguridad | postulacion (sin_clasificar si no tiene regla)
    pub categoria: String,
    pub remitente: String,
    pub asunto: String,
    /// Fecha ISO del correo.
    pub fecha: String,
    pub extracto: String,
    /// JSON `[{"etiqueta": "...", "valor": "..."}]`.
    pub datos: String,
    pub limite: Option<String>,
    pub importante: bool,
    pub leido: bool,
    pub atendido: bool,
    /// Ya se convirtió en un pendiente.
    pub con_pendiente: bool,
}

/// Resultados que no se muestran en Correo (no coincidió ninguna regla o se ignoró).
const OCULTOS: &str = "('sin_regla', 'ignorado')";

/// Codifica un texto para usarlo como valor en una dirección.
fn para_url(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'-' | b'_' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

impl Db {
    /// Correos para el módulo Correo, del más reciente al más antiguo.
    pub fn correos(&self) -> Resultado<Vec<Correo>> {
        self.leer_correos(&format!("resultado NOT IN {OCULTOS}"), params![])
    }

    /// Correos desde `desde` (ISO), también los que no tienen regla; sin los ignorados.
    pub fn correos_recientes(&self, desde: &str, limite: usize) -> Resultado<Vec<Correo>> {
        let mut lista =
            self.leer_correos("resultado <> 'ignorado' AND fecha >= ?1", params![desde])?;
        lista.truncate(limite);
        Ok(lista)
    }

    /// Los correos con esos id, aunque ninguna regla los haya reconocido.
    pub fn correos_con_id(&self, ids: &[i64]) -> Resultado<Vec<Correo>> {
        let ids = serde_json::to_string(ids).unwrap_or_else(|_| "[]".into());
        self.leer_correos("id IN (SELECT value FROM json_each(?1))", params![ids])
    }

    fn leer_correos(&self, donde: &str, valores: &[&dyn ToSql]) -> Resultado<Vec<Correo>> {
        let sql = format!(
            "SELECT id, cuenta_id,
                    CASE resultado WHEN 'sin_regla' THEN 'sin_clasificar' ELSE categoria END,
                    remitente, asunto, fecha, extracto, datos, limite,
                    importante, leido, atendido,
                    EXISTS (SELECT 1 FROM pendientes p WHERE p.evento_id = eventos_correo.id)
             FROM eventos_correo WHERE {donde}
             ORDER BY fecha DESC, id DESC"
        );
        let mut st = self.conn.prepare(&sql)?;
        let filas = st.query_map(valores, |f| {
            Ok(Correo {
                id: f.get(0)?,
                cuenta_id: f.get(1)?,
                categoria: f.get(2)?,
                remitente: f.get(3)?,
                asunto: f.get(4)?,
                fecha: f.get(5)?,
                extracto: f.get(6)?,
                datos: f.get(7)?,
                limite: f.get(8)?,
                importante: f.get(9)?,
                leido: f.get(10)?,
                atendido: f.get(11)?,
                con_pendiente: f.get(12)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Identificador del correo en Gmail, la cuenta a la que llegó y su posición en el navegador.
    /// Los de antes de tener varias cuentas no la guardaron: son de la primera, la de trabajo.
    pub fn origen_gmail(&self, id: i64) -> Resultado<(String, Option<String>, Option<i64>)> {
        let r: (String, Option<String>, Option<i64>) = self
            .conn
            .query_row(
                "SELECT e.gmail_id, c.correo, c.posicion FROM eventos_correo e
                 LEFT JOIN cuentas c
                   ON c.id = COALESCE(e.cuenta_id, (SELECT MIN(id) FROM cuentas))
                 WHERE e.id = ?1",
                [id],
                |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
            )
            .optional()?
            .ok_or_else(|| Error::NoExiste(format!("no existe el correo #{id}")))?;
        if r.0.is_empty() || !r.0.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(Error::Google("ese correo no tiene enlace".into()));
        }
        Ok(r)
    }

    /// Dirección del correo en Gmail, en la cuenta a la que llegó.
    pub fn enlace_gmail(&self, id: i64) -> Resultado<String> {
        let (gmail_id, cuenta, posicion) = self.origen_gmail(id)?;
        // Con la posición elegida en Ajustes entra directo, sin selector.
        if let Some(p) = posicion {
            return Ok(format!(
                "https://mail.google.com/mail/u/{p}/#all/{gmail_id}"
            ));
        }
        let correo = format!("https://mail.google.com/mail/#all/{gmail_id}");
        // Pasa por el selector de cuentas: si el navegador no tiene esa sesión, la pide. Con
        // ?authuser= Gmail abriría sin avisar la cuenta principal, donde el correo no existe.
        Ok(match cuenta {
            Some(c) => format!(
                "https://accounts.google.com/AccountChooser?Email={}&continue={}",
                para_url(&c),
                para_url(&correo)
            ),
            None => correo,
        })
    }

    fn cambiar_correo(&self, sql: &str, id: i64, valor: impl ToSql) -> Resultado<()> {
        if self.conn.execute(sql, params![id, valor])? == 0 {
            return Err(Error::NoExiste(format!("no existe el correo #{id}")));
        }
        Ok(())
    }

    pub fn atender_correo(&self, id: i64, atendido: bool) -> Resultado<()> {
        self.cambiar_correo(
            "UPDATE eventos_correo SET atendido = ?2, leido = 1 WHERE id = ?1",
            id,
            atendido,
        )
    }

    pub fn leer_correo(&self, id: i64) -> Resultado<()> {
        self.cambiar_correo(
            "UPDATE eventos_correo SET leido = ?2 WHERE id = ?1",
            id,
            true,
        )
    }

    /// Marca como leídos los correos de la cuenta desde `desde` que ya no están en `sin_leer`.
    /// Los de antes de tener varias cuentas no la guardaron: son de la de trabajo.
    pub fn marcar_leidos(
        &self,
        cuenta_id: i64,
        trabajo: bool,
        desde: i64,
        sin_leer: &[String],
    ) -> Resultado<()> {
        self.conn.execute(
            "UPDATE eventos_correo SET leido = 1
             WHERE leido = 0 AND fecha >= ?1
               AND (cuenta_id = ?2 OR (cuenta_id IS NULL AND ?3))
               AND gmail_id NOT IN (SELECT value FROM json_each(?4))",
            params![
                iso(desde),
                cuenta_id,
                trabajo,
                serde_json::to_string(sin_leer).unwrap_or_else(|_| "[]".into())
            ],
        )?;
        Ok(())
    }

    /// ¿Ya se abrieron (o ya no existen) todos estos correos?
    pub fn todos_leidos(&self, ids: &[i64]) -> Resultado<bool> {
        let mut st = self
            .conn
            .prepare("SELECT EXISTS (SELECT 1 FROM eventos_correo WHERE id = ?1 AND leido = 0)")?;
        for id in ids {
            if st.query_row([id], |f| f.get(0))? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Cuenta de la que llegó el correo (lo usa el motor al guardar).
    pub fn asignar_cuenta_correo(&self, id: i64, cuenta_id: i64) -> Resultado<()> {
        self.cambiar_correo(
            "UPDATE eventos_correo SET cuenta_id = ?2 WHERE id = ?1",
            id,
            cuenta_id,
        )
    }

    /// Categoría, día límite e importancia que las reglas dieron al correo.
    pub fn fijar_dato_correo(
        &self,
        id: i64,
        categoria: &str,
        limite: Option<&str>,
        importante: bool,
    ) -> Resultado<()> {
        let n = self.conn.execute(
            "UPDATE eventos_correo SET categoria = ?2, limite = ?3, importante = ?4 WHERE id = ?1",
            params![id, categoria, limite, importante],
        )?;
        if n == 0 {
            return Err(Error::NoExiste(format!("no existe el correo #{id}")));
        }
        Ok(())
    }
}
