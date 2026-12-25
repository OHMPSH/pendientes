//! Modo «Tengo trabajo»: de las postulaciones propias solo interesan las que pagan más que
//! el sueldo actual. Las recomendaciones de las bolsas de trabajo no se muestran en ningún modo.

use std::sync::LazyLock;

use regex::Regex;

use crate::config::Config;
use crate::db::{Db, Vacante};
use crate::error::Resultado;
use crate::excel::leer_hoja;
use crate::texto::{contiene_palabra, normalizar};

const MODO: &str = "con_trabajo";
const SUELDO: &str = "sueldo_minimo";
const PLAZO: &str = "dias_sin_respuesta";

/// Bolsas de trabajo: casi todo lo que mandan son recomendaciones.
const BOLSAS: [&str; 5] = [
    "@occ.com.mx",
    "occmundial",
    "computrabajo",
    "indeed.com",
    "linkedin.com",
];
/// Lo que sí puede importar de una bolsa: avisos de acceso y mensajes de personas.
const REMITENTES_PROPIOS: [&str; 3] = ["security", "messaging", "inmail"];
/// Así hablan los correos sobre una postulación que sí se hizo.
const ASUNTOS_PROPIOS: [&str; 4] = [
    "tu postulacion",
    "tu candidatura",
    "tu solicitud",
    "entrevista",
];
/// Un renglón de sueldo es corto; uno largo es la descripción del puesto.
const RENGLON: usize = 120;
/// Más que esto al mes (en centavos) no es un sueldo, es otra cifra del correo.
const TOPE: i64 = 50_000_000;

static MONTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(us\s?)?\$\s?(\d[\d.,]*)\s*(mil\b|k\b)?").unwrap());

/// Lo que se elige en Ajustes.
#[derive(Debug, Clone, PartialEq)]
pub struct Preferencias {
    pub con_trabajo: bool,
    /// Centavos al mes; None usa el salario del Presupuesto.
    pub sueldo_minimo: Option<i64>,
    /// Días sin correos para dar una postulación por rechazada; 0 = nunca.
    pub dias_sin_respuesta: u32,
}

pub fn preferencias(db: &Db) -> Resultado<Preferencias> {
    Ok(Preferencias {
        con_trabajo: con_trabajo(db)?,
        sueldo_minimo: db.ajuste(SUELDO)?.and_then(|s| s.parse().ok()),
        dias_sin_respuesta: db
            .ajuste(PLAZO)?
            .and_then(|s| s.parse().ok())
            .unwrap_or(crate::plazo::DIAS),
    })
}

pub fn guardar_preferencias(db: &Db, p: &Preferencias) -> Resultado<()> {
    db.fijar_ajuste(MODO, if p.con_trabajo { "1" } else { "0" })?;
    db.fijar_ajuste(PLAZO, &p.dias_sin_respuesta.to_string())?;
    let sueldo = p.sueldo_minimo.filter(|s| *s > 0);
    db.fijar_ajuste(SUELDO, &sueldo.map(|s| s.to_string()).unwrap_or_default())
}

pub fn con_trabajo(db: &Db) -> Resultado<bool> {
    Ok(db.ajuste(MODO)?.as_deref() == Some("1"))
}

/// El salario del Presupuesto, en centavos al mes (0 si no se ha escrito).
pub fn sueldo_actual(db: &Db) -> Resultado<i64> {
    let (salario, cada) = db.salario()?;
    Ok(al_mes(salario, &cada))
}

/// Qué hace que una postulación interese cuando ya se tiene trabajo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Criterio {
    /// Centavos al mes; None si no se sabe cuánto gana: entonces nada paga más.
    sueldo: Option<i64>,
}

impl Criterio {
    /// El de los Ajustes, o `None` en el modo «Busco trabajo».
    pub fn leer(db: &Db) -> Resultado<Option<Criterio>> {
        let p = preferencias(db)?;
        if !p.con_trabajo {
            return Ok(None);
        }
        let sueldo = match p.sueldo_minimo {
            Some(s) => s,
            None => sueldo_actual(db)?,
        };
        Ok(Some(Criterio {
            sueldo: Some(sueldo).filter(|s| *s > 0),
        }))
    }

    fn supera(self, mensual: Option<i64>) -> bool {
        matches!((mensual, self.sueldo), (Some(m), Some(s)) if m > s)
    }

    /// Según el sueldo del Excel; si no lo dice, no se sabe y no cuenta.
    pub fn paga_mas(self, v: &Vacante) -> bool {
        self.supera(sueldo_del_excel(&v.sueldo))
    }

