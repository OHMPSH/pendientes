//! Pruebas de la migración 003 y de las tablas del centro personal.

use std::thread;
use std::time::Duration;

use pendientes_core::db::{Db, DeseoGuardar, HabitoGuardar, NuevoEvento, PendienteGuardar};

const AHORA: i64 = 1_797_000_000;

fn evento(gmail: &str, asunto: &str) -> NuevoEvento {
    NuevoEvento {
        gmail_id: gmail.into(),
        remitente: "avisos@ejemplo.mx".into(),
        asunto: asunto.into(),
        fecha: AHORA,
        extracto: String::new(),
        reglas: String::new(),
        resultado: "ok".into(),
        vacante_id: None,
        puesto: String::new(),
        empresa: String::new(),
    }
}

fn pendiente(titulo: &str) -> PendienteGuardar {
    PendienteGuardar {
        id: None,
        titulo: titulo.into(),
        notas: String::new(),
        fecha_limite: Some("2026-12-20".into()),
        prioridad: 2,
        hecho: false,
        lista: "Casa".into(),
    }
}

#[test]
fn migra_bases_v2_a_v3() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("v2.db");
    {
        // Base como la dejó la Fase 2: migraciones 001 y 002.
        let conn = rusqlite::Connection::open(&ruta).unwrap();
        conn.execute_batch(include_str!("../src/db/sql/001_inicial.sql"))
            .unwrap();
        conn.execute_batch(include_str!("../src/db/sql/002_captura.sql"))
            .unwrap();
        conn.pragma_update(None, "user_version", 2).unwrap();
        conn.execute(
            "INSERT INTO pendientes (titulo, origen, creado_en) VALUES ('viejo', 'correo', 'x')",
            [],
        )
        .unwrap();
    }
    let db = Db::abrir(&ruta).unwrap();
    assert_eq!(db.version().unwrap(), 4);
    let p = db.pendientes().unwrap();
    assert_eq!(p.len(), 1);
    // Los pendientes viejos del motor son de postulaciones: van a Trabajo.
    assert_eq!(p[0].lista, "Trabajo");
    assert!(db.correos().unwrap().is_empty());
}

#[test]
fn pendiente_ida_y_vuelta() {
    let db = Db::en_memoria().unwrap();
    let id = db
        .guardar_pendiente(&pendiente("Lavar el coche"), AHORA)
        .unwrap();
    let mut editado = pendiente("Lavar el coche y aspirar");
    editado.id = Some(id);
    editado.hecho = true;
    assert_eq!(db.guardar_pendiente(&editado, AHORA).unwrap(), id);

    let p = db.pendientes().unwrap();
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].titulo, "Lavar el coche y aspirar");
    assert_eq!(p[0].lista, "Casa");
    assert_eq!(p[0].fecha_limite.as_deref(), Some("2026-12-20"));
    assert_eq!(p[0].origen, "manual");
    assert!(p[0].hecho);
    assert_eq!(db.pendientes_abiertos().unwrap(), 0);
}

#[test]
fn pendiente_de_correo_toma_asunto_y_limite() {
    let db = Db::en_memoria().unwrap();
    let ev = db
        .insertar_evento(&evento("g1", "Tu recibo de luz"), AHORA)
        .unwrap();
    db.fijar_dato_correo(ev, "pago", Some("2026-12-22"), true)
        .unwrap();

    let id = db.pendiente_de_correo(ev, AHORA).unwrap();
    let p = db
        .pendientes()
        .unwrap()
        .into_iter()
        .find(|p| p.id == id)
        .unwrap();
    assert_eq!(p.titulo, "Tu recibo de luz");
    assert_eq!(p.fecha_limite.as_deref(), Some("2026-12-22"));
    assert_eq!(p.lista, "Personal");
    assert_eq!(p.origen, "correo");
}

