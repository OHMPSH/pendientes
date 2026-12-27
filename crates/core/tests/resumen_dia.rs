//! Pruebas del resumen del día.

use pendientes_core::db::{Db, Deuda, NuevoEvento, PendienteCorreo, PendienteGuardar, Suscripcion};
use pendientes_core::resumen_dia as r;
use pendientes_core::trabajo;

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
    suscripcion(&db, "Nube", "2026-12-31", true);
    // A cinco días todavía no toca avisar.
    suscripcion(&db, "Gimnasio", "2026-12-29", false);
    suscripcion(&db, "Lejana", "2027-02-01", false);
    let x = r::por_reglas(&db, a_las(24, 8)).unwrap();
    let textos: Vec<&str> = x.puntos.iter().map(|p| p.texto.as_str()).collect();
    assert_eq!(
        textos,
        [
            "Atrasado: venció el 20 dic.",
            "Para hoy: es para hoy.",
            "Música se cobra mañana: $987.65.",
            "Tienes 1 pendiente sin fecha.",
            "Cancela Nube antes del cobro: se cobra en una semana, el 31 dic: $987.65.",
        ]
    );
    assert_eq!(
        x.frase,
        "Tienes 1 pendiente vencido, 1 pendiente para hoy y 3 pagos esta semana."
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
        (c[0].nombre.as_str(), c[0].dia.as_str(), c[0].monto),
        ("Tarjeta", "2026-12-26", 100)
    );
}

#[test]
fn a_claude_le_llegan_los_pagos_de_la_semana_pero_no_los_codigos() {
    let db = Db::en_memoria().unwrap();
    suscripcion(&db, "Lejana", "2027-02-01", false);
    db.guardar_movimiento(&pendientes_core::db::Movimiento {
        id: None,
        dia: "2026-12-20".into(),
        tipo: "ingreso".into(),
        monto: 7_654_300,
        concepto: "Quincena".into(),
        apartado_id: None,
        deuda_id: None,
        suscripcion_id: None,
    })
    .unwrap();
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
    assert!(t.contains("Música") && t.contains("$987.65"));
    // Del presupuesto, nada más que eso.
    for no in ["Lejana", "Quincena", "76543"] {
        assert!(!t.contains(no), "{no}");
    }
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
            "ignorado",
        ),
    ] {
        db.insertar_evento(
            &NuevoEvento {
                gmail_id: id.into(),
                remitente: remitente.into(),
                asunto: asunto.into(),
                fecha: cuando,
                resultado: resultado.into(),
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
    assert_eq!(
        d["correos_sin_abrir_de_2_dias"].as_array().unwrap().len(),
        3
    );
    assert_eq!(d["pendientes"].as_array().unwrap().len(), 1);

    let mut p = trabajo::preferencias(&db).unwrap();
    p.con_trabajo = true;
    trabajo::guardar_preferencias(&db, &p).unwrap();
    let d = r::datos(&db, cuando).unwrap();
    let correos = d["correos_sin_abrir_de_2_dias"].as_array().unwrap();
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

fn llega(db: &Db, id: &str, asunto: &str) {
    db.insertar_evento(
        &NuevoEvento {
            gmail_id: id.into(),
            remitente: "Google <x@accounts.google.com>".into(),
            asunto: asunto.into(),
            fecha: a_las(24, 7),
            resultado: "ok".into(),
            categoria: "seguridad".into(),
            importante: true,
            ..Default::default()
        },
        a_las(24, 8),
    )
    .unwrap();
}

#[test]
fn lo_ya_abierto_no_entra_en_el_resumen() {
    let db = Db::en_memoria().unwrap();
    llega(&db, "1", "Alerta vieja");
    llega(&db, "2", "Alerta nueva");
    db.leer_correo(1).unwrap();
    let d = r::datos(&db, a_las(24, 8)).unwrap().to_string();
    assert!(!d.contains("Alerta vieja") && d.contains("Alerta nueva"));
    let x = r::por_reglas(&db, a_las(24, 8)).unwrap();
    assert_eq!(x.puntos[0].texto, "Tienes 1 correo importante sin abrir.");
    db.leer_correo(2).unwrap();
    assert!(r::por_reglas(&db, a_las(24, 8)).unwrap().puntos.is_empty());
}

#[test]
fn al_abrir_el_correo_se_va_del_resumen_ya_hecho() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    llega(&db, "1", "Alerta");
    llega(&db, "2", "Otra alerta");
    let texto = r#"{"frase":"Tienes alertas y el dentista.","puntos":[
        {"tipo":"correo","texto":"Alertas de Google","correos":[1,2]},
        {"tipo":"cita","texto":"Dentista","correos":"ninguno"}]}"#;
    let hecho = r::interpretar(texto, cuando).unwrap();
    assert_eq!(hecho.puntos[0].correos, [1, 2]);
    r::guardar(&db, &hecho, cuando).unwrap();
    db.leer_correo(1).unwrap();
    // Falta uno por abrir: sigue.
    assert_eq!(r::guardado(&db, cuando).unwrap(), Some(hecho));
    db.leer_correo(2).unwrap();
    let x = r::guardado(&db, cuando).unwrap().unwrap();
    assert_eq!(x.puntos.len(), 1);
    assert_eq!(x.puntos[0].texto, "Dentista");
    assert!(!x.frase.contains("alertas"), "{}", x.frase);

    // Si era lo único, lo dice.
    let texto =
        r#"{"frase":"Una alerta.","puntos":[{"tipo":"correo","texto":"Alerta","correos":[1]}]}"#;
    r::guardar(&db, &r::interpretar(texto, cuando).unwrap(), cuando).unwrap();
    let x = r::guardado(&db, cuando).unwrap().unwrap();
    assert!(x.puntos.is_empty());
    assert_eq!(x.frase, "Ya no te queda nada importante por hoy.");
}

