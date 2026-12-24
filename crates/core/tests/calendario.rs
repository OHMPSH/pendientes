//! Pruebas de la lectura del calendario de una cuenta.

use pendientes_core::calendario::{CalendarioRemoto, EventoRemoto, FuenteCalendario, sincronizar};
use pendientes_core::db::{Cuenta, Db};
use pendientes_core::reglas::MotorReglas;
use pendientes_core::{Error, Resultado};

const AHORA: i64 = 1_797_000_000;
const DIA: i64 = 86_400;

struct Falsa {
    calendarios: Vec<(&'static str, bool)>,
    titulo: &'static str,
    /// Calendario que falla al leerse.
    falla: &'static str,
    /// Cada consulta de eventos: calendario, desde y hasta.
    pedidos: Vec<(String, i64, i64)>,
}

fn falsa(calendarios: &[(&'static str, bool)], titulo: &'static str) -> Falsa {
    Falsa {
        calendarios: calendarios.to_vec(),
        titulo,
        falla: "",
        pedidos: Vec::new(),
    }
}

impl FuenteCalendario for Falsa {
    fn calendarios(&mut self) -> Resultado<Vec<CalendarioRemoto>> {
        let uno = |(id, elegido): &(&str, bool)| CalendarioRemoto {
            google_id: id.to_string(),
            nombre: id.to_string(),
            elegido: *elegido,
        };
        Ok(self.calendarios.iter().map(uno).collect())
    }
    fn eventos(&mut self, id: &str, desde: i64, hasta: i64) -> Resultado<Vec<EventoRemoto>> {
        self.pedidos.push((id.into(), desde, hasta));
        if id == self.falla {
            return Err(Error::Google("no encontrado".into()));
        }
        Ok(vec![EventoRemoto {
            uid: id.into(),
            titulo: self.titulo.into(),
            inicio: "2026-12-20T10:00:00".into(),
            fin: "2026-12-20T11:00:00".into(),
            todo_el_dia: false,
            ubicacion: String::new(),
            enlace: String::new(),
        }])
    }
}

fn base() -> (Db, Cuenta) {
    let db = Db::en_memoria().unwrap();
    db.asegurar_cuenta("Cuenta", "a@x.com", "").unwrap();
    let c = db.cuentas().unwrap().remove(0);
    (db, c)
}

fn reglas(texto: &str) -> MotorReglas {
    MotorReglas::desde_toml(texto).unwrap()
}

#[test]
fn ventana_60_antes_180_despues() {
    let (db, c) = base();
    let mut f = falsa(&[("a", true)], "Cena");
    let n = sincronizar(&db, &reglas(""), &c, false, &mut f, AHORA).unwrap();
    assert_eq!(n, 1);
    assert_eq!(
        f.pedidos,
        [("a".to_string(), AHORA - 60 * DIA, AHORA + 180 * DIA)]
    );
}

#[test]
fn grupo_inicial_segun_cuenta() {
    for (trabajo, grupo) in [(true, "trabajo"), (false, "personal")] {
        let (db, c) = base();
        let mut f = falsa(&[("a", true)], "Cena");
        sincronizar(&db, &reglas(""), &c, trabajo, &mut f, AHORA).unwrap();
        assert_eq!(db.eventos_calendario().unwrap()[0].grupo, grupo);
    }
}

#[test]
fn solo_lee_los_visibles() {
    let (db, c) = base();
    let mut f = falsa(&[("a", false), ("b", true)], "Cena");
    sincronizar(&db, &reglas(""), &c, false, &mut f, AHORA).unwrap();
    assert_eq!(f.pedidos.len(), 1);
    assert_eq!(f.pedidos[0].0, "b");
}

#[test]
fn un_calendario_con_error_no_detiene_los_demas() {
    let (db, c) = base();
    let mut f = falsa(&[("a", true), ("b", true)], "Cena");
    f.falla = "a";
    assert!(sincronizar(&db, &reglas(""), &c, false, &mut f, AHORA).is_err());
    assert_eq!(db.eventos_calendario().unwrap().len(), 1);
}

#[test]
fn entrevista_va_a_postulaciones() {
    let (db, c) = base();
    let mut f = falsa(&[("a", true)], "Segunda ENTREVISTA técnica");
    let r = reglas(include_str!("../../../reglas.toml"));
    sincronizar(&db, &r, &c, false, &mut f, AHORA).unwrap();
    assert_eq!(db.eventos_calendario().unwrap()[0].grupo, "postulaciones");
}

#[test]
fn sin_seccion_usa_la_lista_por_defecto() {
    let r = reglas("");
    for si in [
        "Entrevistas de hoy",
        "Evaluación psicométrica",
        "Llamada con reclutadora",
    ] {
        assert!(r.es_postulacion_en_calendario(si), "{si}");
    }
    for no in ["Preentrevista", "Cena de Navidad", ""] {
        assert!(!r.es_postulacion_en_calendario(no), "{no}");
    }
    let propia = reglas("[calendario]\npostulaciones = [\"Médico\"]");
    assert!(propia.es_postulacion_en_calendario("Cita con el medico"));
    assert!(!propia.es_postulacion_en_calendario("Entrevista"));
}
