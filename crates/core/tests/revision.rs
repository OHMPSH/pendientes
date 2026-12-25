//! Pruebas de la revisión manual (motor revisar / asignar / descartar).

mod comun;

use std::path::PathBuf;

use pendientes_core::config::Config;
use pendientes_core::db::{Db, NuevoEvento};
use pendientes_core::emparejar::sugerencias;
use pendientes_core::excel::leer_hoja;
use pendientes_core::modelo::{Estado, Plataforma};
use pendientes_core::reglas::MotorReglas;
use pendientes_core::revision::{asignar, descartar, descartar_todos, lista, recuperar};

const AHORA: i64 = 1_797_000_000;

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
        "[google]\nclient_id = \"x\"\nclient_secret = \"y\"\ncorreo = \"yo@gmail.com\"\n\
         [excel]\nruta = '{}'\n[rutas]\nrespaldos = '{}'\n",
        excel.display(),
        dir.path().join("respaldos").display()
    );
    let cfg = Config::desde_toml(&texto, dir.path()).unwrap();
    let db = Db::en_memoria().unwrap();
    db.sincronizar_vacantes(&leer_hoja(&excel, "Datos").unwrap().filas, AHORA)
        .unwrap();
    let reglas = MotorReglas::desde_toml(include_str!("../../../reglas.toml")).unwrap();
    Entorno {
        _dir: dir,
        excel,
        cfg,
        db,
        reglas,
    }
}

/// Inserta un correo pendiente de revisión con la regla indicada.
fn evento(db: &Db, regla: &str, asunto: &str, puesto: &str, resultado: &str) -> i64 {
    db.insertar_evento(
        &NuevoEvento {
            gmail_id: format!("{regla}-{asunto}"),
            remitente: "postulaciones@computrabajo.com".into(),
            asunto: asunto.into(),
            fecha: AHORA - 86_400,
            extracto: String::new(),
            reglas: regla.into(),
            resultado: resultado.into(),
            vacante_id: None,
            puesto: puesto.into(),
            empresa: String::new(),
            ..Default::default()
        },
        AHORA,
    )
    .unwrap()
}

fn fila(e: &Entorno, n: u32) -> pendientes_core::modelo::FilaDatos {
    leer_hoja(&e.excel, "Datos")
        .unwrap()
        .filas
        .into_iter()
        .find(|f| f.fila == n)
        .unwrap()
}

const RECHAZO: &str = "Alex, tienes novedades en tu postulación a Operador de monitoreo 2";

#[test]
fn asignar_rechazo_cierra_la_fila_y_escribe_excel() {
    let e = entorno();
    let id = evento(
        &e.db,
        "ct-descartado",
        RECHAZO,
        "operador de monitoreo 2",
        "revisar",
    );
    let r = asignar(&e.cfg, &e.db, &e.reglas, id, 3, AHORA).unwrap();
    assert_eq!(r.estado, Some(Estado::Rechazado));
    assert!(r.escrito_en_excel);
    assert!(!r.en_espera);

    let f3 = fila(&e, 3);
    assert!(!f3.activa);
    assert_eq!(f3.estado, "Rechazado");
    assert!(
        f3.notas.contains("Computrabajo: Alex, tienes novedades"),
        "{}",
        f3.notas
    );
    assert_eq!(e.db.evento(id).unwrap().unwrap().resultado, "asignado");
    assert!(fila(&e, 2).activa, "las demás filas no cambian");
}

#[test]
fn asignar_cv_visto_no_toca_excel() {
    let e = entorno();
    let antes = std::fs::read(&e.excel).unwrap();
    let id = evento(
        &e.db,
        "ct-visto",
        "Alex, tienes novedades en tu postulación a Soporte",
        "soporte",
        "sin_coincidencia",
    );
    let r = asignar(&e.cfg, &e.db, &e.reglas, id, 2, AHORA).unwrap();
    assert_eq!(r.estado, Some(Estado::CvVisto));
    assert!(!r.escrito_en_excel);
    assert_eq!(std::fs::read(&e.excel).unwrap(), antes);
    let v =
        e.db.vacantes()
            .unwrap()
            .into_iter()
            .find(|v| v.fila_excel == Some(2))
            .unwrap();
    assert_eq!(v.estado, "CV Visto");
    assert_eq!(
        e.db.historial(v.id).unwrap().last().unwrap().origen,
        "manual"
    );
}

#[test]
fn asignar_fila_inexistente_falla_sin_cambios() {
    let e = entorno();
    let id = evento(&e.db, "ct-descartado", RECHAZO, "x", "revisar");
    let err = asignar(&e.cfg, &e.db, &e.reglas, id, 99, AHORA).unwrap_err();
    assert!(err.to_string().contains("fila 99"), "{err}");
    assert_eq!(e.db.evento(id).unwrap().unwrap().resultado, "revisar");
}

#[test]
fn asignar_vacante_cerrada_falla_sin_cambios() {
    let e = entorno();
    let antes = std::fs::read(&e.excel).unwrap();
    let id = evento(&e.db, "ct-descartado", RECHAZO, "x", "revisar");
    let err = asignar(&e.cfg, &e.db, &e.reglas, id, 4, AHORA).unwrap_err();
    assert!(err.to_string().contains("cerrada"), "{err}");
    assert_eq!(e.db.evento(id).unwrap().unwrap().resultado, "revisar");
    assert_eq!(std::fs::read(&e.excel).unwrap(), antes);
}