#[test]
fn cada_punto_lleva_a_su_pendiente_y_a_su_correo() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    llega(&db, "1", "Renueva tu credencial");
    let de_correo = db.pendiente_de_correo(1, cuando).unwrap();
    pendiente(&db, "Para hoy", Some("2026-12-24"));
    let datos = r::datos(&db, cuando).unwrap();
    assert!(datos["pendientes"][0]["id"].is_i64());

    let texto = format!(
        r#"{{"frase":"Hola.","puntos":[
        {{"tipo":"pendiente","texto":"Credencial","pendiente":{de_correo}}},
        {{"tipo":"pendiente","texto":"Inventado","pendiente":999,"correos":[999]}},
        {{"tipo":"cita","texto":"Dentista","dia":"2026-12-25"}},
        {{"tipo":"cita","texto":"Otra","dia":"mañana"}}]}}"#
    );
    let x = r::ligar(&db, r::interpretar(&texto, cuando).unwrap()).unwrap();
    assert_eq!(
        (x.puntos[0].pendiente, x.puntos[0].correo),
        (Some(de_correo), Some(1))
    );
    // Un id que no existe no liga nada, pero el punto se queda.
    assert_eq!(
        (x.puntos[1].pendiente, x.puntos[1].correos.len()),
        (None, 0)
    );
    assert_eq!(x.puntos[2].dia.as_deref(), Some("2026-12-25"));
    assert_eq!(x.puntos[3].dia, None);

    // Al quedar hecho, sale del resumen.
    r::guardar(&db, &x, cuando).unwrap();
    assert_eq!(r::guardado(&db, cuando).unwrap().unwrap().puntos.len(), 4);
    db.eliminar_pendiente(de_correo).unwrap();
    let textos: Vec<String> = r::guardado(&db, cuando)
        .unwrap()
        .unwrap()
        .puntos
        .into_iter()
        .map(|p| p.texto)
        .collect();
    assert_eq!(textos, ["Inventado", "Dentista", "Otra"]);
}

