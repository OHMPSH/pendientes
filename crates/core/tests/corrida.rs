//! Pruebas de una corrida completa con una fuente de correo falsa y un Excel temporal.

mod comun;

use std::path::{Path, PathBuf};

use pendientes_core::calendario::{CalendarioRemoto, EventoRemoto, FuenteCalendario};
use pendientes_core::config::Config;
use pendientes_core::correo::{CorreoEntrante, FuenteCorreo};
use pendientes_core::corrida::{CuentaFuente, ResumenCorrida, ejecutar};
use pendientes_core::db::{Cuenta, Db};
use pendientes_core::excel::leer_hoja;
use pendientes_core::modelo::NivelAviso;
use pendientes_core::reglas::MotorReglas;
use pendientes_core::trabajo;
use pendientes_core::{Error, Resultado};

const AHORA: i64 = 1_797_000_000;

#[derive(Default)]
struct FuenteFalsa {
    correos: Vec<CorreoEntrante>,
    /// Cada `desde` con que se pidió la lista.
    desdes: Vec<i64>,
    /// Los que ya se abrieron en Gmail.
    leidos: Vec<String>,
    /// Si es true, listar falla como una sesión caducada.
    sin_sesion: bool,
}

impl FuenteCorreo for FuenteFalsa {
    fn listar_desde(&mut self, desde: i64) -> Resultado<Vec<String>> {
        self.desdes.push(desde);
        if self.sin_sesion {
            return Err(Error::SinSesion);
        }
        Ok(self
            .correos
            .iter()
            .filter(|c| c.fecha >= desde)
            .map(|c| c.id.clone())
            .collect())
    }
    fn sin_leer(&mut self, desde: i64) -> Resultado<Vec<String>> {
        let mut ids = Vec::new();
        for c in &self.correos {
            if c.fecha >= desde && !self.leidos.contains(&c.id) {
                ids.push(c.id.clone());
            }
        }
        Ok(ids)
    }
    fn encabezados(&mut self, id: &str) -> Resultado<CorreoEntrante> {
        let mut c = self.correos.iter().find(|c| c.id == id).unwrap().clone();
        c.cuerpo = None;
        Ok(c)
    }
    fn cuerpo(&mut self, id: &str) -> Resultado<String> {
        Ok(self
            .correos
            .iter()
            .find(|c| c.id == id)
            .unwrap()
            .cuerpo
            .clone()
            .unwrap_or_default())
    }
}

fn correo(id: &str, remitente: &str, asunto: &str) -> CorreoEntrante {
    CorreoEntrante {
        id: id.into(),
        remitente: remitente.into(),
        asunto: asunto.into(),
        fecha: AHORA - 3600,
        cuerpo: None,
        adelanto: String::new(),
    }
}

struct Entorno {
    _dir: tempfile::TempDir,
    excel: PathBuf,
    cfg: Config,
    db: Db,
    reglas: MotorReglas,
}

fn entorno() -> Entorno {
    let dir = tempfile::tempdir().unwrap();
    let excel = dir.path().join("Vacantes.xlsx");
    comun::crear_excel(&excel);
    let texto = format!(
        r#"
        [google]
        client_id = "x"
        client_secret = "y"
        correo = "yo@gmail.com"
        [excel]
        ruta = '{}'
        [rutas]
        respaldos = '{}'
        "#,
        excel.display(),
        dir.path().join("respaldos").display()
    );
    let cfg = Config::desde_toml(&texto, dir.path()).unwrap();
    let reglas = MotorReglas::desde_toml(include_str!("../../../reglas.toml")).unwrap();
    Entorno {
        excel,
        cfg,
        db: Db::en_memoria().unwrap(),
        reglas,
        _dir: dir,
    }
}

fn fila(excel: &Path, n: u32) -> pendientes_core::modelo::FilaDatos {
    leer_hoja(excel, "Datos")
        .unwrap()
        .filas
        .into_iter()
        .find(|f| f.fila == n)
        .unwrap()
}

const CT: &str = "Computrabajo <postulaciones@computrabajo.com>";

fn cuenta(e: &Entorno, nombre: &str, correo: &str) -> Cuenta {
    e.db.asegurar_cuenta(nombre, correo, "").unwrap();
    e.db.cuentas()
        .unwrap()
        .into_iter()
        .find(|c| c.correo == correo)
        .unwrap()
}

/// Corrida con solo la cuenta de trabajo (la del config).
fn correr(e: &Entorno, fuente: &mut FuenteFalsa, ahora: i64) -> Resultado<ResumenCorrida> {
    let cuenta = cuenta(e, "Trabajo", "yo@gmail.com");
    ejecutar(
        &e.cfg,
        &e.db,
        &e.reglas,
        &mut [CuentaFuente {
            cuenta,
            trabajo: true,
            fuente,
            calendario: None,
        }],
        Vec::new(),
        ahora,
    )
}

