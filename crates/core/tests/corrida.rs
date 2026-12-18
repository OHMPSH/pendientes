//! Pruebas de una corrida completa con una fuente de correo falsa y un Excel temporal.

mod comun;

use std::path::{Path, PathBuf};

use pendientes_core::Resultado;
use pendientes_core::config::Config;
use pendientes_core::correo::{CorreoEntrante, FuenteCorreo};
use pendientes_core::corrida::ejecutar;
use pendientes_core::db::Db;
use pendientes_core::excel::leer_hoja;
use pendientes_core::modelo::NivelAviso;
use pendientes_core::reglas::MotorReglas;

const AHORA: i64 = 1_797_000_000;

struct FuenteFalsa {
    correos: Vec<CorreoEntrante>,
}

impl FuenteCorreo for FuenteFalsa {
    fn listar_desde(&mut self, desde: i64) -> Resultado<Vec<String>> {
        Ok(self
            .correos
            .iter()
            .filter(|c| c.fecha >= desde)
            .map(|c| c.id.clone())
            .collect())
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

#[test]
fn proceso_finalizado_cierra_la_fila_correcta() {
    let e = entorno();
    let mut fuente = FuenteFalsa {
        correos: vec![correo(
            "1",
            CT,
            "Proceso finalizado: Operador de monitoreo (PRISMA)",
        )],
    };
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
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
    };
    assert_eq!(
        ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA)
            .unwrap()
            .correos_nuevos,
        1
    );
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA + 3600).unwrap();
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
    let mut fuente = FuenteFalsa { correos: vec![c] };
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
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
    };
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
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
    };
    ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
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
    };
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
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
    };
    {
        // Excel tiene el archivo abierto (sin compartir escritura; sí lectura).
        let _bloqueo = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&e.excel)
            .unwrap();
        let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
        assert!(r.excel_bloqueado);
        assert_eq!(r.cambios_excel_aplicados, 0);
    }
    assert!(fila(&e.excel, 3).activa);
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA + 3600).unwrap();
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
    let mut fuente = FuenteFalsa { correos: vec![c] };
    let r = ejecutar(&e.cfg, &e.db, &e.reglas, &mut fuente, AHORA).unwrap();
    assert_eq!(r.sin_coincidencia, 1);
    let lista = e.db.eventos_por_revisar().unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].puesto, "tecnico de fibra optica");
    assert_eq!(lista[0].empresa, "");
    assert_eq!(lista[0].reglas, "ct-visto");
}
