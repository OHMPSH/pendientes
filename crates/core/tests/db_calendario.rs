//! Pruebas de los calendarios por cuenta y sus eventos.

use pendientes_core::Error;
use pendientes_core::calendario::{CalendarioRemoto, EventoRemoto};
use pendientes_core::db::Db;

const AHORA: i64 = 1_797_000_000;

fn remoto(id: &str, nombre: &str, elegido: bool) -> CalendarioRemoto {
    CalendarioRemoto {
        google_id: id.into(),
        nombre: nombre.into(),
        elegido,
    }
}

fn evento(uid: &str, titulo: &str, inicio: &str) -> (EventoRemoto, bool) {
    let e = EventoRemoto {
        uid: uid.into(),
        titulo: titulo.into(),
        inicio: format!("{inicio}T10:00:00"),
        fin: format!("{inicio}T11:00:00"),
        todo_el_dia: false,
        ubicacion: String::new(),
        enlace: String::new(),
    };
    (e, false)
}

/// Base con una cuenta de trabajo y una personal, cada una con un calendario visible.
fn base() -> (Db, i64, i64) {
    let db = Db::en_memoria().unwrap();
    let t = db.asegurar_cuenta("Trabajo", "t@x.com", "#1").unwrap();
    let p = db.asegurar_cuenta("Personal", "p@x.com", "#2").unwrap();
    let ct = db
        .guardar_calendarios(t, "trabajo", &[remoto("t", "Principal", true)])
        .unwrap()[0]
        .id;
    let cp = db
        .guardar_calendarios(p, "personal", &[remoto("p", "Mío", true)])
        .unwrap()[0]
        .id;
    (db, ct, cp)
}

fn titulos(db: &Db) -> Vec<String> {
    let e = db.eventos_calendario().unwrap();
    e.into_iter().map(|e| e.titulo).collect()
}

#[test]
fn calendario_nuevo_toma_grupo_y_visible_de_google() {
    let db = Db::en_memoria().unwrap();
    let c = db.asegurar_cuenta("Personal", "p@x.com", "#1").unwrap();
    db.guardar_calendarios(
        c,
        "personal",
        &[remoto("a", "Mío", true), remoto("b", "Festivos", false)],
    )
    .unwrap();
    let l = db.calendarios().unwrap();
    assert_eq!(l.len(), 2);
    assert_eq!(
        (l[0].nombre.as_str(), l[0].grupo.as_str(), l[0].visible),
        ("Mío", "personal", true)
    );
    assert_eq!(
        (l[0].cuenta.as_str(), l[0].correo.as_str()),
        ("Personal", "p@x.com")
    );
    assert!(!l[1].visible);
}

#[test]
fn volver_a_guardar_respeta_grupo_y_visible() {
    let (db, ct, _) = base();
    db.configurar_calendario(ct, "postulaciones", false)
        .unwrap();
    let cuenta = db.calendarios().unwrap()[0].cuenta_id;
    let l = db
        .guardar_calendarios(cuenta, "trabajo", &[remoto("t", "Otro nombre", true)])
        .unwrap();
    assert_eq!(l[0].id, ct);
    assert_eq!(
        (l[0].nombre.as_str(), l[0].grupo.as_str(), l[0].visible),
        ("Otro nombre", "postulaciones", false)
    );
}

#[test]
fn calendario_borrado_en_google_se_lleva_sus_eventos() {
    let (db, ct, cp) = base();
    db.reemplazar_eventos(ct, &[evento("a", "Junta", "2026-12-20")], AHORA)
        .unwrap();
    db.reemplazar_eventos(cp, &[evento("b", "Cena", "2026-12-21")], AHORA)
        .unwrap();
    let cuenta = db.calendarios().unwrap()[0].cuenta_id;
    let l = db
        .guardar_calendarios(cuenta, "trabajo", &[remoto("nuevo", "Nuevo", true)])
        .unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(titulos(&db), ["Cena"]);
}

#[test]
fn reemplazar_quita_los_que_ya_no_estan() {
    let (db, ct, _) = base();
    let antes = [
        evento("a", "A", "2026-12-20"),
        evento("b", "B", "2026-12-21"),
    ];
    db.reemplazar_eventos(ct, &antes, AHORA).unwrap();
    db.reemplazar_eventos(ct, &[evento("b", "B", "2026-12-23")], AHORA)
        .unwrap();
    let e = db.eventos_calendario().unwrap();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].inicio, "2026-12-23T10:00:00");
}

