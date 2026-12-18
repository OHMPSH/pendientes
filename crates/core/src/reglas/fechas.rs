//! Lectura de fechas escritas en correos en español: "5 de enero de 2027", "15 ene 2027",
//! "15/01/2027", "15/01/27" y "2027-01-15". Las diagonales son día/mes (México).

use chrono::{Datelike, NaiveDate};
use std::sync::LazyLock;

use regex::Regex;

use crate::texto::simplificar;

/// Días hacia atrás que se aceptan para una fecha sin año antes de pasarla al año siguiente.
const TOLERANCIA_DIAS: i64 = 30;

static ISO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(\d{4})-(\d{1,2})-(\d{1,2})\b").expect("patrón ISO"));
static DIAGONALES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d{1,2})/(\d{1,2})/(\d{4}|\d{2})\b").expect("patrón con diagonales")
});
static CON_MES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(\d{1,2})\s+(?:de\s+)?(enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|setiembre|octubre|noviembre|diciembre|ene|feb|mar|abr|may|jun|jul|ago|sept|sep|set|oct|nov|dic)\b\.?(?:\s*(?:de\s+|del\s+)?(\d{4}))?",
    )
    .expect("patrón con mes")
});

/// Primera fecha que aparece en `texto`. `referencia` (día del correo) da el año cuando
/// no viene escrito.
pub fn leer_fecha(texto: &str, referencia: NaiveDate) -> Option<NaiveDate> {
    let t = simplificar(texto);
    if let Some(c) = ISO.captures(&t) {
        return fecha(num(&c[1])?, num(&c[2])?, num(&c[3])?);
    }
    if let Some(c) = DIAGONALES.captures(&t) {
        let anio = num(&c[3])?;
        let anio = if c[3].len() == 2 { 2000 + anio } else { anio };
        return fecha(anio, num(&c[2])?, num(&c[1])?);
    }
    let c = CON_MES.captures(&t)?;
    let (d, m) = (num(&c[1])?, mes(&c[2])?);
    match c.get(3) {
        Some(a) => fecha(num(a.as_str())?, m, d),
        None => {
            let f = fecha(referencia.year() as u32, m, d)?;
            if (referencia - f).num_days() > TOLERANCIA_DIAS {
                fecha(referencia.year() as u32 + 1, m, d)
            } else {
                Some(f)
            }
        }
    }
}

fn num(s: &str) -> Option<u32> {
    s.parse().ok()
}

fn fecha(anio: u32, mes: u32, dia: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(i32::try_from(anio).ok()?, mes, dia)
}

/// Número de mes por su nombre completo o abreviado (ya en minúsculas y sin acentos).
fn mes(nombre: &str) -> Option<u32> {
    let n = match nombre.get(..3)? {
        "ene" => 1,
        "feb" => 2,
        "mar" => 3,
        "abr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "ago" => 8,
        "sep" | "set" => 9,
        "oct" => 10,
        "nov" => 11,
        "dic" => 12,
        _ => return None,
    };
    Some(n)
}

#[cfg(test)]
mod pruebas {
    use super::leer_fecha;
    use chrono::NaiveDate;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn formatos() {
        let r = d("2026-12-20");
        let casos = [
            ("5 de enero de 2027", Some("2027-01-05")),
            ("15 ene 2027", Some("2027-01-15")),
            ("15/01/2027", Some("2027-01-15")),
            ("15/01/27", Some("2027-01-15")),
            ("2027-01-15", Some("2027-01-15")),
            ("vence el 3 de sept.", Some("2027-09-03")),
            ("sin fecha", None),
            ("31/02/2027", None),
        ];
        for (texto, esperado) in casos {
            assert_eq!(leer_fecha(texto, r), esperado.map(d), "«{texto}»");
        }
    }

    #[test]
    fn fecha_con_diagonales_es_dia_mes() {
        assert_eq!(
            leer_fecha("01/02/2027", d("2026-12-20")),
            Some(d("2027-02-01"))
        );
    }

    #[test]
    fn sin_anio_mas_de_30_dias_atras_pasa_al_siguiente() {
        assert_eq!(
            leer_fecha("5 de enero", d("2026-12-20")),
            Some(d("2027-01-05"))
        );
    }

    #[test]
    fn sin_anio_dentro_de_30_dias_se_queda() {
        assert_eq!(
            leer_fecha("10 de diciembre", d("2026-12-20")),
            Some(d("2026-12-10"))
        );
    }
}