/// Corrida con la cuenta de trabajo y una personal.
fn correr_dos(
    e: &Entorno,
    trabajo: &mut FuenteFalsa,
    personal: &mut FuenteFalsa,
    errores_previos: Vec<String>,
    ahora: i64,
) -> Resultado<ResumenCorrida> {
    let t = cuenta(e, "Trabajo", "yo@gmail.com");
    let p = cuenta(e, "Personal", "personal@x.com");
    ejecutar(
        &e.cfg,
        &e.db,
        &e.reglas,
        &mut [
            CuentaFuente {
                cuenta: t,
                trabajo: true,
                fuente: trabajo,
                calendario: None,
            },
            CuentaFuente {
                cuenta: p,
                trabajo: false,
                fuente: personal,
                calendario: None,
            },
        ],
        errores_previos,
        ahora,
    )
}

fn falsa(correos: Vec<CorreoEntrante>) -> FuenteFalsa {
    FuenteFalsa {
        correos,
        ..Default::default()
    }
}

const PAGO: &str = r#"
[[regla]]
id = "prueba-pago"
asunto = ["estado de cuenta"]
categoria = "pago"
importante = true
pendiente = "Pagar {asunto}"
limite = { campo = "cuerpo", patron = '(?m)fecha limite de pago:?\s*(?P<fecha>.+)$' }
"#;

#[test]
fn dos_cuentas_se_procesan_con_su_cuenta_id() {
    let e = entorno();
    let mut t = falsa(vec![correo(
        "t1",
        CT,
        "Proceso finalizado: Operador de monitoreo (PRISMA)",
    )]);
    let mut p = falsa(vec![correo(
        "p1",
        CT,
        "Proceso finalizado: Puesto que no existe",
    )]);
    correr_dos(&e, &mut t, &mut p, Vec::new(), AHORA).unwrap();
    let id = |gmail: &str| {
        e.db.cuentas()
            .unwrap()
            .into_iter()
            .find(|c| c.correo == gmail)
            .unwrap()
            .id
    };
    let correos = e.db.correos().unwrap();
    let de = |asunto: &str| {
        correos
            .iter()
            .find(|c| c.asunto.contains(asunto))
            .unwrap()
            .cuenta_id
    };
    assert_eq!(de("Operador de monitoreo"), Some(id("yo@gmail.com")));
    assert_eq!(de("Puesto que no existe"), Some(id("personal@x.com")));
}

#[test]
fn falla_una_cuenta_y_la_otra_sigue() {
    let e = entorno();
    let mut t = falsa(vec![correo(
        "t1",
        CT,
        "Proceso finalizado: Operador de monitoreo (PRISMA)",
    )]);
    let mut p = FuenteFalsa {
        sin_sesion: true,
        ..Default::default()
    };
    let r = correr_dos(&e, &mut t, &mut p, Vec::new(), AHORA).unwrap();
    assert!(e.db.existe_evento("t1").unwrap());
    assert_eq!(r.sin_sesion, vec!["Personal".to_string()]);
    let (_, estado, _) = e.db.ultima_ejecucion().unwrap().unwrap();
    assert_eq!(estado, "parcial");
    assert_eq!(
        e.db.meta_leer("ultima_corrida_ok:personal@x.com").unwrap(),
        None
    );
    assert!(e.db.sin_sesion("personal@x.com").unwrap());
    assert!(!e.db.sin_sesion("yo@gmail.com").unwrap());
    assert!(
        e.db.meta_leer("ultima_corrida_ok:yo@gmail.com")
            .unwrap()
            .is_some()
    );
}

#[test]
fn cursor_por_cuenta() {
    let e = entorno();
    let (t1, t2) = (AHORA, AHORA + 7200);
    let (mut t, mut p) = (falsa(Vec::new()), falsa(Vec::new()));
    correr_dos(&e, &mut t, &mut p, Vec::new(), t1).unwrap();
    correr_dos(&e, &mut t, &mut p, Vec::new(), t2).unwrap();
    assert_eq!(t.desdes[1], t1 - 24 * 3600);
    assert_eq!(p.desdes[1], t1 - 24 * 3600);
}

#[test]
fn trabajo_usa_la_clave_vieja_la_primera_vez() {
    let e = entorno();
    let t0 = AHORA - 5000;
    e.db.meta_escribir("ultima_corrida_ok", &t0.to_string())
        .unwrap();
    let mut t = falsa(Vec::new());
    correr(&e, &mut t, AHORA).unwrap();
    assert_eq!(t.desdes[0], t0 - 24 * 3600);
}

#[test]
fn personal_primera_vez_30_dias() {
    let e = entorno();
    let (mut t, mut p) = (falsa(Vec::new()), falsa(Vec::new()));
    correr_dos(&e, &mut t, &mut p, Vec::new(), AHORA).unwrap();
    assert_eq!(p.desdes[0], AHORA - 30 * 24 * 3600);
    assert_eq!(t.desdes[0], AHORA - 90 * 24 * 3600);
}

