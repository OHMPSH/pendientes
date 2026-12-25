//! Reglas de correo personal: categoría, importante, datos extraídos y fecha límite.
//! Correos inventados; TOML en línea (no el reglas.toml real).

use chrono::{Local, NaiveDate, TimeZone};
use pendientes_core::correo::CorreoEntrante;
use pendientes_core::modelo::Categoria;
use pendientes_core::reglas::{DatoExtraido, MotorReglas};

fn correo(remitente: &str, asunto: &str, cuerpo: Option<&str>, fecha: &str) -> CorreoEntrante {
    let d = NaiveDate::parse_from_str(fecha, "%Y-%m-%d").unwrap();
    let t = Local
        .from_local_datetime(&d.and_hms_opt(12, 0, 0).unwrap())
        .unwrap();
    CorreoEntrante {
        id: "x".into(),
        remitente: remitente.into(),
        asunto: asunto.into(),
        fecha: t.timestamp(),
        cuerpo: cuerpo.map(Into::into),
        adelanto: String::new(),
    }
}

fn motor(toml: &str) -> MotorReglas {
    MotorReglas::desde_toml(toml).expect("reglas válidas")
}

fn error(toml: &str) -> String {
    match MotorReglas::desde_toml(toml) {
        Ok(_) => panic!("debía fallar"),
        Err(e) => e.to_string(),
    }
}

fn dia(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

#[test]
fn categoria_e_importante_se_copian() {
    let m = motor(
        r#"[[regla]]
id = "pago"
asunto = ["estado de cuenta"]
categoria = "pago"
importante = true"#,
    );
    let c = &m.evaluar(&correo("a@b.mx", "Tu estado de cuenta", None, "2026-12-20"))[0];
    assert_eq!(c.categoria, Categoria::Pago);
    assert!(c.importante);
}

#[test]
fn sin_categoria_es_postulacion() {
    let m = motor(
        r#"[[regla]]
id = "post"
asunto = ["postulacion"]
estado = "Postulado""#,
    );
    let c = &m.evaluar(&correo("a@b.mx", "Tu postulación", None, "2026-12-20"))[0];
    assert_eq!(c.categoria, Categoria::Postulacion);
    assert!(!c.importante);
}

#[test]
fn extraer_conserva_mayusculas() {
    let m = motor(
        r#"[[regla]]
id = "envio"
asunto = ["paquete"]
categoria = "paquete"
[[regla.extraer]]
etiqueta = "Guía"
campo = "cuerpo"
patron = 'numero de guia:\s*(?P<valor>\w+)'"#,
    );
    let c = &m.evaluar(&correo(
        "a@b.mx",
        "Tu paquete",
        Some("Tu Número de guía: 7H2K9QX llega mañana"),
        "2026-12-20",
    ))[0];
    assert_eq!(
        c.datos,
        vec![DatoExtraido {
            etiqueta: "Guía".into(),
            valor: "7H2K9QX".into()
        }]
    );
}

#[test]
fn extraer_monto_del_asunto() {
    let m = motor(
        r#"[[regla]]
id = "pago"
asunto = ["pago minimo"]
categoria = "pago"
extraer = [{ etiqueta = "Monto", campo = "asunto", patron = 'pago minimo de (?P<valor>\$[\d,.]+)' }]"#,
    );
    let c = &m.evaluar(&correo(
        "a@b.mx",
        "Tu Pago mínimo de $1,150.00 vence pronto",
        None,
        "2026-12-20",
    ))[0];
    assert_eq!(c.datos[0].valor, "$1,150.00");
}

#[test]
fn limite_desde_cuerpo() {
    let m = motor(
        r#"[[regla]]
id = "pago"
asunto = ["estado de cuenta"]
categoria = "pago"
limite = { campo = "cuerpo", patron = '(?m)fecha limite de pago:?\s*(?P<fecha>.+)$' }"#,
    );
    let c = &m.evaluar(&correo(
        "a@b.mx",
        "Estado de cuenta",
        Some("Hola\nFecha límite de pago: 5 de enero de 2027\nGracias"),
        "2026-12-20",
    ))[0];
    assert_eq!(c.limite, Some(dia("2027-01-05")));
}

#[test]
fn necesita_cuerpo_si_extrae_del_cuerpo() {
    let m = motor(
        r#"[[regla]]
id = "envio"
remitentes = ["envios.mx"]
categoria = "paquete"
extraer = [{ etiqueta = "Guía", campo = "cuerpo", patron = 'guia (?P<valor>\w+)' }]"#,
    );
    assert!(m.necesita_cuerpo("x@envios.mx", "Hola"));
    assert!(!m.necesita_cuerpo("x@otro.mx", "Hola"));
}

#[test]
fn categoria_desconocida_es_error() {
    let e = error("[[regla]]\nid = \"r1\"\nasunto = [\"x\"]\ncategoria = \"compras\"");
    assert!(
        e.contains("r1") && e.contains("categoría desconocida"),
        "{e}"
    );
}

#[test]
fn extraer_sin_grupo_valor_es_error() {
    let e = error(
        "[[regla]]\nid = \"r2\"\nasunto = [\"x\"]\ncategoria = \"pago\"\nextraer = [{ etiqueta = \"M\", campo = \"asunto\", patron = 'x (\\d+)' }]",
    );
    assert!(
        e.contains("r2") && e.contains("necesita el grupo (?P<valor>…)"),
        "{e}"
    );
}

#[test]
fn limite_sin_grupo_fecha_es_error() {
    let e = error(
        "[[regla]]\nid = \"r3\"\nasunto = [\"x\"]\ncategoria = \"pago\"\nlimite = { campo = \"asunto\", patron = 'x (.+)' }",
    );
    assert!(
        e.contains("r3") && e.contains("necesita el grupo (?P<fecha>…)"),
        "{e}"
    );
}

#[test]
fn estado_con_categoria_es_error() {
    let e = error(
        "[[regla]]\nid = \"r4\"\nasunto = [\"x\"]\ncategoria = \"pago\"\nestado = \"Postulado\"",
    );
    assert!(
        e.contains("r4") && e.contains("estado solo en reglas de postulaciones"),
        "{e}"
    );
}
