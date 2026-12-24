//! Pruebas del presupuesto: apartados, movimientos, suscripciones, deudas y avisos.

use pendientes_core::db::{Apartado, Db, Deuda, Movimiento, Suscripcion};
use pendientes_core::modelo::NivelAviso;

const AHORA: i64 = 1_797_000_000;

fn sus(nombre: &str, monto: i64, proximo: &str) -> Suscripcion {
    Suscripcion {
        id: None,
        nombre: nombre.into(),
        monto,
        cada: 1,
        unidad: "mes".into(),
        proximo: proximo.into(),
        avisar: vec![7, 3, 1],
        cancelar: false,
    }
}

fn mov(tipo: &str, monto: i64, dia: &str) -> Movimiento {
    Movimiento {
        id: None,
        dia: dia.into(),
        tipo: tipo.into(),
        monto,
        concepto: "Algo".into(),
        apartado_id: None,
        deuda_id: None,
        suscripcion_id: None,
    }
}

fn titulos(db: &Db) -> Vec<String> {
    db.avisos_sin_notificar(NivelAviso::Urgente)
        .unwrap()
        .into_iter()
        .map(|a| format!("{} | {}", a.titulo, a.cuerpo))
        .collect()
}

#[test]
fn empieza_con_ahorro_del_20_y_se_puede_cambiar_todo() {
    let db = Db::en_memoria().unwrap();
    let p = db.presupuesto().unwrap();
    assert_eq!((p.salario, p.cada.as_str()), (0, "quincena"));
    let ahorro = &p.apartados[0];
    assert_eq!(
        (ahorro.clase.as_str(), ahorro.modo.as_str(), ahorro.valor),
        ("ahorro", "porcentaje", 20)
    );
    assert_eq!(p.apartados[1].modo, "automatico");

    db.guardar_salario(1_250_050, "mes").unwrap();
    assert!(db.guardar_salario(-1, "mes").is_err());
    assert!(db.guardar_salario(1, "siglo").is_err());
    db.guardar_apartado(&Apartado {
        valor: 15,
        ..ahorro.clone()
    })
    .unwrap();
    let nuevo = Apartado {
        id: None,
        nombre: " Mascotas ".into(),
        clase: "gasto".into(),
        modo: "monto".into(),
        valor: 50_000,
    };
    let id = db.guardar_apartado(&nuevo).unwrap();
    let p = db.presupuesto().unwrap();
    assert_eq!((p.salario, p.cada.as_str()), (1_250_050, "mes"));
    assert_eq!(p.apartados[0].valor, 15);
    assert_eq!(p.apartados.last().unwrap().nombre, "Mascotas");

    let mal = |modo: &str, valor| Apartado {
        modo: modo.into(),
        valor,
        ..nuevo.clone()
    };
    assert!(db.guardar_apartado(&mal("porcentaje", 101)).is_err());
    assert!(db.guardar_apartado(&mal("automatico", 0)).is_err());
    // Los fijos no se eliminan; los de gasto sí, y su historial queda.
    assert!(db.eliminar_apartado(p.apartados[0].id.unwrap()).is_err());
    db.guardar_movimiento(&Movimiento {
        apartado_id: Some(id),
        ..mov("egreso", 100, "2026-12-20")
    })
    .unwrap();
    db.eliminar_apartado(id).unwrap();
    let m = &db.presupuesto().unwrap().movimientos;
    assert_eq!((m.len(), m[0].apartado_id), (1, None));
}

#[test]
fn movimientos_del_mas_reciente_al_mas_antiguo() {
    let db = Db::en_memoria().unwrap();
    db.guardar_movimiento(&mov("egreso", 5_000, "2026-12-01"))
        .unwrap();
    let id = db
        .guardar_movimiento(&mov("ingreso", 900_000, "2026-12-15"))
        .unwrap();
    assert!(
        db.guardar_movimiento(&mov("egreso", 0, "2026-12-01"))
            .is_err()
    );
    assert!(db.guardar_movimiento(&mov("egreso", 1, "ayer")).is_err());
    assert!(
        db.guardar_movimiento(&mov("regalo", 1, "2026-12-01"))
            .is_err()
    );
    let m = db.presupuesto().unwrap().movimientos;
    assert_eq!((m[0].tipo.as_str(), m[1].monto), ("ingreso", 5_000));
    db.guardar_movimiento(&Movimiento {
        id: Some(id),
        ..mov("ingreso", 950_000, "2026-12-15")
    })
    .unwrap();
    assert_eq!(db.presupuesto().unwrap().movimientos[0].monto, 950_000);
    db.eliminar_movimiento(id).unwrap();
    assert!(db.eliminar_movimiento(id).is_err());
}

