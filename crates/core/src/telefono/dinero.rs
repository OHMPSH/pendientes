//! El presupuesto en el teléfono: lo que se ve y los movimientos que se anotan desde ahí.

use serde_json::{Value, json};

use crate::db::{Db, Movimiento};
use crate::error::{Error, Resultado};

/// Los movimientos del mes y lo ya calculado del resto: el historial completo no viaja.
pub(super) fn presupuesto(db: &Db, hoy: &str) -> Resultado<Value> {
    let p = db.presupuesto()?;
    let deudas: Vec<Value> = p
        .deudas
        .iter()
        .map(|d| {
            let abonado: i64 = p
                .movimientos
                .iter()
                .filter(|m| m.deuda_id == d.id)
                .map(|m| m.monto)
                .sum();
            json!({"id": d.id, "nombre": d.nombre, "total": d.total, "pago": d.pago, "dia": d.dia,
                   "saldo": (d.total - abonado).max(0)})
        })
        .collect();
    let ahorro = p.apartados.iter().find(|a| a.clase == "ahorro");
    let ahorrado: i64 = p
        .movimientos
        .iter()
        .filter(|m| m.apartado_id.is_some() && m.apartado_id == ahorro.and_then(|a| a.id))
        .map(|m| m.monto)
        .sum();
    let mes = &hoy[..7];
    let movimientos: Vec<Value> = p
        .movimientos
        .iter()
        .filter(|m| m.dia.starts_with(mes))
        .map(|m| {
            json!({"id": m.id, "dia": m.dia, "tipo": m.tipo, "monto": m.monto, "concepto": m.concepto,
                   "apartado": m.apartado_id, "deuda": m.deuda_id})
        })
        .collect();
    Ok(json!({
        "salario": p.salario, "cada": p.cada, "apartados": p.apartados,
        "suscripciones": p.suscripciones, "deudas": deudas, "ahorrado": ahorrado,
        "movimientos": movimientos,
    }))
}

/// Anota un movimiento. Si su apartado o su deuda ya no existen se rechaza, para no trabar a los demás.
pub(super) fn anotar(db: &Db, m: Movimiento) -> Resultado<()> {
    let p = db.presupuesto()?;
    if m.apartado_id.is_some() && !p.apartados.iter().any(|a| a.id == m.apartado_id) {
        return Err(Error::Revision("Ese apartado ya no existe.".into()));
    }
    if m.deuda_id.is_some() && !p.deudas.iter().any(|d| d.id == m.deuda_id) {
        return Err(Error::Revision("Esa deuda ya no existe.".into()));
    }
    db.guardar_movimiento(&m).map(|_| ())
}
