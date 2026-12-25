//! Correos procesados.

use rusqlite::params;

use super::Db;
use crate::error::Resultado;
use crate::tiempo::iso;

/// Datos de un correo ya clasificado, listo para guardarse.
#[derive(Debug, Clone)]
pub struct NuevoEvento {
    pub gmail_id: String,
    pub remitente: String,
    pub asunto: String,
    /// Fecha del correo (segundos Unix).
    pub fecha: i64,
    pub extracto: String,
    /// Ids de las reglas que coincidieron, separados por coma.
    pub reglas: String,
    /// ok | revisar | sin_coincidencia | ignorado | sin_regla
    pub resultado: String,
    pub vacante_id: Option<i64>,
    /// Puesto y empresa capturados por la regla (normalizados; vacíos si no hubo).
    pub puesto: String,
    pub empresa: String,
    /// Cuenta de Gmail de donde vino (None en bases anteriores a varias cuentas).
    pub cuenta_id: Option<i64>,
    /// postulacion | pago | paquete | cita | seguridad
    pub categoria: String,
    /// JSON `[{"etiqueta": "...", "valor": "..."}]`.
    pub datos: String,
    /// Fecha límite "AAAA-MM-DD", si el correo trae una.
    pub limite: Option<String>,
    pub importante: bool,
}

impl Default for NuevoEvento {
    fn default() -> Self {
        NuevoEvento {
            gmail_id: String::new(),
            remitente: String::new(),
            asunto: String::new(),
            fecha: 0,
            extracto: String::new(),
            reglas: String::new(),
            resultado: "sin_regla".into(),
            vacante_id: None,
            puesto: String::new(),
            empresa: String::new(),
            cuenta_id: None,
            categoria: "postulacion".into(),
            datos: "[]".into(),
            limite: None,
            importante: false,
        }
    }
}

/// Correo que espera una decisión manual (`motor revisar`).
#[derive(Debug, Clone)]
pub struct EventoRevisar {
    pub id: i64,
    /// Fecha ISO del correo.
    pub fecha: String,
    pub remitente: String,
    pub asunto: String,
    pub reglas: String,
    pub resultado: String,
    pub puesto: String,
    pub empresa: String,
}