#[test]
fn los_cobros_pasan_al_historial_una_sola_vez() {
    let db = Db::en_memoria().unwrap();
    let id = db
        .guardar_suscripcion(&sus("Música", 7_000, "2027-01-31"))
        .unwrap();
    assert_eq!(db.registrar_cobros("2027-01-30").unwrap(), 0);
    // El 31 pasa por el 28 de febrero y vuelve al 31.
    assert_eq!(db.registrar_cobros("2027-03-01").unwrap(), 2);
    assert_eq!(db.registrar_cobros("2027-03-01").unwrap(), 0);
    let p = db.presupuesto().unwrap();
    assert_eq!(p.suscripciones[0].proximo, "2027-03-31");
    assert_eq!(p.movimientos[0].dia, "2027-02-28");
    assert_eq!(p.movimientos[0].suscripcion_id, Some(id));
    assert_eq!(p.movimientos[0].apartado_id, p.apartados[1].id);
    // Editar el precio no cambia la fecha ni lo ya registrado.
    db.guardar_suscripcion(&Suscripcion {
        monto: 8_000,
        ..p.suscripciones[0].clone()
    })
    .unwrap();
    assert_eq!(db.registrar_cobros("2027-04-30").unwrap(), 2);
    let p = db.presupuesto().unwrap();
    assert_eq!(p.suscripciones[0].proximo, "2027-05-31");
    assert_eq!(
        (p.movimientos[0].monto, p.movimientos[3].monto),
        (8_000, 7_000)
    );
    db.eliminar_suscripcion(id).unwrap();
    assert_eq!(db.presupuesto().unwrap().movimientos.len(), 4);
}

#[test]
fn anual_y_semanal() {
    let db = Db::en_memoria().unwrap();
    db.guardar_suscripcion(&Suscripcion {
        unidad: "anio".into(),
        ..sus("Dominio", 30_000, "2028-02-29")
    })
    .unwrap();
    db.guardar_suscripcion(&Suscripcion {
        unidad: "semana".into(),
        cada: 2,
        ..sus("Clases", 10_000, "2028-02-28")
    })
    .unwrap();
    db.registrar_cobros("2028-03-01").unwrap();
    let s = db.presupuesto().unwrap().suscripciones;
    assert_eq!(
        (s[0].proximo.as_str(), s[1].proximo.as_str()),
        ("2028-03-13", "2029-02-28")
    );
    assert!(db.guardar_suscripcion(&sus("", 1, "2028-01-01")).is_err());
    assert!(db.guardar_suscripcion(&sus("x", 0, "2028-01-01")).is_err());
    assert!(db.guardar_suscripcion(&sus("x", 1, "2028-02-30")).is_err());
}

#[test]
fn avisa_en_cada_plazo_sin_repetir() {
    let db = Db::en_memoria().unwrap();
    db.guardar_suscripcion(&sus("Música", 7_050, "2027-01-21"))
        .unwrap();
    for dia in ["2027-01-13", "2027-01-16", "2027-01-17"] {
        db.avisar_cobros(dia, AHORA).unwrap();
    }
    assert_eq!(
        titulos(&db),
        ["Música se cobra en 5 días | $70.50 el 21 ene."]
    );
    db.avisar_cobros("2027-01-20", AHORA).unwrap();
    assert_eq!(
        titulos(&db)[1],
        "Música se cobra mañana | $70.50 el 21 ene."
    );
}

#[test]
fn la_que_se_va_a_cancelar_avisa_y_no_se_registra() {
    let db = Db::en_memoria().unwrap();
    db.guardar_suscripcion(&Suscripcion {
        cancelar: true,
        avisar: vec![30, 7],
        ..sus("Nube", 40_000, "2027-10-04")
    })
    .unwrap();
    db.avisar_cobros("2027-09-04", AHORA).unwrap();
    assert_eq!(
        titulos(&db),
        ["Cancela Nube: se cobra en 30 días | $400 el 4 oct."]
    );
    assert_eq!(db.registrar_cobros("2027-11-01").unwrap(), 0);
    assert_eq!(
        db.presupuesto().unwrap().suscripciones[0].proximo,
        "2027-10-04"
    );
}

#[test]
fn deudas_con_abonos_y_aviso_del_pago() {
    let db = Db::en_memoria().unwrap();
    let d = Deuda {
        id: None,
        nombre: "Tarjeta".into(),
        total: 300_000,
        pago: 100_000,
        dia: Some(31),
    };
    let id = db.guardar_deuda(&d).unwrap();
    assert!(
        db.guardar_deuda(&Deuda {
            dia: Some(32),
            ..d.clone()
        })
        .is_err()
    );
    assert!(db.guardar_deuda(&Deuda { total: 0, ..d }).is_err());
    db.avisar_cobros("2027-02-25", AHORA).unwrap();
    assert_eq!(
        titulos(&db),
        ["Tarjeta: el pago vence en 3 días | $1000 el 28 feb."]
    );
    // El abono cae en Deudas aunque se pida otro apartado, y calla los avisos de ese mes.
    db.guardar_movimiento(&Movimiento {
        deuda_id: Some(id),
        apartado_id: Some(5),
        ..mov("egreso", 250_000, "2027-02-26")
    })
    .unwrap();
    db.avisar_cobros("2027-02-27", AHORA).unwrap();
    assert_eq!(titulos(&db).len(), 1);
    let p = db.presupuesto().unwrap();
    assert_eq!(p.movimientos[0].apartado_id, p.apartados[2].id);
    // Lo último que falta es menos que el pago mensual.
    db.avisar_cobros("2027-03-30", AHORA).unwrap();
    assert_eq!(
        titulos(&db)[1],
        "Tarjeta: el pago vence mañana | $500 el 31 mar."
    );
    db.eliminar_deuda(id).unwrap();
    assert_eq!(db.presupuesto().unwrap().movimientos[0].deuda_id, None);
}
