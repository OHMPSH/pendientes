//! Pruebas del motor de reglas con el reglas.toml real del proyecto.

use chrono::NaiveDate;
use pendientes_core::correo::CorreoEntrante;
use pendientes_core::modelo::{Categoria, Estado, NivelAviso, Plataforma};
use pendientes_core::reglas::{Coincidencia, MotorReglas};

const REGLAS: &str = include_str!("../../../reglas.toml");

fn motor() -> MotorReglas {
    MotorReglas::desde_toml(REGLAS).expect("reglas.toml válido")
}

fn correo(remitente: &str, asunto: &str, cuerpo: Option<&str>) -> CorreoEntrante {
    CorreoEntrante {
        id: "x".into(),
        remitente: remitente.into(),
        asunto: asunto.into(),
        fecha: 0,
        cuerpo: cuerpo.map(Into::into),
        adelanto: String::new(),
    }
}

fn primera(remitente: &str, asunto: &str) -> Coincidencia {
    let c = motor().evaluar(&correo(remitente, asunto, None));
    assert!(!c.is_empty(), "sin coincidencia para «{asunto}»");
    c.into_iter().next().unwrap()
}

const CT: &str = "Computrabajo <postulaciones@computrabajo.com>";

#[test]
fn computrabajo_postulado() {
    let c = primera(CT, "Te postulaste con éxito a Ingeniero de Soporte N1");
    assert_eq!(c.estado, Some(Estado::Postulado));
    assert_eq!(c.plataforma, Some(Plataforma::Computrabajo));
    assert_eq!(c.puesto.as_deref(), Some("ingeniero de soporte n1"));
}

fn con_cuerpo(remitente: &str, asunto: &str, cuerpo: &str) -> Vec<Coincidencia> {
    motor().evaluar(&correo(remitente, asunto, Some(cuerpo)))
}

/// Cuerpo de Computrabajo: mismo texto siempre; el estado va en el enlace.
fn cuerpo_ct(puesto: &str, codigo: &str) -> String {
    format!(
        "Hay un cambio en tu candidatura\nNuevo estado en {puesto}\nVer mi postulación\n[enlaces]\n\
         https://go.computrabajo.com/go/goa?url=https://candidato.mx.computrabajo.com/?utm_campaign=auto_cand_Match{codigo}&lc=MailHan{codigo}TuCV"
    )
}

#[test]
fn computrabajo_estado_segun_codigo_del_enlace() {
    let m = motor();
    let asunto = "Alex, tienes novedades en tu postulación a Auxiliar soporte técnico";
    assert!(m.necesita_cuerpo(CT, asunto));

    let c = con_cuerpo(CT, asunto, &cuerpo_ct("Auxiliar soporte técnico", "Visto"));
    assert_eq!(c[0].regla_id, "ct-visto");
    assert_eq!(c[0].estado, Some(Estado::CvVisto));
    assert_eq!(c[0].puesto.as_deref(), Some("auxiliar soporte tecnico"));
    assert_eq!(c[0].empresa, None);

    let c = con_cuerpo(
        CT,
        asunto,
        &cuerpo_ct("Auxiliar soporte técnico", "Descartado"),
    );
    assert_eq!(c[0].estado, Some(Estado::Rechazado));
    assert_eq!(c[0].puesto.as_deref(), Some("auxiliar soporte tecnico"));

    // "Tu candidatura avanza" también puede traer un rechazo.
    let c = con_cuerpo(
        CT,
        "Alex, tu candidatura avanza en el proceso de selección para Desarrollador full stack",
        &cuerpo_ct("Desarrollador full stack", "Descartado"),
    );
    assert_eq!(c[0].estado, Some(Estado::Rechazado));
    assert_eq!(c[0].puesto.as_deref(), Some("desarrollador full stack"));

    let c = con_cuerpo(
        CT,
        "Alex, hay una actualización en tu solicitud de empleo Analista de Soporte Técnico",
        &cuerpo_ct("Analista de Soporte Técnico", "Finalista")
            .replace("MailHanFinalistaTuCV", "MailHanSeleccionadoTuCV"),
    );
    assert_eq!(c[0].estado, Some(Estado::Finalista));
    assert_eq!(c[0].aviso, Some(NivelAviso::Urgente));
    assert_eq!(
        c[0].pendiente.as_deref(),
        Some("Eres finalista: analista de soporte tecnico")
    );

    // Sin código reconocible: no se adivina.
    assert!(con_cuerpo(CT, asunto, "Hay un cambio en tu candidatura").is_empty());
}

