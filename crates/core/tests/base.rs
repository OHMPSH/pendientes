//! Pruebas de las piezas base: normalización, estados y configuración.

use pendientes_core::config::Config;
use pendientes_core::modelo::{Estado, Plataforma, rango_texto};
use pendientes_core::texto::normalizar;

#[test]
fn normaliza_acentos_signos_y_espacios() {
    assert_eq!(
        normalizar("  Ingeniero de Soporte Técnico, N1 "),
        "ingeniero de soporte tecnico n1"
    );
    assert_eq!(normalizar("¿Sigue ACTIVA?"), "sigue activa");
    assert_eq!(normalizar("Ñandú  /  Pandapé"), "nandu pandape");
}

#[test]
fn estados_usan_el_vocabulario_del_excel() {
    assert_eq!(Estado::desde_texto("CV Visto"), Some(Estado::CvVisto));
    assert_eq!(Estado::desde_texto("cv visto"), Some(Estado::CvVisto));
    assert_eq!(
        Estado::desde_texto("Postulado (antes)"),
        Some(Estado::PostuladoAntes)
    );
    assert_eq!(Estado::desde_texto("Inventado"), None);
    assert_eq!(Estado::TestPendiente.como_texto(), "Test pendiente");
}

#[test]
fn rango_y_cierre() {
    assert!(Estado::Finalista.rango() > Estado::CvVisto.rango());
    assert!(Estado::EnProceso.rango() > Estado::Solicitado.rango());
    assert!(Estado::Finalizado.es_cierre());
    assert!(Estado::Rechazado.es_cierre());
    assert!(!Estado::Finalista.es_cierre());
    // Texto desconocido del Excel cuenta como el rango más bajo.
    assert_eq!(rango_texto("algo raro"), 0);
    assert_eq!(rango_texto("Finalista"), Estado::Finalista.rango());
}

#[test]
fn plataformas() {
    assert_eq!(
        Plataforma::desde_texto("Computrabajo"),
        Plataforma::Computrabajo
    );
    assert_eq!(Plataforma::desde_texto("occ"), Plataforma::Occ);
    assert_eq!(Plataforma::desde_texto("LinkedIn"), Plataforma::LinkedIn);
    assert_eq!(Plataforma::desde_texto("Indeed"), Plataforma::Otra);
}

#[test]
fn carga_la_configuracion_de_ejemplo() {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config.ejemplo.toml");
    let cfg = Config::cargar(std::path::Path::new(ruta)).expect("config de ejemplo válida");
    assert_eq!(cfg.revision.dias_iniciales, 90);
    assert_eq!(cfg.excel.hoja, "Datos");
    assert_eq!(cfg.excel.respaldos, 5);
    assert!(
        cfg.google
            .client_id
            .ends_with(".apps.googleusercontent.com")
    );
}

#[test]
fn config_sin_avisos_no_activa_ntfy() {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config.ejemplo.toml");
    let cfg = Config::cargar(std::path::Path::new(ruta)).unwrap();
    assert_eq!(cfg.avisos.ntfy_tema, None);
    assert_eq!(cfg.avisos.ntfy_servidor, "https://ntfy.sh");

    let texto =
        std::fs::read_to_string(ruta).unwrap() + "\n[avisos]\nntfy_tema = \"pendientes-xyz\"\n";
    let cfg = Config::desde_toml(&texto, std::path::Path::new(".")).unwrap();
    assert_eq!(cfg.avisos.ntfy_tema.as_deref(), Some("pendientes-xyz"));
}
