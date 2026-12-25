//! Prueba manual contra una COPIA del Excel real (no corre por defecto).
//! PENDIENTES_EXCEL_REAL=ruta.xlsx PENDIENTES_SALIDA=copia.xlsx cargo test --test excel_real -- --ignored

use pendientes_core::Resultado;
use pendientes_core::config::Config;
use pendientes_core::correo::{CorreoEntrante, FuenteCorreo};
use pendientes_core::corrida::{CuentaFuente, ejecutar};
use pendientes_core::db::Db;
use pendientes_core::excel::leer_hoja;
use pendientes_core::reglas::MotorReglas;

struct Uno(CorreoEntrante);

impl FuenteCorreo for Uno {
    fn listar_desde(&mut self, _: i64) -> Resultado<Vec<String>> {
        Ok(vec![self.0.id.clone()])
    }
    fn sin_leer(&mut self, _: i64) -> Resultado<Vec<String>> {
        Ok(vec![self.0.id.clone()])
    }
    fn encabezados(&mut self, _: &str) -> Resultado<CorreoEntrante> {
        Ok(self.0.clone())
    }
    fn cuerpo(&mut self, _: &str) -> Resultado<String> {
        Ok(String::new())
    }
}

#[test]
#[ignore]
fn cierra_una_vacante_en_copia_del_excel_real() {
    let original = std::env::var("PENDIENTES_EXCEL_REAL").expect("PENDIENTES_EXCEL_REAL");
    let salida = std::env::var("PENDIENTES_SALIDA").expect("PENDIENTES_SALIDA");
    std::fs::copy(&original, &salida).unwrap();
    let dir = tempfile::tempdir().unwrap();

    let hoja = leer_hoja(salida.as_ref(), "Datos").unwrap();
    let objetivo = hoja
        .filas
        .iter()
        .find(|f| f.activa && f.plataforma == "Computrabajo")
        .expect("una vacante activa de Computrabajo")
        .clone();
    println!(
        "Vacante elegida: fila {} — {} ({})",
        objetivo.fila, objetivo.puesto, objetivo.empresa
    );

    let cfg = Config::desde_toml(
        &format!(
            "[google]\nclient_id='x'\nclient_secret='y'\ncorreo='z'\n[excel]\nruta='{salida}'\n[rutas]\nrespaldos='{}'\n",
            dir.path().display()
        ),
        dir.path(),
    )
    .unwrap();
    let reglas = MotorReglas::desde_toml(include_str!("../../../reglas.toml")).unwrap();
    let db = Db::en_memoria().unwrap();
    let mut fuente = Uno(CorreoEntrante {
        id: "real-1".into(),
        remitente: "postulaciones@computrabajo.com".into(),
        asunto: format!(
            "Proceso finalizado: {} ({})",
            objetivo.puesto, objetivo.empresa
        ),
        fecha: pendientes_core::tiempo::ahora(),
        cuerpo: None,
        adelanto: String::new(),
    });
    let cuenta = db
        .asegurar_cuenta("Trabajo", &cfg.google.correo, "")
        .unwrap();
    let cuenta = db
        .cuentas()
        .unwrap()
        .into_iter()
        .find(|c| c.id == cuenta)
        .unwrap();
    let r = ejecutar(
        &cfg,
        &db,
        &reglas,
        &mut [CuentaFuente {
            cuenta,
            trabajo: true,
            fuente: &mut fuente,
            calendario: None,
        }],
        Vec::new(),
        pendientes_core::tiempo::ahora(),
    )
    .unwrap();
    println!("{r:?}");
    assert_eq!(r.cambios_excel_aplicados, 1);

    let despues = leer_hoja(salida.as_ref(), "Datos").unwrap();
    assert_eq!(despues.filas.len(), hoja.filas.len());
    for (a, d) in hoja.filas.iter().zip(&despues.filas) {
        if a.fila == objetivo.fila {
            assert!(!d.activa);
            assert_eq!(d.estado, "Finalizado");
            assert!(d.notas.starts_with(&a.notas));
        } else {
            assert_eq!(a, d, "la fila {} no debía cambiar", a.fila);
        }
    }
}