#[test]
fn correo_personal_crea_pendiente_en_personal_con_limite() {
    let mut e = entorno();
    e.reglas = MotorReglas::desde_toml(&format!(
        "{}
{PAGO}",
        include_str!("../../../reglas.toml")
    ))
    .unwrap();
    let mut c = correo("p1", "Banco <avisos@banco.mx>", "Tu estado de cuenta");
    c.cuerpo = Some(
        "Hola
Fecha límite de pago: 5 de enero de 2027
"
        .into(),
    );
    let (mut t, mut p) = (falsa(Vec::new()), falsa(vec![c]));
    correr_dos(&e, &mut t, &mut p, Vec::new(), AHORA).unwrap();
    let correo = &e.db.correos().unwrap()[0];
    assert_eq!(correo.categoria, "pago");
    assert!(correo.importante);
    assert_eq!(correo.limite.as_deref(), Some("2027-01-05"));
    let pend = &e.db.pendientes().unwrap()[0];
    assert_eq!(pend.lista, "Personal");
    assert_eq!(pend.fecha_limite.as_deref(), Some("2027-01-05"));
    assert_eq!(pend.prioridad, 2);
}

#[test]
fn errores_previos_dejan_la_corrida_parcial() {
    let e = entorno();
    let mut t = falsa(Vec::new());
    let mut p = falsa(Vec::new());
    correr_dos(
        &e,
        &mut t,
        &mut p,
        vec!["Personal: sin sesión".into()],
        AHORA,
    )
    .unwrap();
    let (_, estado, detalle) = e.db.ultima_ejecucion().unwrap().unwrap();
    assert_eq!(estado, "parcial");
    assert!(detalle.contains("Personal: sin sesión"), "{detalle}");
}

#[test]
fn proceso_finalizado_cierra_la_fila_correcta() {
    let e = entorno();
    let mut fuente = FuenteFalsa {
        correos: vec![correo(
            "1",
            CT,
            "Proceso finalizado: Operador de monitoreo (PRISMA)",
        )],
        ..Default::default()
    };
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.correos_nuevos, 1);
    assert_eq!(r.cambios_excel_aplicados, 1);

    let f3 = fila(&e.excel, 3);
    assert!(!f3.activa);
    assert_eq!(f3.estado, "Finalizado");
    assert!(
        f3.notas
            .contains("Computrabajo: Proceso finalizado: Operador de monitoreo (PRISMA)"),
        "{}",
        f3.notas
    );
    // La otra fila activa no cambia.
    let f2 = fila(&e.excel, 2);
    assert!(f2.activa);
    assert_eq!(f2.notas, "Nota previa");
}

#[test]
fn la_segunda_corrida_no_reprocesa() {
    let e = entorno();
    let mut fuente = FuenteFalsa {
        correos: vec![correo("1", CT, "Nuevo estado en Ingeniero de Soporte N1")],
        ..Default::default()
    };
    assert_eq!(correr(&e, &mut fuente, AHORA).unwrap().correos_nuevos, 1);
    let r = correr(&e, &mut fuente, AHORA + 3600).unwrap();
    assert_eq!(r.correos_nuevos, 0);
}

#[test]
fn los_avances_no_tocan_el_excel() {
    let e = entorno();
    let antes = std::fs::read(&e.excel).unwrap();
    let mut c = correo(
        "1",
        CT,
        "Alex, tienes novedades en tu postulación a Ingeniero de Soporte N1",
    );
    c.cuerpo = Some(cuerpo_ct("Visto"));
    let mut fuente = FuenteFalsa {
        correos: vec![c],
        ..Default::default()
    };
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.acciones, 1);
    assert_eq!(std::fs::read(&e.excel).unwrap(), antes);
    let v =
        e.db.vacantes()
            .unwrap()
            .into_iter()
            .find(|v| v.fila_excel == Some(2))
            .unwrap();
    assert_eq!(v.estado, "CV Visto");
}

/// Cuerpo de Computrabajo con el código de estado en el enlace.
fn cuerpo_ct(codigo: &str) -> String {
    format!(
        "Hay un cambio en tu candidatura\n[enlaces]\nhttps://ct.com/?utm_campaign=auto_cand_Match{codigo}"
    )
}

#[test]
fn rechazo_sin_empresa_cierra_solo_con_puesto_exacto() {
    let e = entorno();
    let mut exacto = correo(
        "1",
        CT,
        "Alex, tienes novedades en tu postulación a Operador de monitoreo",
    );
    exacto.cuerpo = Some(cuerpo_ct("Descartado"));
    let mut parcial = correo(
        "2",
        CT,
        "Alex, tienes novedades en tu postulación a Ingeniero de Soporte N1 Senior",
    );
    parcial.cuerpo = Some(cuerpo_ct("Descartado"));
    let mut fuente = FuenteFalsa {
        correos: vec![exacto, parcial],
        ..Default::default()
    };
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert_eq!(r.revisar, 1);
    let f3 = fila(&e.excel, 3);
    assert!(!f3.activa);
    assert_eq!(f3.estado, "Rechazado");
    assert!(fila(&e.excel, 2).activa, "el parecido no se cierra");
}