impl Db {
    pub fn existe_evento(&self, gmail_id: &str) -> Resultado<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM eventos_correo WHERE gmail_id = ?1)",
            [gmail_id],
            |f| f.get(0),
        )?)
    }

    pub fn insertar_evento(&self, e: &NuevoEvento, ahora: i64) -> Resultado<i64> {
        self.conn.execute(
            "INSERT INTO eventos_correo (gmail_id, remitente, asunto, fecha, extracto, reglas,
                    resultado, vacante_id, procesado_en, puesto, empresa, cuenta_id, categoria,
                    datos, limite, importante)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                e.gmail_id,
                e.remitente,
                e.asunto,
                iso(e.fecha),
                e.extracto,
                e.reglas,
                e.resultado,
                e.vacante_id,
                iso(ahora),
                e.puesto,
                e.empresa,
                e.cuenta_id,
                e.categoria,
                e.datos,
                e.limite,
                e.importante
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Correos con regla que quedaron sin puesto ni vacante, del más antiguo al más nuevo:
    /// (id de Gmail, evento).
    pub fn eventos_sin_vacante(&self, cuenta_id: i64) -> Resultado<Vec<(String, EventoRevisar)>> {
        let mut st = self.conn.prepare(
            "SELECT id, fecha, remitente, asunto, reglas, resultado, puesto, empresa, gmail_id
             FROM eventos_correo
             WHERE vacante_id IS NULL AND puesto = '' AND reglas <> ''
               AND categoria = 'postulacion' AND (cuenta_id = ?1 OR cuenta_id IS NULL)
             ORDER BY fecha, id",
        )?;
        let filas = st.query_map([cuenta_id], |f| Ok((f.get(8)?, fila_revisar(f)?)))?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Puesto que se supo después de guardar el correo.
    pub fn fijar_puesto_evento(&self, id: i64, puesto: &str) -> Resultado<()> {
        self.conn.execute(
            "UPDATE eventos_correo SET puesto = ?2 WHERE id = ?1",
            params![id, puesto],
        )?;
        Ok(())
    }

    /// Completa el resultado y la vacante una vez decididas las acciones.
    pub fn actualizar_evento(
        &self,
        id: i64,
        resultado: &str,
        vacante_id: Option<i64>,
    ) -> Resultado<()> {
        self.conn.execute(
            "UPDATE eventos_correo SET resultado = ?2, vacante_id = ?3 WHERE id = ?1",
            params![id, resultado, vacante_id],
        )?;
        Ok(())
    }

    /// Remitentes de correos sin regla desde `desde`, agrupados por dirección
    /// (lo que va entre < >), del más frecuente al menos. Para escribir reglas nuevas.
    pub fn remitentes_sin_regla(&self, desde: i64, limite: usize) -> Resultado<Vec<(String, i64)>> {
        let mut st = self.conn.prepare(
            "SELECT remitente FROM eventos_correo WHERE resultado = 'sin_regla' AND fecha >= ?1",
        )?;
        let mut conteo: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        for r in st.query_map([iso(desde)], |f| f.get::<_, String>(0))? {
            *conteo.entry(direccion(&r?)).or_default() += 1;
        }
        let mut lista: Vec<_> = conteo.into_iter().collect();
        lista.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        lista.truncate(limite);
        Ok(lista)
    }

    /// Correos "revisar" y "sin_coincidencia", del más nuevo al más viejo.
    pub fn eventos_por_revisar(&self) -> Resultado<Vec<EventoRevisar>> {
        let mut st = self.conn.prepare(
            "SELECT id, fecha, remitente, asunto, reglas, resultado, puesto, empresa
             FROM eventos_correo WHERE resultado IN ('revisar', 'sin_coincidencia')
             ORDER BY fecha DESC, id DESC",
        )?;
        let filas = st.query_map([], fila_revisar)?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Un evento cualquiera, con los mismos datos que `eventos_por_revisar`.
    pub fn evento(&self, id: i64) -> Resultado<Option<EventoRevisar>> {
        let mut st = self.conn.prepare(
            "SELECT id, fecha, remitente, asunto, reglas, resultado, puesto, empresa
             FROM eventos_correo WHERE id = ?1",
        )?;
        let mut filas = st.query_map([id], fila_revisar)?;
        Ok(filas.next().transpose()?)
    }

    /// Cierra la revisión manual: resultado "asignado" o "descartado".
    pub fn cerrar_revision(
        &self,
        evento_id: i64,
        resultado: &str,
        vacante_id: Option<i64>,
    ) -> Resultado<()> {
        self.actualizar_evento(evento_id, resultado, vacante_id)
    }

    /// Descarta de una vez los que sigan por revisar y devuelve cuáles fueron.
    pub fn descartar_revisiones(&self, ids: &[i64]) -> Resultado<Vec<i64>> {
        let tx = self.conn.unchecked_transaction()?;
        let mut cerrados = Vec::new();
        {
            let mut st = tx.prepare(
                "UPDATE eventos_correo SET resultado = 'descartado', vacante_id = NULL
                 WHERE id = ?1 AND resultado IN ('revisar', 'sin_coincidencia')",
            )?;
            for id in ids {
                if st.execute([id])? > 0 {
                    cerrados.push(*id);
                }
            }
        }
        tx.commit()?;
        Ok(cerrados)
    }

    /// Cuántos eventos hay por resultado (para `motor estado`).
    pub fn conteo_eventos(&self) -> Resultado<Vec<(String, i64)>> {
        let mut st = self.conn.prepare(
            "SELECT resultado, COUNT(*) FROM eventos_correo GROUP BY resultado ORDER BY 2 DESC",
        )?;
        let filas = st.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?;
        Ok(filas.collect::<Result<_, _>>()?)
    }
}

fn fila_revisar(f: &rusqlite::Row) -> rusqlite::Result<EventoRevisar> {
    Ok(EventoRevisar {
        id: f.get(0)?,
        fecha: f.get(1)?,
        remitente: f.get(2)?,
        asunto: f.get(3)?,
        reglas: f.get(4)?,
        resultado: f.get(5)?,
        puesto: f.get(6)?,
        empresa: f.get(7)?,
    })
}

/// "Banco <avisos@banco.mx>" → "avisos@banco.mx"; sin < > queda el remitente completo.
fn direccion(remitente: &str) -> String {
    match (remitente.find('<'), remitente.rfind('>')) {
        (Some(i), Some(j)) if i < j => remitente[i + 1..j].trim().to_lowercase(),
        _ => remitente.trim().to_lowercase(),
    }
}