#[test]
fn computrabajo_seguimiento_toma_empresa_del_cuerpo() {
    let asunto = "Seguimiento de tu candidatura a la vacante Técnico de Redes";
    let c = con_cuerpo(
        CT,
        asunto,
        "✔️Tu CV está a la espera de revisión por parte de NEXO PERSONAL ¡Enhorabuena! Te postulaste con éxito.",
    );
    assert_eq!(c[0].estado, Some(Estado::Postulado));
    assert_eq!(c[0].puesto.as_deref(), Some("tecnico de redes"));
    assert_eq!(c[0].empresa.as_deref(), Some("nexo personal"));

    let c = con_cuerpo(
        CT,
        asunto,
        "Tu CV está a la espera de revisión por parte de la empresa ¡Enhorabuena!",
    );
    assert_eq!(c[0].empresa, None, "empresa confidencial");
    assert_eq!(c[0].puesto.as_deref(), Some("tecnico de redes"));
}

#[test]
fn computrabajo_finalizado() {
    let c = primera(CT, "Proceso finalizado: Operador de monitoreo (PRISMA)");
    assert_eq!(c.estado, Some(Estado::Finalizado));
    assert_eq!(c.puesto.as_deref(), Some("operador de monitoreo"));
}

#[test]
fn linkedin_rechazo_y_solicitud_con_puesto() {
    let li = "LinkedIn <jobs-noreply@linkedin.com>";
    let c = con_cuerpo(
        li,
        "Tu solicitud para el puesto de Ingeniero de Soporte (Nivel 2) en Grupo Postalia",
        "Tu actualización de Grupo Postalia\n[enlaces]\nhttps://www.linkedin.com/comm/jobs/view/1/?trackingId=x&lipi=urn%3Ali%3Apage%3Aemail_jobs_application_rejected_01",
    );
    assert_eq!(c[0].estado, Some(Estado::Rechazado));
    assert_eq!(c[0].puesto.as_deref(), Some("ingeniero de soporte nivel 2"));
    assert_eq!(c[0].empresa.as_deref(), Some("grupo postalia"));

    let c = con_cuerpo(
        li,
        "Alex, se ha enviado tu solicitud a Andatel",
        "Se ha enviado tu solicitud a Andatel.\n\nIngeniero de Redes Jr\nAndatel\nCiudad de México\nVer anuncio de empleo: https://x",
    );
    assert_eq!(c[0].estado, Some(Estado::Solicitado));
    assert_eq!(c[0].empresa.as_deref(), Some("andatel"));
    assert_eq!(c[0].puesto.as_deref(), Some("ingeniero de redes jr"));
}

#[test]
fn occ_postulado_y_terminado() {
    let tx = "OCC <info@tx.occmundial.com.mx>";
    let c = con_cuerpo(
        tx,
        "👏 Alex, tu postulación fue enviada con éxito",
        "Tu postulación a *Técnico en Telecomunicaciones* fue enviada.",
    );
    assert_eq!(c[0].estado, Some(Estado::Postulado));
    assert_eq!(
        c[0].puesto.as_deref(),
        Some("tecnico en telecomunicaciones")
    );

    let c = primera(
        "postulaciones@occ.com.mx",
        "Actualizamos el estado de tu postulación",
    );
    assert_eq!(c.estado, Some(Estado::Finalizado));
    assert_eq!(c.puesto, None);

    let c = primera("info@occ.com.mx", "Actualización sobre tu postulación");
    assert_eq!(c.regla_id, "occ-expiro");
    assert_eq!(c.estado, None);
}