#[test]
fn entrevista_genera_aviso_urgente_y_pendiente() {
    let e = entorno();
    let mut fuente = FuenteFalsa {
        correos: vec![correo("1", "rh@empresa.mx", "Invitación a entrevista")],
        ..Default::default()
    };
    correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(
        e.db.avisos_sin_notificar(NivelAviso::Urgente)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(e.db.pendientes_abiertos().unwrap(), 1);
}

#[test]
fn cierre_sin_vacante_identificada_queda_para_revisar() {
    let e = entorno();
    let antes = std::fs::read(&e.excel).unwrap();
    let mut fuente = FuenteFalsa {
        correos: vec![correo(
            "1",
            "info@occ.com.mx",
            "El proceso con esta vacante terminó",
        )],
        ..Default::default()
    };
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.revisar, 1);
    assert_eq!(std::fs::read(&e.excel).unwrap(), antes);
}

#[cfg(windows)]
#[test]
fn excel_bloqueado_se_reintenta_en_la_siguiente_corrida() {
    use std::os::windows::fs::OpenOptionsExt;
    let e = entorno();
    let mut fuente = FuenteFalsa {
        correos: vec![correo(
            "1",
            CT,
            "Proceso finalizado: Operador de monitoreo (PRISMA)",
        )],
        ..Default::default()
    };
    {
        // Excel tiene el archivo abierto (sin compartir escritura; sí lectura).
        let _bloqueo = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&e.excel)
            .unwrap();
        let r = correr(&e, &mut fuente, AHORA).unwrap();
        assert!(r.excel_bloqueado);
        assert_eq!(r.cambios_excel_aplicados, 0);
    }
    assert!(fila(&e.excel, 3).activa);
    let r = correr(&e, &mut fuente, AHORA + 3600).unwrap();
    assert_eq!(r.correos_nuevos, 0);
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert!(!fila(&e.excel, 3).activa);
}

#[test]
fn corrida_guarda_lo_capturado() {
    let e = entorno();
    let mut c = correo(
        "1",
        CT,
        "Alex, tienes novedades en tu postulación a Técnico de Fibra Óptica",
    );
    c.cuerpo = Some(cuerpo_ct("Visto"));
    let mut fuente = FuenteFalsa {
        correos: vec![c],
        ..Default::default()
    };
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.sin_coincidencia, 1);
    let lista = e.db.eventos_por_revisar().unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].puesto, "tecnico de fibra optica");
    assert_eq!(lista[0].empresa, "");
    assert_eq!(lista[0].reglas, "ct-visto");
}

#[test]
fn corrida_exitosa_limpia_la_marca_de_sesion_caducada() {
    let e = entorno();
    e.db.marcar_sin_sesion("personal@x.com", true).unwrap();
    let (mut t, mut p) = (falsa(Vec::new()), falsa(Vec::new()));
    correr_dos(&e, &mut t, &mut p, Vec::new(), AHORA).unwrap();
    assert!(!e.db.sin_sesion("personal@x.com").unwrap());
}

// ---- Calendario ----

/// Un solo calendario "Mío" con un evento, o el error indicado.
struct AgendaFalsa {
    titulo: &'static str,
    error: Option<fn() -> Error>,
    consultas: usize,
}

fn agenda(titulo: &'static str) -> AgendaFalsa {
    AgendaFalsa {
        titulo,
        error: None,
        consultas: 0,
    }
}

impl FuenteCalendario for AgendaFalsa {
    fn calendarios(&mut self) -> Resultado<Vec<CalendarioRemoto>> {
        self.consultas += 1;
        Ok(vec![CalendarioRemoto {
            google_id: "mio".into(),
            nombre: "Mío".into(),
            elegido: true,
        }])
    }
    fn eventos(&mut self, _: &str, _: i64, _: i64) -> Resultado<Vec<EventoRemoto>> {
        if let Some(e) = self.error {
            return Err(e());
        }
        Ok(vec![EventoRemoto {
            uid: self.titulo.into(),
            titulo: self.titulo.into(),
            inicio: "2026-12-20T10:00:00".into(),
            fin: "2026-12-20T11:00:00".into(),
            todo_el_dia: false,
            ubicacion: String::new(),
            enlace: String::new(),
        }])
    }
}