    /// ¿Un correo directo (no de una bolsa) ofrece más de lo que gana?
    pub fn cuerpo_paga_mas(self, cuerpo: &str) -> bool {
        renglones(cuerpo).any(|r| self.supera(sueldo_mensual(r)))
    }
}

/// Las postulaciones que se muestran: todas, o con trabajo solo las que pagan más.
pub fn postulaciones(db: &Db) -> Resultado<Vec<Vacante>> {
    let mut lista = db.vacantes()?;
    if let Some(k) = Criterio::leer(db)? {
        lista.retain(|v| k.paga_mas(v));
    }
    Ok(lista)
}

/// Recién actualizada, la base no tiene los sueldos: se leen del Excel sin esperar a la
/// siguiente revisión del correo.
pub fn completar_sueldos(cfg: &Config, db: &Db, ahora: i64) -> Resultado<()> {
    if cfg.excel.remoto {
        return Ok(());
    }
    let lista = db.vacantes()?;
    if !lista.is_empty() && lista.iter().all(|v| v.sueldo.is_empty()) {
        let hoja = leer_hoja(&cfg.excel.ruta, &cfg.excel.hoja)?;
        db.sincronizar_vacantes(&hoja.filas, ahora)?;
    }
    Ok(())
}

pub fn es_bolsa_de_trabajo(remitente: &str) -> bool {
    let de = remitente.to_lowercase();
    BOLSAS.iter().any(|b| de.contains(b))
}

/// Correo de una bolsa que ninguna regla reconoció y que no habla de una postulación propia:
/// recomendaciones, juegos, invitaciones a postularse.
pub fn es_recomendacion(remitente: &str, asunto: &str) -> bool {
    let de = remitente.to_lowercase();
    let asunto = normalizar(asunto);
    es_bolsa_de_trabajo(remitente)
        && !REMITENTES_PROPIOS.iter().any(|r| de.contains(r))
        && !ASUNTOS_PROPIOS.iter().any(|a| contiene_palabra(&asunto, a))
}

/// Un monto por semana o quincena, llevado al mes.
fn al_mes(monto: i64, cada: &str) -> i64 {
    match cada {
        "semana" => monto * 52 / 12,
        "quincena" => monto * 2,
        _ => monto,
    }
}

/// Renglones con texto, sin direcciones ni la lista de enlaces que agrega el lector de correo.
fn renglones(cuerpo: &str) -> impl Iterator<Item = &str> {
    cuerpo
        .lines()
        .map(str::trim)
        .take_while(|l| *l != "[enlaces]")
        .filter(|l| !l.is_empty() && !l.contains("http"))
}

/// Lo más que dice la celda «Sueldo mensual», en centavos: "$20,000–$25,000 brutos" → 25,000.
/// La columna ya es mensual. Una celda numérica llega sin signo de pesos.
fn sueldo_del_excel(celda: &str) -> Option<i64> {
    let celda = celda.trim();
    if celda.starts_with(|c: char| c.is_ascii_digit()) {
        return leer_monto(celda).filter(|m| *m <= TOPE);
    }
    mayor_monto(celda).filter(|m| *m <= TOPE)
}

/// El monto más alto de un texto en pesos; None si está en dólares o no trae ninguno.
fn mayor_monto(texto: &str) -> Option<i64> {
    let n = normalizar(texto);
    if MONTO.captures_iter(texto).any(|c| c.get(1).is_some())
        || ["usd", "dolar"].iter().any(|p| contiene_palabra(&n, p))
    {
        return None;
    }
    MONTO
        .captures_iter(texto)
        .filter_map(|c| {
            let v = leer_monto(&c[2])?;
            Some(if c.get(3).is_some() { v * 1000 } else { v })
        })
        .max()
}

/// Lo más que ofrece el renglón al mes, en centavos. No cuenta lo que va por hora (no se
/// sabe cuántas horas son) ni en dólares.
fn sueldo_mensual(linea: &str) -> Option<i64> {
    if !linea.contains('$') || linea.chars().count() > RENGLON {
        return None;
    }
    let n = normalizar(linea);
    let dice = |palabras: &[&str]| palabras.iter().any(|p| contiene_palabra(&n, p));
    if dice(&["hora"]) {
        return None;
    }
    let monto = mayor_monto(linea)?;
    // Lo que queda sin los montos: si no dice cada cuánto, solo se cree si no hay más texto.
    let resto = normalizar(&MONTO.replace_all(linea, " "));
    let mensual = if dice(&["dia", "diario"]) {
        monto * 30
    } else if dice(&["semana"]) {
        al_mes(monto, "semana")
    } else if dice(&["quincena"]) {
        al_mes(monto, "quincena")
    } else if dice(&["ano", "anual"]) {
        monto / 12
    } else if dice(&["mes", "mensual", "sueldo", "salario"])
        || resto.split_whitespace().all(|p| {
            [
                "a", "mxn", "mx", "pesos", "neto", "netos", "bruto", "brutos",
            ]
            .contains(&p)
        })
    {
        monto
    } else {
        return None;
    };
    (mensual <= TOPE).then_some(mensual)
}

