//! Pruebas del motor de reglas con el reglas.toml real del proyecto.

use pendientes_core::correo::CorreoEntrante;
use pendientes_core::modelo::{Estado, NivelAviso, Plataforma};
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

#[test]
fn computrabajo_nuevo_estado_y_candidatura_avanza() {
    let c = primera(CT, "Nuevo estado en Analista NOC");
    assert_eq!(c.estado, Some(Estado::EnProceso));
    assert_eq!(c.aviso, Some(NivelAviso::Normal));
    assert_eq!(c.puesto.as_deref(), Some("analista noc"));

    let c = primera(
        CT,
        "Tu candidatura avanza: Soporte Técnico Centro (NEXO)",
    );
    assert_eq!(c.estado, Some(Estado::EnProceso));
    assert_eq!(c.puesto.as_deref(), Some("soporte tecnico centro"));
    assert_eq!(c.empresa.as_deref(), Some("nexo"));
}

#[test]
fn computrabajo_finalizado_y_finalista() {
    let c = primera(CT, "Proceso finalizado: Operador de monitoreo (PRISMA)");
    assert_eq!(c.estado, Some(Estado::Finalizado));
    assert_eq!(c.puesto.as_deref(), Some("operador de monitoreo"));

    let c = primera(CT, "¡Felicidades! Pasaste a la etapa de finalistas");
    assert_eq!(c.estado, Some(Estado::Finalista));
    assert_eq!(c.aviso, Some(NivelAviso::Urgente));
    assert!(c.pendiente.is_some());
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
    assert_eq!(
        c.puesto.as_deref(),
        Some("soporte ti y equipos moviles")
    );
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