/// Corrida con las dos cuentas y sus calendarios.
fn correr_agendas(
    e: &Entorno,
    correo_personal: &mut FuenteFalsa,
    trabajo: &mut AgendaFalsa,
    personal: &mut AgendaFalsa,
) -> ResumenCorrida {
    let t = cuenta(e, "Trabajo", "yo@gmail.com");
    let p = cuenta(e, "Personal", "personal@x.com");
    ejecutar(
        &e.cfg,
        &e.db,
        &e.reglas,
        &mut [
            CuentaFuente {
                cuenta: p,
                trabajo: false,
                fuente: correo_personal,
                calendario: Some(personal),
            },
            CuentaFuente {
                cuenta: t,
                trabajo: true,
                fuente: &mut falsa(Vec::new()),
                calendario: Some(trabajo),
            },
        ],
        Vec::new(),
        AHORA,
    )
    .unwrap()
}

fn titulos(e: &Entorno) -> Vec<String> {
    let l = e.db.eventos_calendario().unwrap();
    l.into_iter().map(|x| x.titulo).collect()
}

#[test]
fn falla_calendario_conserva_eventos_y_correo() {
    let e = entorno();
    let (mut t, mut p) = (agenda("Junta"), agenda("Cena"));
    let r = correr_agendas(&e, &mut falsa(Vec::new()), &mut t, &mut p);
    assert_eq!((r.eventos_calendario, r.errores.len()), (2, 0));

    p.error = Some(|| Error::Google("sin red".into()));
    t.titulo = "Junta movida";
    let mut correos = falsa(vec![correo("c1", "banco@x.com", "Hola")]);
    let r = correr_agendas(&e, &mut correos, &mut t, &mut p);
    assert_eq!(r.errores, ["Calendario de Personal: Google: sin red"]);
    assert_eq!(r.correos_nuevos, 1);
    assert_eq!(titulos(&e), ["Cena", "Junta movida"]);
    assert_eq!(
        e.db.meta_leer("ultima_corrida_ok:personal@x.com").unwrap(),
        Some(AHORA.to_string())
    );
    assert_eq!(e.db.ultima_ejecucion().unwrap().unwrap().1, "parcial");
}

#[test]
fn sin_permiso_no_marca_sin_sesion() {
    let e = entorno();
    let (mut t, mut p) = (agenda("Junta"), agenda("Cena"));
    p.error = Some(|| Error::CalendarioSinPermiso);
    let r = correr_agendas(&e, &mut falsa(Vec::new()), &mut t, &mut p);
    assert_eq!(
        r.errores,
        [
            "No diste permiso para ver el calendario de Personal. Conéctala de nuevo y marca esa casilla."
        ]
    );
    assert!(r.sin_sesion.is_empty());
    assert!(!e.db.sin_sesion("personal@x.com").unwrap());
}

#[test]
fn api_apagada_se_dice_una_vez() {
    let e = entorno();
    let (mut t, mut p) = (agenda("Junta"), agenda("Cena"));
    t.error = Some(|| Error::CalendarioApagado);
    p.error = Some(|| Error::CalendarioApagado);
    let r = correr_agendas(&e, &mut falsa(Vec::new()), &mut t, &mut p);
    assert_eq!(
        r.errores,
        ["Falta habilitar Google Calendar API en tu proyecto de Google Cloud."]
    );
}

#[test]
fn sesion_caducada_en_calendario_marca_sin_sesion() {
    let e = entorno();
    let (mut t, mut p) = (agenda("Junta"), agenda("Cena"));
    p.error = Some(|| Error::SinSesion);
    let r = correr_agendas(&e, &mut falsa(Vec::new()), &mut t, &mut p);
    assert_eq!(r.sin_sesion, ["Personal"]);
    assert!(e.db.sin_sesion("personal@x.com").unwrap());
}

#[test]
fn correo_sin_sesion_no_intenta_calendario() {
    let e = entorno();
    let (mut t, mut p) = (agenda("Junta"), agenda("Cena"));
    let mut caducada = FuenteFalsa {
        sin_sesion: true,
        ..Default::default()
    };
    let r = correr_agendas(&e, &mut caducada, &mut t, &mut p);
    assert_eq!(p.consultas, 0);
    assert_eq!(r.sin_sesion, ["Personal"]);
    assert_eq!(titulos(&e), ["Junta"]);
}

// ---- Modo «Tengo trabajo» ----

const INDEED: &str = "Indeed <alertas@jobalert.indeed.com>";

fn tengo_trabajo(e: &Entorno) {
    e.db.guardar_salario(1_000_000, "quincena").unwrap();
    let p = trabajo::Preferencias {
        con_trabajo: true,
        sueldo_minimo: None,
        dias_sin_respuesta: 30,
    };
    trabajo::guardar_preferencias(&e.db, &p).unwrap();
}

/// Los avisos urgentes que se mostrarían.
fn urgentes(e: &Entorno) -> usize {
    e.db.avisos_sin_notificar(NivelAviso::Urgente)
        .unwrap()
        .len()
}