#[test]
fn indeed_y_evaluaciones() {
    let c = primera(
        "Indeed <indeedapply@indeed.com>",
        "Postulación en Indeed: Técnico de Soporte",
    );
    assert_eq!(c.estado, Some(Estado::Postulado));
    assert_eq!(c.puesto.as_deref(), Some("tecnico de soporte"));

    let c = primera(
        "Pandapé <no-reply@pandape.com>",
        "Inicia las evaluaciones para el puesto de Soporte Técnico TI y Equipos Moviles",
    );
    assert_eq!(c.estado, Some(Estado::TestPendiente));
    assert_eq!(
        c.puesto.as_deref(),
        Some("soporte tecnico ti y equipos moviles")
    );

    let c = con_cuerpo(
        "no-responder@evaluarme.com",
        "LUMEN HOLDINGS",
        "¡Gracias por participar en el proceso de ANALISTA DE CIBERSEGURIDAD! Pasaste a la siguiente etapa.",
    );
    assert_eq!(c[0].estado, Some(Estado::EnProceso));
    assert_eq!(c[0].empresa.as_deref(), Some("lumen holdings"));
    assert_eq!(c[0].puesto.as_deref(), Some("analista de ciberseguridad"));
}

#[test]
fn ignora_publicidad_de_plataformas() {
    for (rem, asunto) in [
        (
            "alert@jobalert.indeed.com",
            "Técnico de soporte en Acme. 12 empleos nuevos",
        ),
        (CT, "Perfect Match semanal para ti"),
        (CT, "Alex, Te buscan para nuevos empleos"),
        (
            "jobs-listings@linkedin.com",
            "Podrías encajar bien en estos empleos",
        ),
        ("info@occ.com.mx", "Alex, seleccionamos para ti vacantes"),
        (CT, "💬 Alex, ¿La empresa Acme se comunicó contigo?"),
    ] {
        let c = primera(rem, asunto);
        assert!(c.ignorar, "debería ignorarse: {asunto} ({})", c.regla_id);
    }
}

#[test]
fn occ() {
    let occ = "OCC <info@occ.com.mx>";
    let c = primera(occ, "Un reclutador revisó tu CV");
    assert_eq!(c.estado, Some(Estado::CvVisto));
    assert_eq!(c.puesto, None); // sin puesto: evento genérico

    let c = primera("postulaciones@occ.com.mx", "Tu CV fue preseleccionado");
    assert_eq!(c.aviso, Some(NivelAviso::Urgente));

    let c = primera(occ, "El proceso con esta vacante terminó");
    assert_eq!(c.estado, Some(Estado::Finalizado));

    let c = primera(occ, "La vacante Técnico de redes expiró");
    assert_eq!(c.estado, None);
    assert_eq!(c.aviso, None);
}

#[test]
fn linkedin() {
    let li = "LinkedIn <jobs-noreply@linkedin.com>";
    let c = primera(li, "Hola, se ha enviado tu solicitud a Acme Data");
    assert_eq!(c.estado, Some(Estado::Solicitado));
    assert_eq!(c.empresa.as_deref(), Some("acme data"));

    let c = primera(li, "Nodo Claro ha visto tu solicitud");
    assert_eq!(c.estado, Some(Estado::CvVisto));
    assert_eq!(c.empresa.as_deref(), Some("nodo claro"));
}

#[test]
fn evaluaciones_crean_pendiente_urgente() {
    let c = primera(
        "Pandapé <no-reply@pandape.com>",
        "¡Estás cerca! Completa el test (Soporte TI y Equipos Móviles)",
    );
    assert_eq!(c.estado, Some(Estado::TestPendiente));
    assert_eq!(c.aviso, Some(NivelAviso::Urgente));
    assert_eq!(c.puesto.as_deref(), Some("soporte ti y equipos moviles"));
    assert!(c.pendiente.as_deref().unwrap().contains("Completa el test"));
}

#[test]
fn test_no_coincide_dentro_de_otra_palabra() {
    // "contestaste" contiene "test" pero no empieza con esa palabra.
    let c = motor().evaluar(&correo("x@pandape.com", "Gracias por contestaste", None));
    assert!(c.iter().all(|c| c.estado != Some(Estado::TestPendiente)));
}

#[test]
fn entrevista_de_cualquier_remitente() {
    let c = primera("rh@empresa.mx", "Invitación a entrevista - Ingeniero RF");
    assert_eq!(c.aviso, Some(NivelAviso::Urgente));
    assert!(c.pendiente.unwrap().contains("Invitación a entrevista"));
}