#[test]
fn correo_se_lee_y_se_atiende() {
    let db = Db::en_memoria().unwrap();
    let cuenta = db
        .asegurar_cuenta("Trabajo", "tu.trabajo@ejemplo.mx", "#b7a6d9")
        .unwrap();
    let ev = db
        .insertar_evento(&evento("g2", "Entrevista"), AHORA)
        .unwrap();
    db.asignar_cuenta_correo(ev, cuenta).unwrap();
    db.leer_correo(ev).unwrap();
    db.atender_correo(ev, true).unwrap();

    let c = &db.correos().unwrap()[0];
    assert_eq!(c.cuenta_id, Some(cuenta));
    assert_eq!(c.categoria, "postulacion");
    assert!(c.leido && c.atendido);
    assert_eq!(c.datos, "[]");
}

#[test]
fn marcar_habito_alterna() {
    let db = Db::en_memoria().unwrap();
    let id = db
        .guardar_habito(
            &HabitoGuardar {
                id: None,
                nombre: "Leer 20 páginas".into(),
                dias: vec![1, 3, 5],
                hora: Some("21:00".into()),
                color: String::new(),
            },
            AHORA,
        )
        .unwrap();
    assert!(db.marcar_habito(id, "2026-12-18").unwrap());
    assert_eq!(db.habitos().unwrap()[0].hechos, vec!["2026-12-18"]);
    assert_eq!(db.habitos().unwrap()[0].dias, vec![1, 3, 5]);
    assert!(!db.marcar_habito(id, "2026-12-18").unwrap());
    assert!(db.habitos().unwrap()[0].hechos.is_empty());
}

#[test]
fn deseo_sin_precio() {
    let db = Db::en_memoria().unwrap();
    let id = db
        .guardar_deseo(
            &DeseoGuardar {
                id: None,
                nombre: "Correr un 10K".into(),
                tipo: "meta".into(),
                precio: None,
                enlace: String::new(),
                prioridad: 1,
                nota: String::new(),
                cumplido: false,
            },
            AHORA,
        )
        .unwrap();
    let d = &db.deseos().unwrap()[0];
    assert_eq!(d.id, id);
    assert_eq!(d.precio, None);
    assert_eq!(d.tipo, "meta");
}

#[test]
fn asegurar_cuenta_no_duplica() {
    let db = Db::en_memoria().unwrap();
    let a = db
        .asegurar_cuenta("Trabajo", "tu.trabajo@ejemplo.mx", "#b7a6d9")
        .unwrap();
    let b = db
        .asegurar_cuenta("Otro nombre", "tu.trabajo@ejemplo.mx", "#000")
        .unwrap();
    assert_eq!(a, b);
    assert_eq!(db.cuentas().unwrap().len(), 1);
}

#[test]
fn ajuste_por_defecto_none() {
    let db = Db::en_memoria().unwrap();
    assert_eq!(db.ajuste("hora_resumen").unwrap(), None);
    db.fijar_ajuste("hora_resumen", "08:00").unwrap();
    assert_eq!(db.ajuste("hora_resumen").unwrap().as_deref(), Some("08:00"));
    // Se guarda con prefijo para no chocar con las claves del motor.
    assert_eq!(
        db.meta_leer("app.hora_resumen").unwrap().as_deref(),
        Some("08:00")
    );
}

#[test]
fn escritura_espera_si_hay_bloqueo() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("compartida.db");
    Db::abrir(&ruta).unwrap();

    // Otra conexión (como el motor) toma el candado de escritura un momento.
    let ruta2 = ruta.clone();
    let (listo_tx, listo_rx) = std::sync::mpsc::channel();
    let hilo = thread::spawn(move || {
        let conn = rusqlite::Connection::open(&ruta2).unwrap();
        conn.execute_batch("BEGIN IMMEDIATE").unwrap();
        listo_tx.send(()).unwrap();
        thread::sleep(Duration::from_millis(500));
        conn.execute_batch("COMMIT").unwrap();
    });
    listo_rx.recv().unwrap();

    let db = Db::abrir(&ruta).unwrap();
    assert!(db.guardar_pendiente(&pendiente("Esperar"), AHORA).is_ok());
    hilo.join().unwrap();
}
