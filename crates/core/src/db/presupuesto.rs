//! Presupuesto: salario, apartados y movimientos. Los montos van en centavos.

use rusqlite::params;
use serde::{Deserialize, Serialize};

use super::Db;
use super::cobros::{Deuda, Suscripcion};
use crate::error::{Error, Resultado};
use crate::tiempo;

/// Todo lo que muestra el módulo, en una sola lectura.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Presupuesto {
    pub salario: i64,
    /// semana | quincena | mes
    pub cada: String,
    pub apartados: Vec<Apartado>,
    pub suscripciones: Vec<Suscripcion>,
    pub deudas: Vec<Deuda>,
    /// Del más reciente al más antiguo.
    pub movimientos: Vec<Movimiento>,
}

/// Una parte del salario. `id` = None al crear.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Apartado {
    pub id: Option<i64>,
    pub nombre: String,
    /// gasto | ahorro | suscripciones | deudas
    pub clase: String,
    /// porcentaje | monto | automatico
    pub modo: String,
    pub valor: i64,
}

/// Un ingreso o egreso. `id` = None al crear.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Movimiento {
    pub id: Option<i64>,
    pub dia: String,
    /// ingreso | egreso
    pub tipo: String,
    pub monto: i64,
    pub concepto: String,
    pub apartado_id: Option<i64>,
    pub deuda_id: Option<i64>,
    pub suscripcion_id: Option<i64>,
}

/// Error con un mensaje para la persona.
pub(super) fn invalido(motivo: &str) -> Error {
    Error::Revision(motivo.into())
}

pub(super) fn exigir(condicion: bool, motivo: &str) -> Resultado<()> {
    if condicion {
        Ok(())
    } else {
        Err(invalido(motivo))
    }
}

impl Db {
    /// Salario neto en centavos y cada cuándo llega (semana | quincena | mes).
    pub fn salario(&self) -> Resultado<(i64, String)> {
        Ok(self.conn.query_row(
            "SELECT salario, cada FROM presupuesto WHERE id = 1",
            [],
            |f| Ok((f.get(0)?, f.get(1)?)),
        )?)
    }

    pub fn presupuesto(&self) -> Resultado<Presupuesto> {
        let (salario, cada) = self.salario()?;
        Ok(Presupuesto {
            salario,
            cada,
            apartados: self.apartados()?,
            suscripciones: self.suscripciones()?,
            deudas: self.deudas()?,
            movimientos: self.movimientos()?,
        })
    }

    pub fn guardar_salario(&self, salario: i64, cada: &str) -> Resultado<()> {
        exigir(salario >= 0, "El salario no puede ser negativo.")?;
        exigir(
            ["semana", "quincena", "mes"].contains(&cada),
            "Elige cada cuánto te pagan.",
        )?;
        self.conn.execute(
            "UPDATE presupuesto SET salario = ?1, cada = ?2 WHERE id = 1",
            params![salario, cada],
        )?;
        Ok(())
    }