#[test]
fn las_recomendaciones_no_se_registran_en_ningun_modo() {
    for con_trabajo in [false, true] {
        let e = entorno();
        if con_trabajo {
            tengo_trabajo(&e);
        }
        let mut alerta = correo("1", INDEED, "Analista en Ejemplo y 2 empleos más");
        alerta.cuerpo = Some("Analista\nTienda Ejemplo - CDMX\n$90,000 por mes".into());
        let mut fuente = falsa(vec![
            alerta,
            correo("2", CT, "Tienes postulaciones pendientes de enviar"),
            correo("3", CT, "Alex, tu candidatura avanza en algo sin regla"),
        ]);
        correr(&e, &mut fuente, AHORA).unwrap();
        assert_eq!(urgentes(&e), 0);
        assert!(e.db.correos().unwrap().is_empty());
        // Lo que habla de una postulación propia sí queda, para poder escribirle una regla.
        let vistos = e.db.correos_recientes("2000", 10).unwrap();
        assert_eq!(vistos.len(), 1);
        assert!(vistos[0].asunto.contains("tu candidatura"));
    }
}

/// Un estado con aviso, para una vacante del Excel de prueba.
const FINALISTA: &str = r#"
[[regla]]
id = "finalista"
asunto = ["finalista"]
plataforma = "Computrabajo"
capturar = { campo = "asunto", patron = 'finalista:\s*(?P<puesto>.+?)\s*$' }
estado = "Finalista"
aviso = "urgente"
"#;

#[test]
fn recien_actualizada_lee_los_sueldos_del_excel() {
    let e = entorno();
    let mut filas = leer_hoja(&e.excel, "Datos").unwrap().filas;
    filas.iter_mut().for_each(|f| f.sueldo.clear());
    e.db.sincronizar_vacantes(&filas, AHORA).unwrap();
    tengo_trabajo(&e);
    assert!(trabajo::postulaciones(&e.db).unwrap().is_empty());
    trabajo::completar_sueldos(&e.cfg, &e.db, AHORA).unwrap();
    let lista = trabajo::postulaciones(&e.db).unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].empresa, "PRISMA");
}

#[test]
fn con_trabajo_solo_avisa_si_la_postulacion_paga_mas() {
    let mut e = entorno();
    e.reglas = MotorReglas::desde_toml(FINALISTA).unwrap();
    tengo_trabajo(&e);
    // Dice «A convenir» en el Excel; el sueldo del correo es de otra vacante recomendada.
    let mut c = correo("1", CT, "Finalista: Ingeniero de Soporte N1");
    c.cuerpo = Some("Otras vacantes\nTécnico\n$90,000 por mes".into());
    correr(&e, &mut falsa(vec![c]), AHORA).unwrap();
    assert_eq!(urgentes(&e), 0);
    // Esta dice hasta $30,000 en el Excel.
    let c = correo("2", CT, "Finalista: Operador de monitoreo");
    correr(&e, &mut falsa(vec![c]), AHORA + 60).unwrap();
    assert_eq!(urgentes(&e), 1);
}

