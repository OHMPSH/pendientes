//! Pruebas de la migración 003 y de las tablas del centro personal.

use std::thread;
use std::time::Duration;

use pendientes_core::Error;
use pendientes_core::db::{
    Db, DeseoGuardar, HabitoGuardar, NuevoEvento, PendienteCorreo, PendienteGuardar,
};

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
        ..Default::default()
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
    assert_eq!(db.version().unwrap(), 10);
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
    assert_eq!(p.evento_id, Some(ev));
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

#[test]
fn asegurar_cuenta_reactiva_sin_duplicar() {
    let db = Db::en_memoria().unwrap();
    let id = db.asegurar_cuenta("Personal", "a@x.com", "").unwrap();
    db.quitar_cuenta("a@x.com").unwrap();
    assert_eq!(db.asegurar_cuenta("Otro", "a@x.com", "").unwrap(), id);
    let cuentas = db.cuentas().unwrap();
    assert_eq!(cuentas.len(), 1);
    assert!(cuentas[0].activa);
    assert_eq!(cuentas[0].nombre, "Personal");
}

#[test]
fn renombrar_cuenta_cambia_el_nombre() {
    let db = Db::en_memoria().unwrap();
    db.asegurar_cuenta("Personal", "a@x.com", "").unwrap();
    db.renombrar_cuenta("a@x.com", "Banco").unwrap();
    assert_eq!(db.cuentas().unwrap()[0].nombre, "Banco");
}

#[test]
fn quitar_cuenta_inexistente_es_error() {
    let db = Db::en_memoria().unwrap();
    assert!(matches!(
        db.quitar_cuenta("nadie@x.com"),
        Err(Error::NoExiste(_))
    ));
}

#[test]
fn nombres_personales_en_orden() {
    let db = Db::en_memoria().unwrap();
    assert_eq!(db.siguiente_nombre_personal().unwrap(), "Personal");
    db.asegurar_cuenta("Trabajo", "t@x.com", "").unwrap();
    db.asegurar_cuenta("Personal", "p@x.com", "").unwrap();
    assert_eq!(db.siguiente_nombre_personal().unwrap(), "Personal 2");
}

#[test]
fn cuentas_activas_excluye_quitadas() {
    let db = Db::en_memoria().unwrap();
    db.asegurar_cuenta("Trabajo", "t@x.com", "").unwrap();
    db.asegurar_cuenta("Personal", "p@x.com", "").unwrap();
    db.quitar_cuenta("p@x.com").unwrap();
    let activas = db.cuentas_activas().unwrap();
    assert_eq!(activas.len(), 1);
    assert_eq!(activas[0].correo, "t@x.com");
}

#[test]
fn evento_guarda_cuenta_categoria_datos_y_limite() {
    let db = Db::en_memoria().unwrap();
    let cuenta = db.asegurar_cuenta("Personal", "p@x.com", "").unwrap();
    let datos = r#"[{"etiqueta":"Monto","valor":"$10"}]"#;
    db.insertar_evento(
        &NuevoEvento {
            cuenta_id: Some(cuenta),
            categoria: "pago".into(),
            datos: datos.into(),
            limite: Some("2027-01-05".into()),
            importante: true,
            ..evento("g-pago", "Estado de cuenta")
        },
        AHORA,
    )
    .unwrap();
    let c = &db.correos().unwrap()[0];
    assert_eq!(c.cuenta_id, Some(cuenta));
    assert_eq!(c.categoria, "pago");
    assert_eq!(c.datos, datos);
    assert_eq!(c.limite.as_deref(), Some("2027-01-05"));
    assert!(c.importante);
}

#[test]
fn pendiente_de_correo_personal_con_fecha() {
    let db = Db::en_memoria().unwrap();
    db.crear_pendiente(
        &PendienteCorreo {
            titulo: "Pagar tarjeta",
            notas: "Banco",
            vacante_id: None,
            evento_id: None,
            prioridad: 2,
            lista: "Personal",
            fecha_limite: Some("2027-01-05".into()),
        },
        AHORA,
    )
    .unwrap();
    let p = &db.pendientes().unwrap()[0];
    assert_eq!(p.lista, "Personal");
    assert_eq!(p.fecha_limite.as_deref(), Some("2027-01-05"));
}