#[test]
fn asignar_evento_sin_estado_solo_vincula() {
    let e = entorno();
    let antes = std::fs::read(&e.excel).unwrap();
    let id = evento(
        &e.db,
        "occ-expiro",
        "Actualización sobre tu postulación",
        "",
        "revisar",
    );
    let r = asignar(&e.cfg, &e.db, &e.reglas, id, 2, AHORA).unwrap();
    assert_eq!(r.estado, None);
    assert_eq!(std::fs::read(&e.excel).unwrap(), antes);
    assert_eq!(e.db.evento(id).unwrap().unwrap().resultado, "asignado");
}

#[cfg(windows)]
#[test]
fn asignar_con_excel_bloqueado_queda_en_espera() {
    use std::os::windows::fs::OpenOptionsExt;
    let e = entorno();
    let id = evento(&e.db, "ct-descartado", RECHAZO, "x", "revisar");
    {
        let _bloqueo = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&e.excel)
            .unwrap();
        let r = asignar(&e.cfg, &e.db, &e.reglas, id, 3, AHORA).unwrap();
        assert!(r.en_espera);
        assert!(!r.escrito_en_excel);
    }
    assert!(fila(&e, 3).activa);
    assert_eq!(e.db.cambios_excel_pendientes().unwrap().len(), 1);
    let r = pendientes_core::corrida::escribir_cambios_en_espera(&e.cfg, &e.db, AHORA).unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert!(!fila(&e, 3).activa);
}

#[test]
fn descartar_saca_el_evento_de_la_lista() {
    let e = entorno();
    let id = evento(
        &e.db,
        "occ-terminado",
        "Actualizamos el estado de tu postulación",
        "",
        "revisar",
    );
    assert_eq!(lista(&e.db, &e.reglas).unwrap().len(), 1);
    descartar(&e.db, id).unwrap();
    assert!(lista(&e.db, &e.reglas).unwrap().is_empty());
    assert!(descartar(&e.db, id).is_err(), "ya no está por revisar");
}

#[test]
fn lista_sugiere_filas_aun_sin_captura_guardada() {
    let e = entorno();
    // Evento viejo (antes de la migración 002): sin puesto guardado.
    evento(
        &e.db,
        "ct-visto",
        "Alex, tienes novedades en tu postulación a Operador de monitoreo",
        "",
        "revisar",
    );
    let l = lista(&e.db, &e.reglas).unwrap();
    assert_eq!(l[0].0.puesto, "operador de monitoreo");
    assert_eq!(l[0].1[0].fila_excel, Some(3));
}

#[test]
fn sugerencias_ordena_exactas_primero() {
    let e = entorno();
    let v = e.db.vacantes().unwrap();
    let s = sugerencias(
        &v,
        Some(Plataforma::Computrabajo),
        "ingeniero de soporte n1",
        "",
        3,
    );
    assert_eq!(s[0].fila_excel, Some(2));
    let s = sugerencias(&v, Some(Plataforma::Computrabajo), "operador", "prisma", 3);
    assert_eq!(s[0].fila_excel, Some(3));
    assert!(
        sugerencias(
            &v,
            Some(Plataforma::LinkedIn),
            "operador de monitoreo",
            "",
            3
        )
        .is_empty()
    );
}

#[test]
fn recuperar_devuelve_el_descartado_con_su_motivo() {
    let e = entorno();
    for motivo in ["revisar", "sin_coincidencia"] {
        let id = evento(&e.db, "occ-terminado", motivo, "", motivo);
        assert!(
            recuperar(&e.db, id, motivo).is_err(),
            "no estaba descartado"
        );
        descartar(&e.db, id).unwrap();
        assert!(recuperar(&e.db, id, "ok").is_err(), "motivo inválido");
        recuperar(&e.db, id, motivo).unwrap();
        assert_eq!(e.db.evento(id).unwrap().unwrap().resultado, motivo);
    }
    assert_eq!(lista(&e.db, &e.reglas).unwrap().len(), 2);
}

#[test]
fn descartar_todos_solo_cierra_los_que_se_vieron() {
    let e = entorno();
    let alta = |clave: &str| evento(&e.db, "occ-terminado", clave, "", "revisar");
    let (a, b) = (alta("Uno"), alta("Dos"));
    let ya = alta("Tres");
    descartar(&e.db, ya).unwrap();
    // Llegó mientras la lista estaba abierta: se queda por revisar.
    let nuevo = alta("Cuatro");
    assert_eq!(
        descartar_todos(&e.db, &[a, b, ya, 999]).unwrap(),
        vec![a, b]
    );
    let quedan = lista(&e.db, &e.reglas).unwrap();
    assert_eq!(quedan.len(), 1);
    assert_eq!(quedan[0].0.id, nuevo);
    // Se puede deshacer uno por uno.
    recuperar(&e.db, a, "revisar").unwrap();
    assert_eq!(lista(&e.db, &e.reglas).unwrap().len(), 2);
}