#[test]
fn por_reglas_tambien_liga_el_pendiente() {
    let db = Db::en_memoria().unwrap();
    pendiente(&db, "Para hoy", Some("2026-12-24"));
    suscripcion(&db, "Música", "2026-12-25", false);
    let x = r::por_reglas(&db, a_las(24, 8)).unwrap();
    assert_eq!(x.puntos[0].pendiente, Some(1));
    assert_eq!(x.puntos[1].dia.as_deref(), Some("2026-12-25"));
}

#[test]
fn un_correo_sin_regla_se_puede_ver_y_volver_pendiente_personal() {
    let db = Db::en_memoria().unwrap();
    db.insertar_evento(
        &NuevoEvento {
            gmail_id: "1".into(),
            remitente: "Google <x@accounts.google.com>".into(),
            asunto: "Security alert".into(),
            fecha: a_las(24, 7),
            resultado: "sin_regla".into(),
            ..Default::default()
        },
        a_las(24, 8),
    )
    .unwrap();
    assert!(db.correos().unwrap().is_empty());
    let c = db.correos_con_id(&[1, 7]).unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].categoria, "sin_clasificar");
    db.pendiente_de_correo(1, a_las(24, 8)).unwrap();
    assert_eq!(db.pendientes().unwrap()[0].lista, "Personal");
}

#[test]
fn los_pagos_se_avisan_una_semana_y_un_dia_antes_aunque_claude_los_olvide() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    for (nombre, dia) in [
        ("Semana", "2026-12-31"),
        ("Seis", "2026-12-30"),
        ("Mañana", "2026-12-25"),
        ("Dos", "2026-12-26"),
    ] {
        suscripcion(&db, nombre, dia, false);
    }
    db.insertar_evento(
        &NuevoEvento {
            gmail_id: "luz".into(),
            remitente: "\"Luz\" <x@ejemplo.mx>".into(),
            asunto: "Tu recibo".into(),
            fecha: a_las(23, 7),
            resultado: "ok".into(),
            categoria: "pago".into(),
            limite: Some("2026-12-25".into()),
            ..Default::default()
        },
        cuando,
    )
    .unwrap();
    // Leído no es pagado: se sigue avisando.
    db.leer_correo(1).unwrap();
    let texto = r#"{"frase":"Nada urgente.","puntos":[{"tipo":"pago","texto":"Repetido"},
        {"tipo":"cita","texto":"Dentista"}]}"#;
    let x = r::ligar(&db, r::interpretar(texto, cuando).unwrap()).unwrap();
    let x = r::con_pagos(&db, x, cuando).unwrap();
    let vistos: Vec<(&str, bool)> = x
        .puntos
        .iter()
        .map(|p| (p.texto.as_str(), p.urgente))
        .collect();
    assert_eq!(
        vistos,
        [
            ("Mañana se cobra mañana: $987.65.", true),
            ("El pago de Luz vence mañana.", true),
            ("Dentista", false),
            ("Semana se cobra en una semana, el 31 dic: $987.65.", false),
        ]
    );
    r::guardar(&db, &x, cuando).unwrap();
    assert_eq!(r::guardado(&db, cuando).unwrap().unwrap().puntos.len(), 4);
    db.atender_correo(1, true).unwrap();
    assert_eq!(r::guardado(&db, cuando).unwrap().unwrap().puntos.len(), 3);
}

#[test]
fn la_explicacion_deja_de_contar_lo_ya_abierto() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    llega(&db, "1", "Alerta");
    llega(&db, "2", "Otra");
    let texto = r#"{"frase":"Hola.","explicacion":[{"texto":"Google avisó.","correos":[1]},
        {"texto":"Lo demás es publicidad.","correos":[2]},{"texto":"Hoy es fiesta."},{"texto":" "}],
        "puntos":[{"tipo":"correo","texto":"Alerta","correos":[1],"urgente":true}]}"#;
    let x = r::interpretar(texto, cuando).unwrap();
    assert_eq!(x.explicacion.len(), 3);
    assert!(x.puntos[0].urgente);
    r::guardar(&db, &x, cuando).unwrap();
    db.leer_correo(1).unwrap();
    let quedan: Vec<String> = r::guardado(&db, cuando)
        .unwrap()
        .unwrap()
        .explicacion
        .into_iter()
        .map(|p| p.texto)
        .collect();
    assert_eq!(quedan, ["Lo demás es publicidad.", "Hoy es fiesta."]);
}

