//! Pruebas de las consultas que alimentan la app (resumen y contadores).

use pendientes_core::consultas::{contadores, contadores_vista, resumen};
use pendientes_core::db::{Db, DeseoGuardar, HabitoGuardar, NuevoEvento, PendienteGuardar};
use pendientes_core::modelo::{Estado, FilaDatos};
use pendientes_core::trabajo;

const AHORA: i64 = 1_797_000_000;
const HOY: &str = "2026-12-18"; // viernes

fn fila(n: u32, puesto: &str, estado: &str, activa: bool) -> FilaDatos {
    FilaDatos {
        fila: n,
        activa,
        puesto: puesto.into(),
        empresa: "Ondas del Valle".into(),
        plataforma: "OCC".into(),
        estado: estado.into(),
        notas: String::new(),
        sueldo: String::new(),
    }
}

fn evento(gmail: &str, asunto: &str, resultado: &str) -> NuevoEvento {
    NuevoEvento {
        gmail_id: gmail.into(),
        remitente: "avisos@ejemplo.mx".into(),
        asunto: asunto.into(),
        fecha: AHORA,
        extracto: String::new(),
        reglas: String::new(),
        resultado: resultado.into(),
        vacante_id: None,
        puesto: String::new(),
        empresa: String::new(),
        ..Default::default()
    }
}

fn pendiente(titulo: &str, limite: Option<&str>, prioridad: u8, lista: &str) -> PendienteGuardar {
    PendienteGuardar {
        id: None,
        titulo: titulo.into(),
        notas: String::new(),
        fecha_limite: limite.map(Into::into),
        prioridad,
        hecho: false,
        lista: lista.into(),
    }
}

#[test]
fn resumen_cuenta_por_estado_solo_activas() {
    let db = Db::en_memoria().unwrap();
    db.sincronizar_vacantes(
        &[
            fila(2, "Ingeniero RF", "Postulado", true),
            fila(3, "Técnico de redes", "Postulado", true),
            fila(4, "Analista NOC", "CV Visto", true),
            fila(5, "Soporte TI", "Rechazado", false),
        ],
        AHORA,
    )
    .unwrap();
    let r = resumen(&db, HOY).unwrap();
    assert_eq!(r.activas, 3);
    assert_eq!(r.cerradas, 1);
    assert_eq!(r.por_estado.get("Postulado"), Some(&2));
    assert_eq!(r.por_estado.get("CV Visto"), Some(&1));
    assert_eq!(r.por_estado.get("Rechazado"), None);
}

#[test]
fn recientes_ordenados_del_mas_nuevo() {
    let db = Db::en_memoria().unwrap();
    db.sincronizar_vacantes(
        &[
            fila(2, "Ingeniero RF", "Postulado", true),
            fila(3, "Analista NOC", "Postulado", true),
        ],
        AHORA,
    )
    .unwrap();
    let v = db.vacantes().unwrap();
    db.aplicar_estado(v[0].id, Estado::CvVisto, "correo", None, AHORA)
        .unwrap();
    db.aplicar_estado(v[1].id, Estado::EnProceso, "correo", None, AHORA + 60)
        .unwrap();
    let r = resumen(&db, HOY).unwrap();
    assert_eq!(r.recientes[0].puesto, "Analista NOC");
    assert_eq!(r.recientes[0].nuevo, "En proceso");
    assert_eq!(r.recientes[0].anterior.as_deref(), Some("Postulado"));
    assert_eq!(r.recientes[1].puesto, "Ingeniero RF");
}

#[test]
fn resumen_separa_vencidos_y_evaluaciones() {
    let db = Db::en_memoria().unwrap();
    db.guardar_pendiente(&pendiente("Vencido", Some("2026-12-16"), 1, "Casa"), AHORA)
        .unwrap();
    db.guardar_pendiente(
        &pendiente("Test de inglés", Some("2026-12-20"), 3, "Trabajo"),
        AHORA,
    )
    .unwrap();
    let r = resumen(&db, HOY).unwrap();
    assert_eq!(r.vencidos.len(), 1);
    assert_eq!(r.vencidos[0].titulo, "Vencido");
    assert_eq!(r.evaluaciones.len(), 1);
    assert_eq!(r.evaluaciones[0].titulo, "Test de inglés");
}

#[test]
fn contadores_pendientes_incluye_vencidos_y_hoy() {
    let db = Db::en_memoria().unwrap();
    db.guardar_pendiente(&pendiente("Ayer", Some("2026-12-17"), 1, "Casa"), AHORA)
        .unwrap();
    db.guardar_pendiente(&pendiente("Hoy", Some(HOY), 1, "Casa"), AHORA)
        .unwrap();
    db.guardar_pendiente(&pendiente("Mañana", Some("2026-12-19"), 1, "Casa"), AHORA)
        .unwrap();
    db.guardar_pendiente(&pendiente("Sin fecha", None, 1, "Casa"), AHORA)
        .unwrap();
    db.insertar_evento(&evento("g1", "¿Es esta vacante?", "revisar"), AHORA)
        .unwrap();
    let c = contadores(&db, HOY).unwrap();
    assert_eq!(c["pendientes"], 2);
    assert_eq!(c["postulaciones"], 1);
    assert_eq!(c["correo"], 0);
}