#[test]
fn alertas_y_boletines_se_ignoran() {
    for asunto in [
        "Nuevas vacantes que te pueden interesar",
        "Visualiza cómo te destacas",
        "Boletín semanal de empleo",
    ] {
        let c = motor().evaluar(&correo(CT, asunto, None));
        assert_eq!(c.len(), 1, "{asunto}");
        assert!(c[0].ignorar, "{asunto}");
    }
}

#[test]
fn correo_desconocido_no_coincide() {
    assert!(
        motor()
            .evaluar(&correo("amigo@gmail.com", "Hola", None))
            .is_empty()
    );
}

#[test]
fn reglas_invalidas_dan_error_al_cargar() {
    let malo = r#"
        [[regla]]
        id = "x"
        asunto = ["hola"]
        estado = "Contratado"
    "#;
    assert!(MotorReglas::desde_toml(malo).is_err());
    let sin_condiciones = r#"
        [[regla]]
        id = "y"
        aviso = "urgente"
    "#;
    assert!(MotorReglas::desde_toml(sin_condiciones).is_err());
}

#[test]
fn cuerpo_solo_cuando_una_regla_lo_necesita() {
    let m = MotorReglas::desde_toml(
        r#"
        [[regla]]
        id = "c"
        remitentes = ["occ.com.mx"]
        asunto = ["termino"]
        capturar = { campo = "cuerpo", patron = 'vacante: (?P<puesto>.+)' }
        estado = "Finalizado"
    "#,
    )
    .unwrap();
    assert!(m.necesita_cuerpo("info@occ.com.mx", "El proceso terminó"));
    assert!(!m.necesita_cuerpo("info@occ.com.mx", "Otro asunto"));
    assert!(!m.necesita_cuerpo("x@gmail.com", "El proceso terminó"));
    let c = m.evaluar(&correo(
        "info@occ.com.mx",
        "El proceso terminó",
        Some("Hola\nVacante: Técnico RF\nSaludos"),
    ));
    assert_eq!(c[0].puesto.as_deref(), Some("tecnico rf"));
}

#[test]
fn varias_capturas_se_complementan() {
    let m = MotorReglas::desde_toml(
        r#"
[[regla]]
id = "x"
asunto = ["candidatura"]
estado = "CV Visto"
[[regla.capturar]]
campo = "asunto"
patron = 'vacante (?P<puesto>.+)$'
[[regla.capturar]]
campo = "cuerpo"
patron = '(?m)por parte de (?P<empresa>.+?)\s*$'
"#,
    )
    .unwrap();
    assert!(m.necesita_cuerpo(
        "a@b.c",
        "Seguimiento de tu candidatura a la vacante Soporte"
    ));
    let c = m.evaluar(&correo(
        "a@b.c",
        "Seguimiento de tu candidatura a la vacante Soporte N1",
        Some("Hola\nTu CV está a la espera de revisión por parte de NEXO PERSONAL\nfin"),
    ));
    assert_eq!(c[0].puesto.as_deref(), Some("soporte n1"));
    assert_eq!(c[0].empresa.as_deref(), Some("nexo personal"));
}

// ───────────── Correo personal (correos inventados) ─────────────

