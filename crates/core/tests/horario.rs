use chrono::{Local, TimeZone};
use pendientes_core::db::Db;
use pendientes_core::horario as h;

fn a_las(dia: u32, hora: u32, min: u32) -> i64 {
    let f = Local.with_ymd_and_hms(2026, 12, dia, hora, min, 0);
    f.unwrap().timestamp()
}

#[test]
fn tres_veces_al_dia_y_una_sola_vez_cada_una() {
    let db = Db::en_memoria().unwrap();
    assert_eq!(h::toca(&db, a_las(26, 6, 30)).unwrap(), None);
    for (hora, momento) in [(7, "T07:00"), (13, "T13:00"), (21, "T21:00")] {
        let m = h::toca(&db, a_las(26, hora, 0)).unwrap().unwrap();
        assert_eq!(m, format!("2026-12-26{momento}"));
        h::hecho(&db, &m).unwrap();
        assert_eq!(h::toca(&db, a_las(26, hora, 30)).unwrap(), None);
    }
    assert!(h::toca(&db, a_las(27, 7, 0)).unwrap().is_some());
}

#[test]
fn si_estuvo_apagada_solo_hace_el_mas_reciente_de_hoy() {
    let db = Db::en_memoria().unwrap();
    let m = h::toca(&db, a_las(26, 14, 10)).unwrap().unwrap();
    assert_eq!(m, "2026-12-26T13:00");
    h::hecho(&db, &m).unwrap();
    // El de anoche ya no se manda en la mañana.
    assert_eq!(h::toca(&db, a_las(27, 6, 0)).unwrap(), None);
}

#[test]
fn cambiar_las_horas_no_manda_uno_atrasado() {
    let db = Db::en_memoria().unwrap();
    let horas = ["20:30".to_string(), "08:00".to_string()];
    h::fijar(&db, &horas, a_las(26, 15, 0)).unwrap();
    assert_eq!(h::horas(&db).unwrap(), ["08:00", "20:30"]);
    assert_eq!(h::toca(&db, a_las(26, 15, 0)).unwrap(), None);
    assert!(h::toca(&db, a_las(26, 20, 30)).unwrap().is_some());
    h::fijar(&db, &[], a_las(26, 15, 0)).unwrap();
    assert_eq!(h::toca(&db, a_las(27, 22, 0)).unwrap(), None);
}

#[test]
fn solo_horas_en_que_corre_el_motor() {
    for buena in ["07:00", "13:30", "23:00"] {
        assert!(h::valida(buena), "{buena}");
    }
    for mala in ["06:30", "23:30", "7:00", "13:15", "24:00", "", "ñ:00"] {
        assert!(!h::valida(mala), "{mala}");
    }
}

#[test]
fn en_pantalla_sale_una_vez_aunque_la_otra_lo_rehaga() {
    let db = Db::en_memoria().unwrap();
    assert_eq!(h::por_mostrar(&db, a_las(26, 7, 5)).unwrap(), None);
    h::hecho(&db, "2026-12-26T07:00").unwrap();
    assert!(h::por_mostrar(&db, a_las(26, 7, 5)).unwrap().is_some());
    // La Raspberry volvió y lo hizo también: misma hora, no se repite.
    h::hecho(&db, "2026-12-26T07:00").unwrap();
    assert_eq!(h::por_mostrar(&db, a_las(26, 7, 35)).unwrap(), None);
    // La laptop se enciende al otro día: el de ayer ya no se avisa.
    h::hecho(&db, "2026-12-26T21:00").unwrap();
    assert_eq!(h::por_mostrar(&db, a_las(27, 6, 50)).unwrap(), None);
}