#[test]
fn remitentes_sin_regla_agrupa_por_direccion() {
    let db = Db::en_memoria().unwrap();
    for (g, rem) in [
        ("s1", "Banco <avisos@banco.mx>"),
        ("s2", "Banco Avisos <avisos@banco.mx>"),
        ("s3", "tienda@x.com"),
    ] {
        db.insertar_evento(
            &NuevoEvento {
                remitente: rem.into(),
                resultado: "sin_regla".into(),
                ..evento(g, "Hola")
            },
            AHORA,
        )
        .unwrap();
    }
    assert_eq!(
        db.remitentes_sin_regla(AHORA - 10, 20).unwrap(),
        vec![
            ("avisos@banco.mx".to_string(), 2),
            ("tienda@x.com".to_string(), 1)
        ]
    );
    assert!(db.remitentes_sin_regla(AHORA + 10, 20).unwrap().is_empty());
}

#[test]
fn marca_de_sesion_caducada_se_pone_y_se_quita() {
    let db = Db::en_memoria().unwrap();
    assert!(!db.sin_sesion("a@x.com").unwrap());
    db.marcar_sin_sesion("a@x.com", true).unwrap();
    assert!(db.sin_sesion("a@x.com").unwrap());
    db.marcar_sin_sesion("a@x.com", false).unwrap();
    assert!(!db.sin_sesion("a@x.com").unwrap());
}

#[test]
fn copiar_cuentas_conserva_nombre_color_y_estado() {
    let vieja = Db::en_memoria().unwrap();
    vieja.asegurar_cuenta("Trabajo", "t@x.com", "#1").unwrap();
    vieja.asegurar_cuenta("Banco", "b@x.com", "#2").unwrap();
    vieja.asegurar_cuenta("Vieja", "v@x.com", "#3").unwrap();
    vieja.quitar_cuenta("v@x.com").unwrap();
    let nueva = Db::en_memoria().unwrap();
    nueva.copiar_cuentas(&vieja.cuentas().unwrap()).unwrap();
    let c = nueva.cuentas().unwrap();
    assert_eq!(c.len(), 3);
    assert_eq!(
        (c[1].nombre.as_str(), c[1].color.as_str(), c[1].activa),
        ("Banco", "#2", true)
    );
    assert!(!c[2].activa);
}

#[test]
fn pendiente_de_correo_no_se_duplica() {
    let db = Db::en_memoria().unwrap();
    let ev = db
        .insertar_evento(&evento("g9", "Tu recibo de luz"), AHORA)
        .unwrap();
    assert!(!db.correos().unwrap()[0].con_pendiente);

    let uno = db.pendiente_de_correo(ev, AHORA).unwrap();
    assert_eq!(db.pendiente_de_correo(ev, AHORA).unwrap(), uno);
    assert_eq!(db.pendientes().unwrap().len(), 1);
    assert!(db.correos().unwrap()[0].con_pendiente);

    // Al eliminarlo, el correo se puede volver a convertir.
    db.eliminar_pendiente(uno).unwrap();
    assert!(!db.correos().unwrap()[0].con_pendiente);
}

#[test]
fn eliminar_quita_solo_lo_pedido() {
    let db = Db::en_memoria().unwrap();
    let a = db.guardar_pendiente(&pendiente("a"), AHORA).unwrap();
    db.guardar_pendiente(&pendiente("b"), AHORA).unwrap();
    db.eliminar_pendiente(a).unwrap();
    let quedan = db.pendientes().unwrap();
    assert_eq!(quedan.len(), 1);
    assert_eq!(quedan[0].titulo, "b");
    assert!(matches!(db.eliminar_pendiente(a), Err(Error::NoExiste(_))));

    let habito = |nombre: &str| HabitoGuardar {
        id: None,
        nombre: nombre.into(),
        dias: vec![1],
        hora: None,
        color: String::new(),
    };
    let h = db.guardar_habito(&habito("Leer"), AHORA).unwrap();
    let otro = db.guardar_habito(&habito("Correr"), AHORA).unwrap();
    db.marcar_habito(h, "2026-12-21").unwrap();
    db.marcar_habito(otro, "2026-12-21").unwrap();
    db.eliminar_habito(h).unwrap();
    let quedan = db.habitos().unwrap();
    assert_eq!(quedan.len(), 1);
    assert_eq!(quedan[0].hechos, ["2026-12-21"]);
    assert!(matches!(db.eliminar_habito(h), Err(Error::NoExiste(_))));

    let d = db
        .guardar_deseo(
            &DeseoGuardar {
                id: None,
                nombre: "Cámara".into(),
                tipo: "comprar".into(),
                precio: None,
                enlace: String::new(),
                prioridad: 2,
                nota: String::new(),
                cumplido: false,
            },
            AHORA,
        )
        .unwrap();
    db.eliminar_deseo(d).unwrap();
    assert!(db.deseos().unwrap().is_empty());
    assert!(matches!(db.eliminar_deseo(d), Err(Error::NoExiste(_))));
}