/// "35,000", "35,000.50" o "35.000" → centavos.
fn leer_monto(texto: &str) -> Option<i64> {
    let t = texto.trim_end_matches(['.', ',']);
    let decimales = t
        .rfind(['.', ','])
        .filter(|i| t.len() - i - 1 <= 2)
        .map(|i| (&t[..i], &t[i + 1..]));
    let (entero, cent) = decimales.unwrap_or((t, ""));
    let entero: i64 = entero.replace([',', '.'], "").parse().ok()?;
    let cent: i64 = format!("{cent:0<2}").parse().ok()?;
    entero.checked_mul(100)?.checked_add(cent)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn sueldos_segun_cada_cuanto() {
        for (texto, pesos) in [
            ("$20,000 por mes", Some(20_000)),
            ("Sueldo: $20,000.00 a $25,000.00", Some(25_000)),
            ("$12,000 quincenales", Some(24_000)),
            ("$3,000 por semana", Some(13_000)),
            ("$600 diarios", Some(18_000)),
            ("$360,000 anual", Some(30_000)),
            ("$25.000 mensuales", Some(25_000)),
            ("$25 mil al mes", Some(25_000)),
            ("$247.00 a $247.49 por hora", None),
            ("1,5 mil US$-2,5 mil US$/mes", None),
            ("$2,000 USD al mes", None),
            ("Manejo de cartera de $900,000 con clientes", None),
            ("Ventas de $900,000 al mes", None),
        ] {
            assert_eq!(sueldo_mensual(texto), pesos.map(|p| p * 100), "{texto}");
        }
    }

    #[test]
    fn sueldo_como_esta_escrito_en_el_excel() {
        for (celda, pesos) in [
            ("$15,000", Some(15_000)),
            ("$20,000–$25,000 brutos", Some(25_000)),
            ("$15,000 a $18,000 netos", Some(18_000)),
            ("$16,000 brutos (pago semanal)", Some(16_000)),
            ("$15,475 + bono 10 %", Some(15_475)),
            ("Hasta $20,000 brutos + beneficios", Some(20_000)),
            ("15000", Some(15_000)),
            ("A convenir + bonos", None),
            ("No mostrado", None),
            ("$2,000 USD", None),
            ("", None),
        ] {
            assert_eq!(sueldo_del_excel(celda), pesos.map(|p| p * 100), "{celda}");
        }
    }

    #[test]
    fn distingue_recomendaciones_de_postulaciones_propias() {
        for (de, asunto) in [
            (
                "Computrabajo <recomendaciones@computrabajo.com>",
                "Tienes postulaciones pendientes de enviar",
            ),
            (
                "OCC <no-reply@occ.com.mx>",
                "Encontramos tu próximo trabajo",
            ),
            (
                "LinkedIn <jobalerts-noreply@linkedin.com>",
                "Network Engineer en Ejemplo",
            ),
        ] {
            assert!(es_recomendacion(de, asunto), "{asunto}");
        }
        for (de, asunto) in [
            (
                "Computrabajo <postulaciones@computrabajo.com>",
                "Alex, tu candidatura avanza en el proceso",
            ),
            (
                "OCC <info@occ.com.mx>",
                "Actualización sobre tu postulación",
            ),
            (
                "LinkedIn <security-noreply@linkedin.com>",
                "Se cambió tu foto",
            ),
            ("RH <rh@ejemplo.mx>", "Tenemos una vacante para ti"),
        ] {
            assert!(!es_recomendacion(de, asunto), "{asunto}");
        }
    }

    #[test]
    fn criterio_usa_el_salario_del_presupuesto_o_el_de_ajustes() {
        let db = Db::en_memoria().unwrap();
        assert!(Criterio::leer(&db).unwrap().is_none());
        db.guardar_salario(1_000_000, "quincena").unwrap();
        let mut p = preferencias(&db).unwrap();
        p.con_trabajo = true;
        guardar_preferencias(&db, &p).unwrap();
        assert_eq!(
            Criterio::leer(&db).unwrap().unwrap().sueldo,
            Some(2_000_000)
        );
        p.sueldo_minimo = Some(3_000_000);
        guardar_preferencias(&db, &p).unwrap();
        assert_eq!(preferencias(&db).unwrap(), p);
        assert_eq!(
            Criterio::leer(&db).unwrap().unwrap().sueldo,
            Some(3_000_000)
        );
    }
}