    fn apartados(&self) -> Resultado<Vec<Apartado>> {
        let mut st = self
            .conn
            .prepare("SELECT id, nombre, clase, modo, valor FROM apartados ORDER BY id")?;
        let filas = st.query_map([], |f| {
            Ok(Apartado {
                id: f.get(0)?,
                nombre: f.get(1)?,
                clase: f.get(2)?,
                modo: f.get(3)?,
                valor: f.get(4)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Crea o actualiza un apartado. La clase no cambia: los nuevos siempre son de gasto.
    pub fn guardar_apartado(&self, a: &Apartado) -> Resultado<i64> {
        let nombre = a.nombre.trim();
        exigir(!nombre.is_empty(), "Escribe el nombre del apartado.")?;
        exigir(a.valor >= 0, "La cantidad no puede ser negativa.")?;
        match a.modo.as_str() {
            "monto" => {}
            "porcentaje" => exigir(a.valor <= 100, "El porcentaje va de 0 a 100.")?,
            "automatico" => exigir(
                a.id.is_some() && matches!(a.clase.as_str(), "suscripciones" | "deudas"),
                "Solo Suscripciones y Deudas se calculan solas.",
            )?,
            _ => return Err(invalido("Elige porcentaje o cantidad fija.")),
        }
        let Some(id) = a.id else {
            self.conn.execute(
                "INSERT INTO apartados (nombre, modo, valor) VALUES (?1, ?2, ?3)",
                params![nombre, a.modo, a.valor],
            )?;
            return Ok(self.conn.last_insert_rowid());
        };
        let n = self.conn.execute(
            "UPDATE apartados SET nombre = ?2, modo = ?3, valor = ?4 WHERE id = ?1",
            params![id, nombre, a.modo, a.valor],
        )?;
        existia(n, "Ese apartado ya no existe.")?;
        Ok(id)
    }

    /// Elimina un apartado de gasto; sus movimientos se quedan en el historial.
    pub fn eliminar_apartado(&self, id: i64) -> Resultado<()> {
        let n = self.conn.execute(
            "DELETE FROM apartados WHERE id = ?1 AND clase = 'gasto'",
            [id],
        )?;
        existia(n, "Ese apartado no se puede eliminar.")
    }

    /// Id del apartado fijo de una clase (ahorro, suscripciones o deudas).
    pub(super) fn apartado_de(&self, clase: &str) -> Resultado<i64> {
        Ok(self.conn.query_row(
            "SELECT id FROM apartados WHERE clase = ?1 ORDER BY id LIMIT 1",
            [clase],
            |f| f.get(0),
        )?)
    }

    fn movimientos(&self) -> Resultado<Vec<Movimiento>> {
        let mut st = self.conn.prepare(
            "SELECT id, dia, tipo, monto, concepto, apartado_id, deuda_id, suscripcion_id
             FROM movimientos ORDER BY dia DESC, id DESC",
        )?;
        let filas = st.query_map([], |f| {
            Ok(Movimiento {
                id: f.get(0)?,
                dia: f.get(1)?,
                tipo: f.get(2)?,
                monto: f.get(3)?,
                concepto: f.get(4)?,
                apartado_id: f.get(5)?,
                deuda_id: f.get(6)?,
                suscripcion_id: f.get(7)?,
            })
        })?;
        Ok(filas.collect::<Result<_, _>>()?)
    }

    /// Crea o actualiza un movimiento. Un abono a una deuda cae siempre en Deudas y un
    /// ingreso no pertenece a ningún apartado.
    pub fn guardar_movimiento(&self, m: &Movimiento) -> Resultado<i64> {
        let concepto = m.concepto.trim();
        exigir(!concepto.is_empty(), "Escribe el concepto.")?;
        exigir(m.monto > 0, "Escribe una cantidad mayor que cero.")?;
        exigir(
            tiempo::dia_semana(&m.dia).is_some(),
            "Esa fecha no es válida.",
        )?;
        let (apartado, deuda, suscripcion) = match m.tipo.as_str() {
            "ingreso" => (None, None, None),
            "egreso" if m.deuda_id.is_some() => {
                (Some(self.apartado_de("deudas")?), m.deuda_id, None)
            }
            "egreso" => (m.apartado_id, None, m.suscripcion_id),
            _ => return Err(invalido("Elige ingreso o egreso.")),
        };
        let Some(id) = m.id else {
            self.conn.execute(
                "INSERT INTO movimientos (dia, tipo, monto, concepto, apartado_id, deuda_id, suscripcion_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![m.dia, m.tipo, m.monto, concepto, apartado, deuda, suscripcion],
            )?;
            return Ok(self.conn.last_insert_rowid());
        };
        let n = self.conn.execute(
            "UPDATE movimientos SET dia = ?2, tipo = ?3, monto = ?4, concepto = ?5,
                    apartado_id = ?6, deuda_id = ?7, suscripcion_id = ?8 WHERE id = ?1",
            params![
                id,
                m.dia,
                m.tipo,
                m.monto,
                concepto,
                apartado,
                deuda,
                suscripcion
            ],
        )?;
        existia(n, "Ese movimiento ya no existe.")?;
        Ok(id)
    }

    pub fn eliminar_movimiento(&self, id: i64) -> Resultado<()> {
        let n = self
            .conn
            .execute("DELETE FROM movimientos WHERE id = ?1", [id])?;
        existia(n, "Ese movimiento ya no existe.")
    }
}

/// Convierte "no se tocó ninguna fila" en un error claro.
pub(super) fn existia(filas: usize, motivo: &str) -> Resultado<()> {
    if filas == 0 {
        return Err(Error::NoExiste(motivo.into()));
    }
    Ok(())
}