#[test]
fn enlace_de_gmail_en_la_cuenta_correcta() {
    let db = Db::en_memoria().unwrap();
    let ev = db
        .insertar_evento(&evento("18f3a0bc12", "Hola"), AHORA)
        .unwrap();
    assert_eq!(
        db.enlace_gmail(ev).unwrap(),
        "https://mail.google.com/mail/#all/18f3a0bc12"
    );
    // Los correos de antes de tener varias cuentas son de la primera, la de trabajo.
    db.asegurar_cuenta("Trabajo", "trabajo@ejemplo.mx", "#fff")
        .unwrap();
    let cuenta = db
        .asegurar_cuenta("Personal", "yo+a@ejemplo.mx", "#fff")
        .unwrap();
    assert_eq!(
        db.enlace_gmail(ev).unwrap(),
        "https://accounts.google.com/AccountChooser?Email=trabajo%40ejemplo.mx&continue=https%3A%2F%2Fmail.google.com%2Fmail%2F%23all%2F18f3a0bc12"
    );
    db.asignar_cuenta_correo(ev, cuenta).unwrap();
    assert_eq!(
        db.enlace_gmail(ev).unwrap(),
        "https://accounts.google.com/AccountChooser?Email=yo%2Ba%40ejemplo.mx&continue=https%3A%2F%2Fmail.google.com%2Fmail%2F%23all%2F18f3a0bc12"
    );
    // Un id que no es de Gmail nunca llega al navegador.
    let raro = db
        .insertar_evento(&evento("x\" --malo", "Raro"), AHORA)
        .unwrap();
    assert!(db.enlace_gmail(raro).is_err());
    assert!(matches!(db.enlace_gmail(999), Err(Error::NoExiste(_))));
}

#[test]
fn enlace_de_gmail_directo_por_posicion() {
    let db = Db::en_memoria().unwrap();
    db.asegurar_cuenta("Trabajo", "trabajo@ejemplo.mx", "#fff")
        .unwrap();
    let ev = db
        .insertar_evento(&evento("18f3a0bc12", "Hola"), AHORA)
        .unwrap();
    // La posición empieza en 0, como en la dirección de Gmail.
    db.fijar_posicion_gmail("trabajo@ejemplo.mx", Some(1))
        .unwrap();
    assert_eq!(
        db.enlace_gmail(ev).unwrap(),
        "https://mail.google.com/mail/u/1/#all/18f3a0bc12"
    );
    // Al reprocesar se copia con la cuenta.
    let nueva = Db::en_memoria().unwrap();
    nueva.copiar_cuentas(&db.cuentas().unwrap()).unwrap();
    assert_eq!(nueva.cuentas().unwrap()[0].posicion, Some(1));
    // Sin posición vuelve al selector de cuentas.
    db.fijar_posicion_gmail("trabajo@ejemplo.mx", None).unwrap();
    assert!(db.enlace_gmail(ev).unwrap().contains("AccountChooser"));
    assert!(
        db.fijar_posicion_gmail("trabajo@ejemplo.mx", Some(10))
            .is_err()
    );
    assert!(matches!(
        db.fijar_posicion_gmail("otra@ejemplo.mx", Some(1)),
        Err(Error::NoExiste(_))
    ));
}