#[test]
fn contadores_vista_correo_por_categoria_y_cuenta() {
    let db = Db::en_memoria().unwrap();
    let cuenta = db
        .asegurar_cuenta("Personal", "tu.personal@ejemplo.mx", "")
        .unwrap();
    let a = db
        .insertar_evento(&evento("g1", "Recibo de luz", "ok"), AHORA)
        .unwrap();
    let b = db
        .insertar_evento(&evento("g2", "Tu paquete", "ok"), AHORA)
        .unwrap();
    db.fijar_dato_correo(a, "pago", Some("2026-12-22"), true)
        .unwrap();
    db.fijar_dato_correo(b, "paquete", None, false).unwrap();
    db.asignar_cuenta_correo(a, cuenta).unwrap();
    db.asignar_cuenta_correo(b, cuenta).unwrap();
    db.leer_correo(b).unwrap();

    let n = contadores_vista(&db, "correo", HOY).unwrap();
    assert_eq!(n["importante"], 1);
    assert_eq!(n["pago"], 1);
    assert_eq!(n["paquete"], 1);
    assert_eq!(n[&format!("cuenta-{cuenta}")], 1);
    assert_eq!(contadores(&db, HOY).unwrap()["correo"], 1);
}

#[test]
fn contadores_vista_pendientes_deseos_y_rutina() {
    let db = Db::en_memoria().unwrap();
    db.guardar_pendiente(&pendiente("Alta", Some("2026-12-20"), 3, "Trabajo"), AHORA)
        .unwrap();
    db.guardar_pendiente(&pendiente("Hoy", Some(HOY), 1, "Casa"), AHORA)
        .unwrap();
    let p = contadores_vista(&db, "pendientes", HOY).unwrap();
    assert_eq!(
        (p["todos"], p["hoy"], p["programados"], p["alta"]),
        (2, 1, 2, 1)
    );
    assert_eq!((p["Trabajo"], p["Casa"]), (1, 1));

    let deseo = |tipo: &str, cumplido| DeseoGuardar {
        id: None,
        nombre: "x".into(),
        tipo: tipo.into(),
        precio: None,
        enlace: String::new(),
        prioridad: 1,
        nota: String::new(),
        cumplido,
    };
    db.guardar_deseo(&deseo("viaje", false), AHORA).unwrap();
    db.guardar_deseo(&deseo("meta", true), AHORA).unwrap();
    let d = contadores_vista(&db, "deseos", HOY).unwrap();
    assert_eq!((d["todos"], d["viaje"], d["cumplidos"]), (1, 1, 1));

    // Viernes = 5: toca el primero, no el segundo.
    for dias in [vec![1, 3, 5], vec![0, 6]] {
        let h = HabitoGuardar {
            id: None,
            nombre: "h".into(),
            dias,
            hora: None,
            color: String::new(),
        };
        db.guardar_habito(&h, AHORA).unwrap();
    }
    let r = contadores_vista(&db, "rutina", HOY).unwrap();
    assert_eq!((r["hoy"], r["habitos"]), (1, 2));
}

#[test]
fn historial_trae_asunto_del_correo() {
    let db = Db::en_memoria().unwrap();
    db.sincronizar_vacantes(&[fila(2, "Ingeniero RF", "Postulado", true)], AHORA)
        .unwrap();
    let v = db.vacantes().unwrap()[0].id;
    let ev = db
        .insertar_evento(&evento("g1", "Tu CV fue visto", "ok"), AHORA)
        .unwrap();
    db.aplicar_estado(v, Estado::CvVisto, "correo", Some(ev), AHORA)
        .unwrap();
    let h = db.historial(v).unwrap();
    let ultimo = h.last().unwrap();
    assert_eq!(ultimo.detalle, "Tu CV fue visto");
    assert!(ultimo.fecha.starts_with("20"));
}

#[test]
fn dia_local_tiene_formato_iso() {
    let d = pendientes_core::tiempo::dia_local();
    assert_eq!(d.len(), 10);
    assert_eq!(&d[4..5], "-");
}

#[test]
fn con_trabajo_solo_se_ven_las_postulaciones_que_pagan_mas() {
    let db = Db::en_memoria().unwrap();
    let mut filas = [
        fila(2, "Paga más", "Postulado", true),
        fila(3, "Paga igual", "Postulado", true),
        fila(4, "No lo dice", "Postulado", true),
        fila(5, "Pagaba más", "Rechazado", false),
    ];
    for (f, sueldo) in filas
        .iter_mut()
        .zip(["$18,000–$25,000", "$20,000", "A convenir", "$30,000"])
    {
        f.sueldo = sueldo.into();
    }
    db.sincronizar_vacantes(&filas, AHORA).unwrap();
    for v in db.vacantes().unwrap() {
        db.aplicar_estado(v.id, Estado::CvVisto, "correo", None, AHORA)
            .unwrap();
    }
    let r = resumen(&db, HOY).unwrap();
    assert_eq!((r.con_trabajo, r.activas, r.cerradas), (false, 3, 1));
    assert_eq!(r.recientes.len(), 3);

    let p = trabajo::Preferencias {
        con_trabajo: true,
        sueldo_minimo: Some(2_000_000),
        dias_sin_respuesta: 30,
    };
    trabajo::guardar_preferencias(&db, &p).unwrap();
    let r = resumen(&db, HOY).unwrap();
    assert_eq!((r.con_trabajo, r.activas, r.cerradas), (true, 1, 1));
    assert_eq!(r.recientes.len(), 1);
    assert_eq!(r.recientes[0].puesto, "Paga más");
    let n = contadores_vista(&db, "postulaciones", HOY).unwrap();
    assert_eq!((n["activas"], n["todas"]), (1, 2));
}
