//! Conversión de marcas de tiempo (segundos Unix) a texto local.

use chrono::{DateTime, Datelike, Local};

const MESES: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

fn local(epoch: i64) -> DateTime<Local> {
    DateTime::from_timestamp(epoch, 0)
        .unwrap_or_default()
        .with_timezone(&Local)
}

/// "2026-12-18T07:30:00" en hora local, para guardar en la base.
pub fn iso(epoch: i64) -> String {
    local(epoch).format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// "18 dic", para las notas del Excel.
pub fn dia_mes(epoch: i64) -> String {
    let f = local(epoch);
    format!("{} {}", f.day(), MESES[f.month0() as usize])
}

/// "18 dic" a partir de un texto ISO guardado en la base ("2026-12-18T07:30:00").
pub fn dia_mes_iso(iso: &str) -> String {
    match chrono::NaiveDate::parse_from_str(iso.get(..10).unwrap_or(""), "%Y-%m-%d") {
        Ok(f) => format!("{} {}", f.day(), MESES[f.month0() as usize]),
        Err(_) => String::new(),
    }
}

/// Segundos Unix actuales.
pub fn ahora() -> i64 {
    Local::now().timestamp()
}