#[test]
fn con_trabajo_calla_postulaciones_pero_cierra_en_el_excel() {
    let e = entorno();
    tengo_trabajo(&e);
    let mut fuente = falsa(vec![
        correo(
            "1",
            CT,
            "Proceso finalizado: Operador de monitoreo (PRISMA)",
        ),
        correo("2", CT, "Proceso finalizado: Puesto que no existe (NADIE)"),
        correo("3", "RH <rh@ejemplo.mx>", "Invitación a entrevista"),
    ]);
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert_eq!(fila(&e.excel, 3).estado, "Finalizado");
    assert_eq!(r.revisar + r.sin_coincidencia, 0);
    assert!(e.db.eventos_por_revisar().unwrap().is_empty());
    assert!(e.db.pendientes().unwrap().is_empty());
    assert!(
        e.db.avisos_sin_notificar(NivelAviso::Urgente)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn con_trabajo_avisa_una_entrevista_que_paga_mas() {
    let e = entorno();
    tengo_trabajo(&e);
    let mut c = correo("1", "RH <rh@ejemplo.mx>", "Invitación a entrevista");
    c.cuerpo = Some("Hola.\nSueldo: $40,000 mensuales".into());
    correr(&e, &mut falsa(vec![c]), AHORA).unwrap();
    assert_eq!(
        e.db.avisos_sin_notificar(NivelAviso::Urgente)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn con_trabajo_lo_personal_sigue_igual() {
    let mut e = entorno();
    e.reglas = MotorReglas::desde_toml(PAGO).unwrap();
    tengo_trabajo(&e);
    let c = correo("1", "Banco <b@ejemplo.mx>", "Estado de cuenta");
    correr(&e, &mut falsa(vec![c]), AHORA).unwrap();
    assert_eq!(e.db.pendientes().unwrap().len(), 1);
}

#[test]
fn lo_que_se_abre_en_gmail_queda_leido() {
    let e = entorno();
    let mut fuente = falsa(vec![
        correo("1", "Google <x@accounts.google.com>", "Security alert"),
        correo("2", "Escuela <x@ejemplo.mx>", "Aviso"),
    ]);
    correr(&e, &mut fuente, AHORA).unwrap();
    let leidos = || -> Vec<(String, bool)> {
        let mut l: Vec<_> =
            e.db.correos_recientes("2000", 10)
                .unwrap()
                .into_iter()
                .map(|c| (c.asunto, c.leido))
                .collect();
        l.sort();
        l
    };
    assert!(leidos().iter().all(|(_, leido)| !leido));
    // Se abre en Gmail; la siguiente revisión se entera, aunque el correo no sea nuevo.
    fuente.leidos.push("1".into());
    correr(&e, &mut fuente, AHORA + 3600).unwrap();
    assert_eq!(
        leidos(),
        [("Aviso".into(), false), ("Security alert".into(), true)]
    );
}

#[test]
fn leer_en_una_cuenta_no_marca_los_de_otra() {
    let e = entorno();
    correr(
        &e,
        &mut falsa(vec![correo("1", "A <a@ejemplo.mx>", "Uno")]),
        AHORA,
    )
    .unwrap();
    let otra = cuenta(&e, "Personal", "otra@gmail.com");
    e.db.marcar_leidos(otra.id, false, 0, &[]).unwrap();
    assert!(!e.db.correos_recientes("2000", 10).unwrap()[0].leido);
}

const DIA: i64 = 24 * 3600;
const OCC: &str = "OCC <postulaciones@occ.com.mx>";

fn cierre_occ(id: &str, puesto: &str) -> CorreoEntrante {
    let mut c = correo(id, OCC, "Actualizamos el estado de tu postulación");
    c.cuerpo = Some(format!(
        "Revisa estas nuevas vacantes que se ajustan a tu perfil.\n{puesto}\nOtra Ejemplo · CDMX\n"
    ));
    c
}

fn plazo(e: &Entorno, dias: u32) {
    let mut p = trabajo::preferencias(&e.db).unwrap();
    p.dias_sin_respuesta = dias;
    trabajo::guardar_preferencias(&e.db, &p).unwrap();
}

#[test]
fn sin_respuesta_en_el_plazo_se_rechaza_y_se_anota_en_el_excel() {
    let e = entorno();
    // La fila 3 recibe un correo; la 2 no tiene ninguno.
    let mut c = correo("1", CT, "Tu CV fue visto: Operador de monitoreo (PRISMA)");
    c.fecha = AHORA + 20 * DIA;
    let mut fuente = falsa(vec![]);
    correr(&e, &mut fuente, AHORA).unwrap();
    let id2 = e.db.vacantes().unwrap()[0].id;
    let id3 = e.db.vacantes().unwrap()[1].id;
    let evento = e.db.insertar_evento(
        &pendientes_core::db::NuevoEvento {
            gmail_id: "1".into(),
            asunto: c.asunto.clone(),
            fecha: c.fecha,
            resultado: "ok".into(),
            vacante_id: Some(id3),
            ..Default::default()
        },
        AHORA,
    );
    evento.unwrap();

    let r = correr(&e, &mut fuente, AHORA + 29 * DIA).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 0);

    let r = correr(&e, &mut fuente, AHORA + 31 * DIA).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    let f = fila(&e.excel, 2);
    assert!(!f.activa);
    assert_eq!(f.estado, "Rechazado");
    assert!(f.notas.starts_with("Nota previa\n["), "{}", f.notas);
    assert!(f.notas.ends_with("Sin respuesta en 30 días"), "{}", f.notas);
    assert_eq!(e.db.historial(id2).unwrap()[0].origen, "plazo");
    assert!(fila(&e.excel, 3).activa);

    // Su último correo fue el día 20: vence después del 50.
    correr(&e, &mut fuente, AHORA + 51 * DIA).unwrap();
    assert!(!fila(&e.excel, 3).activa);
}

#[test]
fn el_plazo_se_puede_apagar_y_no_corre_si_fallo_el_correo() {
    let e = entorno();
    let mut fuente = falsa(vec![]);
    correr(&e, &mut fuente, AHORA).unwrap();
    plazo(&e, 0);
    correr(&e, &mut fuente, AHORA + 90 * DIA).unwrap();
    assert!(fila(&e.excel, 2).activa);

    // Sin haber leído el correo no se sabe si contestaron.
    plazo(&e, 30);
    fuente.sin_sesion = true;
    correr(&e, &mut fuente, AHORA + 91 * DIA).unwrap();
    assert!(fila(&e.excel, 2).activa);
}

#[test]
fn una_que_se_reabre_en_el_excel_empieza_de_nuevo_el_plazo() {
    let e = entorno();
    let mut fuente = falsa(vec![]);
    correr(&e, &mut fuente, AHORA).unwrap();
    correr(&e, &mut fuente, AHORA + 31 * DIA).unwrap();
    assert!(!fila(&e.excel, 2).activa);
    comun::crear_excel(&e.excel);
    correr(&e, &mut fuente, AHORA + 32 * DIA).unwrap();
    assert!(fila(&e.excel, 2).activa);
}

#[test]
fn cierre_de_occ_se_aplica_a_la_vacante_que_dice_el_cuerpo() {
    let e = entorno();
    let mut filas = leer_hoja(&e.excel, "Datos").unwrap().filas;
    filas[1].plataforma = "OCC".into();
    e.db.sincronizar_vacantes(&filas, AHORA).unwrap();
    // El Excel de prueba dice Computrabajo en la fila 2 y 3; la 4 es de OCC y ya está cerrada.
    let mut fuente = falsa(vec![cierre_occ("1", "Analista NOC")]);
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!(r.revisar, 0);
    let id =
        e.db.vacantes()
            .unwrap()
            .iter()
            .find(|v| v.puesto == "Analista NOC")
            .unwrap()
            .id;
    let u = e.db.ultimo_correo(id).unwrap().unwrap();
    assert_eq!(u.asunto, "Actualizamos el estado de tu postulación");
}

#[test]
fn los_cierres_viejos_sin_vacante_se_releen_una_vez() {
    let e = entorno();
    // Como los guardaba la 0.6.8: sin saber qué vacante era, y ya descartado por el usuario.
    let mut c = cierre_occ("1", "Operador de monitoreo");
    c.remitente = CT.into();
    let mut fuente = falsa(vec![]);
    correr(&e, &mut fuente, AHORA).unwrap();
    e.db.insertar_evento(
        &pendientes_core::db::NuevoEvento {
            gmail_id: "1".into(),
            remitente: OCC.into(),
            asunto: c.asunto.clone(),
            fecha: c.fecha,
            reglas: "occ-terminado".into(),
            resultado: "descartado".into(),
            ..Default::default()
        },
        AHORA,
    )
    .unwrap();
    // Una vacante de OCC abierta.
    let ruta = e.excel.clone();
    comun::crear_excel_con(
        &ruta,
        &comun::hoja_datos().replacen("Computrabajo", "OCC", 2),
    );
    c.remitente = OCC.into();
    fuente.correos = vec![c];
    e.db.meta_escribir("releer_cierres", "1").unwrap();
    let r = correr(&e, &mut fuente, AHORA + 3600).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert_eq!(fila(&e.excel, 3).estado, "Finalizado");
    assert_eq!(
        e.db.meta_leer("releer_cierres").unwrap().as_deref(),
        Some("0")
    );
}

/// Raspberry: el Excel no está; los cierres esperan y la laptop los escribe sin tocar nada más.
#[test]
fn con_excel_remoto_el_cierre_espera_y_la_laptop_lo_escribe() {
    let mut e = entorno();
    let hoja = leer_hoja(&e.excel, "Datos").unwrap();
    e.db.sincronizar_vacantes(&hoja.filas, AHORA).unwrap();
    let antes = std::fs::read(&e.excel).unwrap();

    let laptop = e.cfg.clone();
    e.cfg.excel.remoto = true;
    e.cfg.excel.ruta = PathBuf::new();
    let mut fuente = falsa(vec![correo(
        "1",
        CT,
        "Proceso finalizado: Operador de monitoreo (PRISMA)",
    )]);
    let r = correr(&e, &mut fuente, AHORA).unwrap();
    assert_eq!((r.correos_nuevos, r.cambios_excel_aplicados), (1, 0));
    assert!(r.errores.is_empty(), "{:?}", r.errores);
    assert_eq!(e.db.cambios_excel_pendientes().unwrap().len(), 1);
    assert_eq!(std::fs::read(&e.excel).unwrap(), antes);

    // La laptop manda sus filas otra vez: el cierre en espera no se pierde.
    e.db.sincronizar_vacantes(&hoja.filas, AHORA).unwrap();
    let r = pendientes_core::corrida::escribir_cambios_en_espera(&laptop, &e.db, AHORA).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert_eq!(fila(&e.excel, 3).estado, "Finalizado");
    assert!(fila(&e.excel, 2).activa);
    assert_eq!(
        comun::leer_entrada(&e.excel, "xl/worksheets/sheet1.xml"),
        comun::VACANTES
    );
}

#[test]
fn sin_ruta_de_excel_solo_vale_si_es_remoto() {
    let texto = |excel: &str| {
        format!(
            "[google]\nclient_id='x'\nclient_secret='y'\ncorreo='yo@gmail.com'\n[excel]\n{excel}"
        )
    };
    assert!(Config::desde_toml(&texto(""), Path::new(".")).is_err());
    assert!(Config::desde_toml(&texto("remoto = true"), Path::new(".")).is_ok());
}
