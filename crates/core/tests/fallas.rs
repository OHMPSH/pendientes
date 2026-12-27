use pendientes_core::db::Db;
use pendientes_core::modelo::NivelAviso;
use pendientes_core::raspberry::fallas as f;

const T: i64 = 1_798_000_000;

fn archivo(hasta: &str, avisado: bool) -> String {
    format!(
        r#"{{"version":1,"revisado":"2026-12-26T11:35:04","fallas":[{{"id":"tele-1","servicio":"tele","nombre":"Tele",
        "detalle":"El vigilante no está activo.","desde":"2026-12-26T11:30:04","hasta":{hasta},"avisado":{avisado}}}]}}"#
    )
}

#[test]
fn se_guarda_una_vez_y_run_no_la_repite_al_celular() {
    let db = Db::en_memoria().unwrap();
    f::copiar(&db, &archivo("null", false), T).unwrap();
    f::copiar(&db, &archivo("null", false), T + 300).unwrap();
    let x = f::todas(&db).unwrap();
    assert_eq!(x.len(), 1);
    assert!(!x[0].avisada);
    assert_eq!(x[0].titulo(), "Falla en la Raspberry: Tele");
    assert_eq!(
        x[0].cuerpo(),
        "El vigilante no está activo. Desde las 11:30 del 26 dic."
    );
    assert_eq!(db.avisos_desde(NivelAviso::Urgente, "").unwrap().len(), 1);
    assert!(
        db.avisos_sin_notificar(NivelAviso::Urgente)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn lo_ya_avisado_no_se_olvida_al_volver_a_leer() {
    let db = Db::en_memoria().unwrap();
    f::copiar(&db, &archivo("null", false), T).unwrap();
    f::marcar_avisada(&db, "tele-1").unwrap();
    f::copiar(&db, &archivo("\"2026-12-26T11:50:04\"", false), T + 1200).unwrap();
    let x = &f::todas(&db).unwrap()[0];
    assert!(x.avisada);
    assert!(
        x.cuerpo()
            .ends_with("Ya volvió: de 11:30 a 11:50 del 26 dic.")
    );
}

#[test]
fn en_la_app_se_quita_al_verla_solo_si_ya_volvio() {
    let db = Db::en_memoria().unwrap();
    f::vistas(&db).unwrap();
    f::copiar(&db, &archivo("null", true), T).unwrap();
    f::vistas(&db).unwrap();
    assert_eq!(f::por_ver(&db).unwrap().len(), 1);
    f::copiar(&db, &archivo("\"2026-12-26T11:50:04\"", true), T + 1200).unwrap();
    assert!(f::por_ver(&db).unwrap().is_empty());
}

#[test]
fn un_archivo_mal_escrito_o_de_otra_version_no_borra_nada() {
    let db = Db::en_memoria().unwrap();
    f::copiar(&db, &archivo("null", true), T).unwrap();
    assert!(f::copiar(&db, "", T).is_err());
    assert!(f::copiar(&db, r#"{"version":2,"fallas":[]}"#, T).is_err());
    assert_eq!(f::todas(&db).unwrap().len(), 1);
}

#[test]
fn direccion_del_dashboard() {
    let leer = |t: &str| {
        toml::from_str::<pendientes_core::raspberry::Raspberry>(t)
            .unwrap()
            .dashboard_de_casa()
    };
    let base = "destino = \"pi@192.168.1.50\"\n";
    assert_eq!(leer(base), "https://192.168.1.50");
    let con = |d: &str| leer(&format!("{base}dashboard = \"{d}\""));
    assert_eq!(con("https://pi.local"), "https://pi.local");
    // Solo páginas web: lo demás no se abre.
    assert_eq!(con("C:/algo.exe"), "https://192.168.1.50");
}
