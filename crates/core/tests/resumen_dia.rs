//! Pruebas del resumen de la mañana.

use pendientes_core::db::{Db, Deuda, NuevoEvento, PendienteCorreo, PendienteGuardar, Suscripcion};
use pendientes_core::ofertas;
use pendientes_core::resumen_dia as r;

/// 2026-12-24 a la hora indicada, hora local.
fn a_las(dia: u32, hora: u32) -> i64 {
    chrono::NaiveDate::from_ymd_opt(2026, 12, dia)
        .unwrap()
        .and_hms_opt(hora, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .timestamp()
}

fn pendiente(db: &Db, titulo: &str, limite: Option<&str>) {
    db.guardar_pendiente(
        &PendienteGuardar {
            id: None,
            titulo: titulo.into(),
            notas: String::new(),
            fecha_limite: limite.map(Into::into),
            prioridad: 2,
            hecho: false,
            lista: "Personal".into(),
        },
        a_las(24, 8),
    )
    .unwrap();
}

fn suscripcion(db: &Db, nombre: &str, proximo: &str, cancelar: bool) {
    db.guardar_suscripcion(&Suscripcion {
        id: None,
        nombre: nombre.into(),
        monto: 98_765,
        cada: 1,
        unidad: "mes".into(),
        proximo: proximo.into(),
        avisar: vec![7],
        cancelar,
    })
    .unwrap();
}

#[test]
fn sin_nada_lo_dice() {
    let x = r::por_reglas(&Db::en_memoria().unwrap(), a_las(24, 8)).unwrap();
    assert_eq!(x.frase, "Hoy no tienes nada con fecha.");
    assert!(x.puntos.is_empty());
}

#[test]
fn por_reglas_pone_primero_lo_vencido() {
    let db = Db::en_memoria().unwrap();
    pendiente(&db, "Para hoy", Some("2026-12-24"));
    pendiente(&db, "Atrasado", Some("2026-12-20"));
    pendiente(&db, "Después", Some("2027-01-20"));
    pendiente(&db, "Algún día", None);
    suscripcion(&db, "Música", "2026-12-25", false);
    suscripcion(&db, "Nube", "2026-12-28", true);
    suscripcion(&db, "Lejana", "2027-02-01", false);
    let x = r::por_reglas(&db, a_las(24, 8)).unwrap();
    let textos: Vec<&str> = x.puntos.iter().map(|p| p.texto.as_str()).collect();
    assert_eq!(
        textos,
        [
            "Atrasado: venció el 20 dic.",
            "Para hoy: es para hoy.",
            "Música se cobra mañana.",
            "Cancela Nube antes del cobro: se cobra el 28 dic.",
            "Tienes 1 pendiente sin fecha.",
        ]
    );
    assert_eq!(
        x.frase,
        "Tienes 1 pendiente vencido, 1 pendiente para hoy y 2 pagos esta semana."
    );
}

#[test]
fn cobros_proximos_omite_la_deuda_ya_pagada() {
    let db = Db::en_memoria().unwrap();
    let deuda = |nombre: &str, dia| Deuda {
        id: None,
        nombre: nombre.into(),
        total: 1_000,
        pago: 100,
        dia,
    };
    db.guardar_deuda(&deuda("Tarjeta", Some(26))).unwrap();
    let pagada = db.guardar_deuda(&deuda("Laptop", Some(27))).unwrap();
    db.guardar_deuda(&deuda("Sin día", None)).unwrap();
    db.guardar_movimiento(&pendientes_core::db::Movimiento {
        id: None,
        dia: "2026-12-02".into(),
        tipo: "egreso".into(),
        monto: 100,
        concepto: "Abono".into(),
        apartado_id: None,
        deuda_id: Some(pagada),
        suscripcion_id: None,
    })
    .unwrap();
    let c = db.cobros_proximos("2026-12-24", 7).unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(
        (c[0].nombre.as_str(), c[0].dia.as_str()),
        ("Tarjeta", "2026-12-26")
    );
}

#[test]
fn a_claude_no_le_llegan_montos_ni_codigos() {
    let db = Db::en_memoria().unwrap();
    suscripcion(&db, "Música", "2026-12-25", false);
    db.insertar_evento(
        &NuevoEvento {
            gmail_id: "1".into(),
            remitente: "Banco <a@ejemplo.mx>".into(),
            asunto: "Tu código es 445566".into(),
            fecha: a_las(24, 7),
            extracto: "Usa 445566 para entrar".into(),
            resultado: "sin_regla".into(),
            ..Default::default()
        },
        a_las(24, 8),
    )
    .unwrap();
    let t = r::datos(&db, a_las(24, 8)).unwrap().to_string();
    assert!(t.contains("Música"));
    assert!(!t.contains("987") && !t.contains("98765"));
    assert!(!t.contains("445566"));
}

#[test]
fn lee_la_respuesta_aunque_traiga_texto_alrededor() {
    let t = "Aquí está:\n```json\n{\"frase\": \" Hoy hay un pago. \", \"puntos\": [\
             {\"tipo\": \"pago\", \"texto\": \"La luz vence hoy.\"},\
             {\"tipo\": \"otro\", \"texto\": \"No va.\"},\
             {\"tipo\": \"cita\", \"texto\": \"  \"}]}\n```";
    let x = r::interpretar(t, a_las(24, 8)).unwrap();
    assert_eq!(x.frase, "Hoy hay un pago.");
    assert_eq!(x.puntos.len(), 1);
    assert!(x.con_claude);
}

#[test]
fn una_respuesta_rara_no_cuenta() {
    for t in [
        "",
        "No puedo ayudar",
        "}{",
        "{\"puntos\": []}",
        "{\"frase\": \"\"}",
    ] {
        assert!(r::interpretar(t, a_las(24, 8)).is_none(), "{t}");
    }
}

#[test]
fn el_resumen_dura_hasta_las_cinco_de_la_manana_siguiente() {
    let db = Db::en_memoria().unwrap();
    assert!(r::guardado(&db, a_las(24, 8)).unwrap().is_none());
    let x = r::por_reglas(&db, a_las(24, 8)).unwrap();
    r::guardar(&db, &x, a_las(24, 8)).unwrap();
    assert_eq!(r::guardado(&db, a_las(24, 23)).unwrap(), Some(x.clone()));
    assert_eq!(r::guardado(&db, a_las(25, 2)).unwrap(), Some(x));
    assert!(r::guardado(&db, a_las(25, 6)).unwrap().is_none());
}

#[test]
fn con_trabajo_el_resumen_no_lleva_nada_de_postulaciones() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    for (id, remitente, asunto, resultado) in [
        ("1", "OCC <x@occ.com.mx>", "Tu CV fue visto", "ok"),
        (
            "2",
            "LinkedIn <jobalerts-noreply@linkedin.com>",
            "Técnico en Ejemplo",
            "sin_regla",
        ),
        (
            "3",
            "Escuela <x@ejemplo.mx>",
            "Aviso de la escuela",
            "sin_regla",
        ),
        (
            "4",
            "Indeed <x@jobalert.indeed.com>",
            "Analista en Ejemplo",
            "oferta",
        ),
    ] {
        db.insertar_evento(
            &NuevoEvento {
                gmail_id: id.into(),
                remitente: remitente.into(),
                asunto: asunto.into(),
                fecha: cuando,
                resultado: resultado.into(),
                datos: if resultado == "oferta" {
                    r#"[{"etiqueta":"Ejemplo","valor":"Analista, $43,210","puesto":"Analista","empresa":"Ejemplo","sueldo":"$43,210","paga_mas":true,"reconocida":false,"clave":"x"}]"#.into()
                } else {
                    "[]".into()
                },
                ..Default::default()
            },
            cuando,
        )
        .unwrap();
    }
    db.crear_pendiente(
        &PendienteCorreo {
            titulo: "Preparar entrevista",
            notas: "",
            vacante_id: None,
            evento_id: Some(1),
            prioridad: 3,
            lista: "Trabajo",
            fecha_limite: Some("2026-12-24".into()),
        },
        cuando,
    )
    .unwrap();
    let d = r::datos(&db, cuando).unwrap();
    assert_eq!(d["correos_ultimos_2_dias"].as_array().unwrap().len(), 4);
    assert_eq!(d["pendientes"].as_array().unwrap().len(), 1);

    let mut p = ofertas::preferencias(&db).unwrap();
    p.con_trabajo = true;
    ofertas::guardar_preferencias(&db, &p).unwrap();
    let d = r::datos(&db, cuando).unwrap();
    let correos = d["correos_ultimos_2_dias"].as_array().unwrap();
    assert_eq!(correos.len(), 1);
    assert_eq!(correos[0]["asunto"], "Aviso de la escuela");
    let todo = d.to_string();
    for no in ["postulacion", "oferta", "Analista", "Preparar entrevista"] {
        assert!(!todo.contains(no), "{no}: {todo}");
    }
    let x = r::por_reglas(&db, cuando).unwrap();
    assert_eq!(x.frase, "Hoy no tienes nada con fecha.");
    assert!(x.puntos.is_empty(), "{:?}", x.puntos);

    // Uno que ya estaba hecho, o que Claude redactó con postulaciones, sale sin ellas.
    let texto = r#"{"frase":"Hola.","puntos":[{"tipo":"postulacion","texto":"Oferta"},{"tipo":"cita","texto":"Dentista"}]}"#;
    let hecho = r::interpretar(texto, cuando).unwrap();
    r::guardar(&db, &hecho, cuando).unwrap();
    let puntos = r::guardado(&db, cuando).unwrap().unwrap().puntos;
    assert_eq!(puntos.len(), 1);
    assert_eq!(puntos[0].texto, "Dentista");
}