#[test]
fn reemplazar_no_toca_otro_calendario() {
    let (db, ct, cp) = base();
    db.reemplazar_eventos(cp, &[evento("p", "Cena", "2026-12-21")], AHORA)
        .unwrap();
    db.reemplazar_eventos(ct, &[], AHORA).unwrap();
    assert_eq!(titulos(&db), ["Cena"]);
}

#[test]
fn evento_repetido_guarda_cada_dia() {
    let (db, ct, _) = base();
    let e = [
        evento("a", "Clase", "2026-12-20"),
        evento("a", "Clase", "2026-12-27"),
    ];
    db.reemplazar_eventos(ct, &e, AHORA).unwrap();
    assert_eq!(titulos(&db), ["Clase", "Clase"]);
    // Si Google repitiera uno (cambio entre páginas), se guarda una vez.
    let doble = [e[0].clone(), e[0].clone()];
    db.reemplazar_eventos(ct, &doble, AHORA).unwrap();
    assert_eq!(titulos(&db), ["Clase"]);
}

#[test]
fn misma_invitacion_en_dos_cuentas_sale_una_vez() {
    let (db, ct, cp) = base();
    for c in [cp, ct] {
        db.reemplazar_eventos(c, &[evento("x", "Junta", "2026-12-20")], AHORA)
            .unwrap();
    }
    let e = db.eventos_calendario().unwrap();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].grupo, "trabajo");
    // Con el de trabajo oculto, sale el personal.
    db.configurar_calendario(ct, "trabajo", false).unwrap();
    assert_eq!(db.eventos_calendario().unwrap()[0].grupo, "personal");
}

#[test]
fn postulacion_gana_al_grupo_del_calendario() {
    let (db, _, cp) = base();
    let (e, _) = evento("x", "Entrevista", "2026-12-20");
    db.reemplazar_eventos(cp, &[(e, true)], AHORA).unwrap();
    assert_eq!(db.eventos_calendario().unwrap()[0].grupo, "postulaciones");
}

#[test]
fn oculto_y_cuenta_quitada_no_salen() {
    let (db, ct, cp) = base();
    db.reemplazar_eventos(ct, &[evento("a", "Junta", "2026-12-20")], AHORA)
        .unwrap();
    db.reemplazar_eventos(cp, &[evento("b", "Cena", "2026-12-21")], AHORA)
        .unwrap();
    db.configurar_calendario(ct, "trabajo", false).unwrap();
    assert_eq!(titulos(&db), ["Cena"]);
    db.quitar_cuenta("p@x.com").unwrap();
    assert!(titulos(&db).is_empty());
    assert_eq!(db.calendarios().unwrap().len(), 1);
    db.asegurar_cuenta("Personal", "p@x.com", "#2").unwrap();
    assert_eq!(titulos(&db), ["Cena"]);
}

#[test]
fn grupo_desconocido_es_error() {
    let (db, ct, _) = base();
    assert!(db.configurar_calendario(ct, "familia", true).is_err());
    assert!(matches!(
        db.configurar_calendario(999, "personal", true),
        Err(Error::NoExiste(_))
    ));
}

#[test]
fn copiar_calendarios_con_otros_ids() {
    let (vieja, ct, _) = base();
    vieja
        .configurar_calendario(ct, "postulaciones", false)
        .unwrap();
    vieja.quitar_cuenta("p@x.com").unwrap();
    let nueva = Db::en_memoria().unwrap();
    // Otro orden de alta: los ids de cuenta cambian.
    nueva.asegurar_cuenta("Personal", "p@x.com", "#2").unwrap();
    nueva.asegurar_cuenta("Trabajo", "t@x.com", "#1").unwrap();
    nueva
        .copiar_calendarios(&vieja.todos_los_calendarios().unwrap())
        .unwrap();
    let l = nueva.calendarios().unwrap();
    let t = l.iter().find(|c| c.correo == "t@x.com").unwrap();
    assert_eq!((t.grupo.as_str(), t.visible), ("postulaciones", false));
    // También los de una cuenta quitada, por si se vuelve a conectar.
    assert!(l.iter().any(|c| c.correo == "p@x.com"));
}

#[test]
fn solo_reconoce_enlaces_guardados() {
    let (db, ct, _) = base();
    let (mut e, _) = evento("a", "Junta", "2026-12-20");
    e.enlace = "https://calendar.google.com/a".into();
    db.reemplazar_eventos(ct, &[(e, false)], AHORA).unwrap();
    assert!(
        db.es_enlace_de_evento("https://calendar.google.com/a")
            .unwrap()
    );
    assert!(!db.es_enlace_de_evento("https://malo.example").unwrap());
    assert!(!db.es_enlace_de_evento("").unwrap());
}