fn dia(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn personal(remitente: &str, asunto: &str, cuerpo: Option<&str>) -> Coincidencia {
    let c = motor().evaluar(&correo(remitente, asunto, cuerpo));
    assert!(!c.is_empty(), "sin coincidencia para «{asunto}»");
    c.into_iter().next().unwrap()
}

fn dato(c: &Coincidencia, etiqueta: &str) -> Option<String> {
    c.datos
        .iter()
        .find(|d| d.etiqueta == etiqueta)
        .map(|d| d.valor.clone())
}

#[test]
fn estado_de_cuenta_es_pago_con_monto_y_limite() {
    let c = personal(
        "Banco Ejemplo <avisos@bancoejemplo.mx>",
        "Tu estado de cuenta de diciembre",
        Some("Hola\nPago mínimo: $1,150.00\nFecha límite de pago: 5 de enero de 2027\nGracias"),
    );
    assert_eq!(c.categoria, Categoria::Pago);
    assert!(c.importante);
    assert_eq!(dato(&c, "Monto").as_deref(), Some("$1,150.00"));
    assert_eq!(c.limite, Some(dia("2027-01-05")));
    assert_eq!(
        c.pendiente.as_deref(),
        Some("Pagar: Tu estado de cuenta de diciembre")
    );
}

#[test]
fn paquete_en_camino_con_guia() {
    let c = personal(
        "Mercado Libre <envios@mercadolibre.com.mx>",
        "Tu paquete está en camino",
        Some("Número de guía: 7H2K9QX\nLlega el jueves"),
    );
    assert_eq!(c.categoria, Categoria::Paquete);
    assert_eq!(dato(&c, "Guía").as_deref(), Some("7H2K9QX"));
}

#[test]
fn paquete_entregado() {
    let c = personal("DHL <noreply@dhl.com>", "Tu envío fue entregado", None);
    assert_eq!(c.categoria, Categoria::Paquete);
}

#[test]
fn alerta_de_inicio_de_sesion_es_urgente() {
    let c = personal(
        "Google <no-reply@accounts.google.com>",
        "Alerta de seguridad",
        None,
    );
    assert_eq!(c.categoria, Categoria::Seguridad);
    assert!(c.importante);
    assert_eq!(c.aviso, Some(NivelAviso::Urgente));
}

#[test]
fn codigo_de_verificacion_se_ignora() {
    let c = personal(
        "seguridad@tienda.mx",
        "Tu código de verificación es 123456",
        None,
    );
    assert!(c.ignorar);
}

#[test]
fn invitacion_de_calendario_es_cita() {
    let c = personal(
        "calendar-notification@google.com",
        "Invitación: Dentista el vie 8 ene 2027",
        None,
    );
    assert_eq!(c.categoria, Categoria::Cita);
    assert_eq!(c.limite, Some(dia("2027-01-08")));
}

#[test]
fn entrevista_sigue_siendo_postulacion() {
    let c = personal(
        "Reclutamiento <rh@empresa.mx>",
        "Recordatorio de entrevista para Ingeniero de Campo",
        None,
    );
    assert_eq!(c.categoria, Categoria::Postulacion);
    assert_eq!(c.regla_id, "entrevista");
}

#[test]
fn codigo_de_acceso_a_evaluacion_no_se_ignora() {
    let c = personal(
        "Pandapé <notificaciones@pandape.com>",
        "Tu código de acceso a la evaluación de Ingeniero RF",
        None,
    );
    assert!(!c.ignorar);
    assert_eq!(c.estado, Some(Estado::TestPendiente));
}

#[test]
fn cita_toma_la_linea_de_fecha_y_no_buenos_dias() {
    let c = personal(
        "Clínica <citas@clinica.mx>",
        "Confirmación de cita",
        Some("Hola, buenos días.\nFecha: 15 de enero de 2027\nTe esperamos"),
    );
    assert_eq!(c.categoria, Categoria::Cita);
    assert_eq!(c.limite, Some(dia("2027-01-15")));
}

#[test]
fn guia_no_toma_palabras_sueltas() {
    let c = personal(
        "Mercado Libre <envios@mercadolibre.com.mx>",
        "Tu paquete está en camino",
        Some("Consulta la guía completa de envíos.\nNúmero de guía: ABC12345"),
    );
    assert_eq!(dato(&c, "Guía").as_deref(), Some("ABC12345"));
}

#[test]
fn occ_terminado_toma_la_vacante_del_cuerpo() {
    let de = "postulaciones@occ.com.mx";
    let asunto = "Actualizamos el estado de tu postulación";
    let intro = "El proceso con esta vacante terminó.\nHola, Alex\nRevisa estas nuevas vacantes que se ajustan a tu perfil.\n";
    let otras = "Soporte en Sitio Ejemplo SA · Ciudad de México $20,000\nVer más vacantes\n";
    let c = con_cuerpo(
        de,
        asunto,
        &format!("{intro}Analista de Sistemas (Centro)\n{otras}"),
    );
    assert_eq!(c[0].estado, Some(Estado::Finalizado));
    assert_eq!(c[0].puesto.as_deref(), Some("analista de sistemas centro"));

    // Sin el título de la cerrada, una recomendación no se toma por ella.
    let c = con_cuerpo(de, asunto, &format!("{intro}{otras}"));
    assert_eq!(c[0].puesto, None);
}