#[test]
fn sin_claude_tambien_cuenta_lo_que_llego() {
    let db = Db::en_memoria().unwrap();
    for n in 1..=9 {
        llega(&db, &n.to_string(), &format!("Asunto {n}"));
    }
    let x = r::por_reglas(&db, a_las(24, 8)).unwrap();
    assert_eq!(x.explicacion.len(), 6);
    assert_eq!(x.explicacion[0].texto, "Google te escribió: «Asunto 9».");
    assert_eq!(x.explicacion[5].texto, "Hay 4 correos más sin abrir.");
}

#[test]
fn lo_importante_va_primero_y_los_pagos_se_cuentan_una_vez() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    suscripcion(&db, "Música", "2026-12-25", false);
    let texto = r#"{"explicacion":[{"texto":"Llega tu pedido."},
        {"texto":"Alguien entró a tu cuenta.","importante":true}],"puntos":[]}"#;
    let x = r::con_pagos(&db, r::interpretar(texto, cuando).unwrap(), cuando).unwrap();
    let x = r::con_pagos(&db, x, cuando).unwrap();
    let textos: Vec<&str> = x.explicacion.iter().map(|p| p.texto.as_str()).collect();
    assert_eq!(
        textos,
        [
            "Alguien entró a tu cuenta.",
            "Llega tu pedido.",
            "Música se cobra mañana: $987.65."
        ]
    );
    assert_eq!(x.frase, "Tienes 1 pago esta semana.");
}

#[test]
fn sin_nada_importante_solo_lo_dice() {
    let db = Db::en_memoria().unwrap();
    let cuando = a_las(24, 8);
    let x = r::interpretar(r#"{"explicacion":[],"puntos":[]}"#, cuando).unwrap();
    let x = r::con_pagos(&db, x, cuando).unwrap();
    assert_eq!(x.frase, "No tienes nada importante por ahora.");
    assert!(x.explicacion.is_empty() && x.puntos.is_empty());
}

#[test]
fn el_motor_guarda_el_resumen_y_el_celular_no_lleva_montos() {
    use pendientes_core::redactar;
    let db = Db::en_memoria().unwrap();
    pendiente(&db, "Pagar $1,500 de luz", Some("2026-12-24"));
    suscripcion(&db, "Música", "2026-12-24", false);
    let ahora = a_las(24, 8);
    let mut x = redactar::terminar(&db, None, ahora).unwrap();
    assert_eq!(r::guardado(&db, ahora).unwrap().unwrap(), x);

    let corto = redactar::para_celular(&x, false);
    assert_eq!(corto, "Tienes 1 pendiente para hoy y 1 pago esta semana.");
    x.explicacion.push(r::Parte {
        texto: "La luz vence hoy: son $1,500.".into(),
        ..Default::default()
    });
    let completo = redactar::para_celular(&x, true);
    assert!(
        completo.contains("La luz vence hoy: son [monto]."),
        "{completo}"
    );
    assert!(!completo.contains("1,500") && !completo.contains("987"));
}

#[test]
fn si_claude_falla_sale_de_las_reglas_y_dice_por_que() {
    let db = Db::en_memoria().unwrap();
    let falla = Some(Err("La sesión caducó.".to_string()));
    let x = pendientes_core::redactar::terminar(&db, falla, a_las(24, 8)).unwrap();
    assert!(!x.con_claude);
    assert_eq!(x.nota.as_deref(), Some("La sesión caducó."));
}
