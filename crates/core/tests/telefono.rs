//! La visita del teléfono: vincular, entrar solo con llave, ver los datos y guardar cambios.

use pendientes_core::db::{Db, Deuda, PendienteGuardar};
use pendientes_core::resumen_dia;
use pendientes_core::telefono::acceso::Accesos;
use pendientes_core::telefono::{atender, ruta_accesos};
use serde_json::{Value, json};
use tempfile::TempDir;

const AHORA: i64 = 1_798_300_800; // 26 dic 2026

struct Prueba {
    _dir: TempDir,
    base: std::path::PathBuf,
}

impl Prueba {
    fn nueva() -> Prueba {
        let dir = TempDir::new().unwrap();
        let base = dir.path().join("pendientes.db");
        Db::abrir(&base).unwrap();
        Prueba { _dir: dir, base }
    }

    fn db(&self) -> Db {
        Db::abrir(&self.base).unwrap()
    }

    fn accesos(&self) -> Accesos {
        Accesos::abrir(&ruta_accesos(&self.base)).unwrap()
    }

    fn crudo(&self, pedido: &[u8], ahora: i64) -> (String, String) {
        let mut salida = Vec::new();
        atender(pedido, &mut salida, &self.base, ahora).unwrap();
        let texto = String::from_utf8_lossy(&salida).into_owned();
        let (cabeza, cuerpo) = texto.split_once("\r\n\r\n").unwrap();
        (cabeza.into(), cuerpo.into())
    }

    fn pedir(&self, metodo: &str, ruta: &str, llave: &str, cuerpo: &str) -> (String, String) {
        let pedido = format!(
            "{metodo} {ruta} HTTP/1.0\r\nHost: x\r\nX-Pendientes: 1\r\nCookie: a=b; __Host-pendientes={llave}\r\n\
             Content-Length: {}\r\n\r\n{cuerpo}",
            cuerpo.len()
        );
        self.crudo(pedido.as_bytes(), AHORA)
    }

    fn vinculado(&self) -> String {
        let a = self.accesos();
        let codigo = a.nuevo_codigo(AHORA).unwrap();
        a.vincular(&codigo, "P30", AHORA).unwrap().unwrap()
    }

    fn cambiar(&self, llave: &str, cambios: Value) -> Value {
        let (cabeza, cuerpo) = self.pedir("POST", "/cambios", llave, &cambios.to_string());
        assert!(cabeza.starts_with("HTTP/1.1 200"), "{cabeza}\n{cuerpo}");
        serde_json::from_str(&cuerpo).unwrap()
    }
}

fn pendiente(titulo: &str) -> PendienteGuardar {
    PendienteGuardar {
        id: None,
        titulo: titulo.into(),
        notas: "nota".into(),
        fecha_limite: None,
        prioridad: 2,
        hecho: false,
        lista: "Personal".into(),
    }
}

#[test]
fn sin_llave_solo_se_ve_la_pagina_vacia() {
    let p = Prueba::nueva();
    p.db()
        .guardar_pendiente(&pendiente("Secreto"), AHORA)
        .unwrap();
    for ruta in ["/", "/app.js", "/sw.js", "/estilo.css"] {
        let (cabeza, cuerpo) = p.pedir("GET", ruta, "", "");
        assert!(cabeza.starts_with("HTTP/1.1 200"), "{ruta}");
        assert!(cabeza.contains("Content-Security-Policy"));
        assert!(!cuerpo.contains("Secreto"));
    }
    for (metodo, ruta) in [("GET", "/datos"), ("POST", "/cambios")] {
        for llave in ["", "x", &"0".repeat(64)] {
            let (cabeza, cuerpo) = p.pedir(metodo, ruta, llave, "[]");
            assert!(cabeza.starts_with("HTTP/1.1 401"), "{metodo} {ruta}");
            assert!(!cuerpo.contains("Secreto") && !cabeza.contains("Set-Cookie"));
        }
    }
    for ruta in ["/otra", "/../pendientes.db", "/telefono.db", "//datos"] {
        assert!(p.pedir("GET", ruta, "", "").0.starts_with("HTTP/1.1 404"));
    }
}

#[test]
fn otro_sitio_no_puede_mandar_cambios_con_la_llave_del_telefono() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let sin_marca = format!(
        "POST /cambios HTTP/1.0\r\nCookie: __Host-pendientes={llave}\r\nContent-Length: 2\r\n\r\n[]"
    );
    assert!(
        p.crudo(sin_marca.as_bytes(), AHORA)
            .0
            .starts_with("HTTP/1.1 404")
    );
}

#[test]
fn el_codigo_sirve_una_vez_y_se_anula_al_fallar_o_vencer() {
    let p = Prueba::nueva();
    let a = p.accesos();
    let codigo = a.nuevo_codigo(AHORA).unwrap();
    assert_eq!(codigo.len(), 8);
    let cuerpo = json!({"codigo": codigo, "nombre": "MAR-LX3A"}).to_string();
    let (cabeza, _) = p.pedir("POST", "/vincular", "", &cuerpo);
    assert!(cabeza.starts_with("HTTP/1.1 200"));
    assert!(cabeza.contains("Secure; HttpOnly; SameSite=Strict"));
    assert_eq!(a.telefonos().unwrap()[0].nombre, "MAR-LX3A");
    // El mismo código ya no sirve.
    assert!(
        p.pedir("POST", "/vincular", "", &cuerpo)
            .0
            .starts_with("HTTP/1.1 403")
    );

    let codigo = a.nuevo_codigo(AHORA).unwrap();
    assert!(a.vincular(&codigo, "x", AHORA + 601).unwrap().is_none());
    let malo = if codigo == "00000000" {
        "00000001"
    } else {
        "00000000"
    };
    for _ in 0..5 {
        assert!(a.vincular(malo, "x", AHORA).unwrap().is_none());
    }
    assert!(a.vincular(&codigo, "x", AHORA).unwrap().is_none());
}

#[test]
fn al_desvincular_la_llave_deja_de_servir() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let (cabeza, _) = p.pedir("GET", "/datos", &llave, "");
    assert!(cabeza.starts_with("HTTP/1.1 200") && cabeza.contains("Max-Age=34560000"));
    assert!(
        p.pedir("GET", "/acceso", "x", "")
            .0
            .starts_with("HTTP/1.1 401")
    );
    // La llave no queda escrita en la Raspberry.
    let archivo = std::fs::read(ruta_accesos(&p.base)).unwrap();
    assert!(!archivo.windows(64).any(|v| v == llave.as_bytes()));
    assert!(
        p.pedir("GET", "/acceso", &llave, "")
            .0
            .starts_with("HTTP/1.1 200")
    );
    assert_eq!(p.accesos().desvincular(None).unwrap(), 1);
    assert!(
        p.pedir("GET", "/datos", &llave, "")
            .0
            .starts_with("HTTP/1.1 401")
    );
}

#[test]
fn si_nada_cambio_no_se_vuelve_a_mandar() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let (cabeza, _) = p.pedir("GET", "/datos", &llave, "");
    let etiqueta = cabeza
        .lines()
        .find_map(|l| l.strip_prefix("ETag: "))
        .unwrap();
    // Nginx la marca como débil al comprimir.
    let pedido = format!(
        "GET /datos HTTP/1.0\r\nX-Pendientes: 1\r\nCookie: __Host-pendientes={llave}\r\nIf-None-Match: W/{etiqueta}\r\n\r\n"
    );
    let (cabeza, cuerpo) = p.crudo(pedido.as_bytes(), AHORA + 60);
    assert!(
        cabeza.starts_with("HTTP/1.1 304") && cuerpo.is_empty(),
        "{cabeza}"
    );
}

#[test]
fn guarda_cambios_una_sola_vez_y_sin_perder_las_notas() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let id = p
        .db()
        .guardar_pendiente(&pendiente("Pagar luz"), AHORA)
        .unwrap();
    let nuevo = json!({"id": "a1", "tipo": "pendiente_guardar", "titulo": " Comprar pan ", "limite": "2026-12-27",
                       "prioridad": 3, "lista": "Casa"});
    let editar = json!({"id": "a2", "tipo": "pendiente_guardar", "pendiente": id, "titulo": "Pagar la luz",
                        "limite": null, "prioridad": 1, "lista": "Casa"});
    p.cambiar(&llave, json!([nuevo, editar]));
    // Se perdió la respuesta y el teléfono lo manda otra vez.
    let d = p.cambiar(&llave, json!([nuevo, editar]));
    assert_eq!(d["pendientes"].as_array().unwrap().len(), 2);
    let editado = p
        .db()
        .pendientes()
        .unwrap()
        .into_iter()
        .find(|x| x.id == id)
        .unwrap();
    assert_eq!(
        (editado.titulo.as_str(), editado.notas.as_str()),
        ("Pagar la luz", "nota")
    );

    let hecho = json!({"id": "a3", "tipo": "pendiente_hecho", "pendiente": id, "hecho": true});
    let borrado = json!({"id": "a4", "tipo": "pendiente_hecho", "pendiente": 999, "hecho": true});
    let malo = json!({"id": "a5", "tipo": "pendiente_guardar", "titulo": "x", "limite": "31/12", "prioridad": 1, "lista": "Casa"});
    let d = p.cambiar(&llave, json!([hecho, borrado, malo]));
    assert_eq!(d["pendientes"].as_array().unwrap().len(), 1);
    assert_eq!(d["rechazados"], json!(["Esa fecha no es válida."]));
}

#[test]
fn pedidos_raros_no_tumban_nada() {
    let p = Prueba::nueva();
    let largo = format!("GET / HTTP/1.0\r\nX: {}\r\n\r\n", "a".repeat(20_000));
    let enorme = "POST /vincular HTTP/1.0\r\nX-Pendientes: 1\r\nContent-Length: 99999999\r\n\r\n";
    let negativo = "POST /vincular HTTP/1.0\r\nX-Pendientes: 1\r\nContent-Length: -1\r\n\r\n";
    for pedido in ["", "hola", "GET /\r\n", &largo, enorme, negativo] {
        let mut salida = Vec::new();
        atender(pedido.as_bytes(), &mut salida, &p.base, AHORA).unwrap();
        let salida = String::from_utf8_lossy(&salida);
        assert!(salida.starts_with("HTTP/1.1 400"), "{salida}");
    }
}

#[test]
fn el_resumen_se_pide_una_sola_vez_aunque_se_oprima_varias() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let archivo = p.base.with_file_name("pedir-resumen");
    let datos = |ahora: i64| -> Value {
        let pedido = format!(
            "GET /datos HTTP/1.0\r\nX-Pendientes: 1\r\nCookie: __Host-pendientes={llave}\r\n\r\n"
        );
        serde_json::from_str(&p.crudo(pedido.as_bytes(), ahora).1).unwrap()
    };
    // Ver los datos no pide nada: Claude solo se usa con el botón.
    assert_eq!(datos(AHORA)["haciendo"], json!(false));
    assert!(!archivo.exists());
    assert!(
        p.pedir("POST", "/resumen", "x", "")
            .0
            .starts_with("HTTP/1.1 401")
    );
    assert!(!archivo.exists());

    assert!(
        p.pedir("POST", "/resumen", &llave, "")
            .0
            .starts_with("HTTP/1.1 200")
    );
    assert_eq!(
        std::fs::read_to_string(&archivo).unwrap(),
        AHORA.to_string()
    );
    std::fs::write(&archivo, (AHORA - 5).to_string()).unwrap();
    p.pedir("POST", "/resumen", &llave, "");
    assert_eq!(
        std::fs::read_to_string(&archivo).unwrap(),
        (AHORA - 5).to_string()
    );
    assert_eq!(datos(AHORA)["haciendo"], json!(true));

    // Llegó el resumen, o pasó demasiado tiempo: se puede volver a pedir.
    assert_eq!(datos(AHORA + 300)["haciendo"], json!(false));
    let r = resumen_dia::por_reglas(&p.db(), AHORA + 20).unwrap();
    resumen_dia::guardar(&p.db(), &r, AHORA + 20).unwrap();
    let d = datos(AHORA + 21);
    assert_eq!(d["haciendo"], json!(false));
    assert!(d["resumen"]["frase"].is_string());
}

#[test]
fn deseos_desde_el_telefono() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let d = p.cambiar(
        &llave,
        json!([{"id": "d1", "tipo": "deseo_nuevo", "nombre": " Ir al mar ", "clase": "viaje"},
               {"id": "d2", "tipo": "deseo_nuevo", "nombre": "x", "clase": "otra"}]),
    );
    assert_eq!(d["rechazados"].as_array().unwrap().len(), 1);
    assert_eq!(d["deseos"][0]["nombre"], json!("Ir al mar"));
    let id = d["deseos"][0]["id"].clone();
    let d = p.cambiar(
        &llave,
        json!([{"id": "d3", "tipo": "deseo_cumplido", "deseo": id, "cumplido": true}]),
    );
    assert_eq!(d["deseos"][0]["cumplido"], json!(true));
}

#[test]
fn presupuesto_y_movimientos_desde_el_telefono() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    p.db().guardar_salario(1_000_000, "mes").unwrap();
    let deuda = p
        .db()
        .guardar_deuda(&Deuda {
            id: None,
            nombre: "Tarjeta".into(),
            total: 50_000,
            pago: 10_000,
            dia: Some(28),
        })
        .unwrap();
    let mov = |id: &str, monto: i64, apartado: Value, deuda: Value| {
        json!({"id": id, "tipo": "movimiento_nuevo", "clase": "egreso", "monto": monto,
               "concepto": "Abono", "dia": "2026-12-26", "apartado": apartado, "deuda": deuda})
    };
    let abono = mov("m1", 10_000, Value::Null, json!(deuda));
    // Repetido por un corte de red: se anota una sola vez.
    p.cambiar(&llave, json!([abono]));
    let d = p.cambiar(
        &llave,
        json!([
            abono,
            mov("m2", 0, Value::Null, Value::Null),
            mov("m3", 100, json!(999), Value::Null),
            mov("m4", 100, Value::Null, json!(999)),
            mov("m5", 2_500, Value::Null, Value::Null)
        ]),
    );
    assert_eq!(d["rechazados"].as_array().unwrap().len(), 3);
    let x = &d["presupuesto"];
    assert_eq!(x["salario"], json!(1_000_000));
    assert_eq!(x["deudas"][0]["saldo"], json!(40_000));
    assert_eq!(x["movimientos"].as_array().unwrap().len(), 2);
    assert_eq!(p.db().presupuesto().unwrap().movimientos.len(), 2);
}

#[test]
fn las_notificaciones_se_activan_por_telefono_y_se_van_con_el() {
    let p = Prueba::nueva();
    let llave = p.vinculado();
    let datos = |llave: &str| -> Value {
        serde_json::from_str(&p.pedir("GET", "/datos", llave, "").1).unwrap()
    };
    let d = json!({
        "direccion": "https://fcm.googleapis.com/fcm/send/abc",
        "llave": "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4",
        "secreto": "BTBZMqHH6r4Tts7J_aSIgg"
    });
    let clave = datos(&llave)["avisos"]["clave"].clone();
    assert_eq!(clave.as_str().unwrap().len(), 87);
    assert_eq!(datos(&llave)["avisos"]["activo"], json!(""));

    // Sin vincular, o hacia otro equipo de la casa, no se acepta.
    let r = p.pedir("POST", "/avisos", "x", &d.to_string()).0;
    assert!(r.starts_with("HTTP/1.1 401"));
    let mut mala = d.clone();
    mala["direccion"] = json!("https://192.168.1.1/x");
    let r = p.pedir("POST", "/avisos", &llave, &mala.to_string()).0;
    assert!(r.starts_with("HTTP/1.1 400"));
    assert!(p.accesos().canal().unwrap().destinos.is_empty());

    let r = p.pedir("POST", "/avisos", &llave, &d.to_string()).0;
    assert!(r.starts_with("HTTP/1.1 200"));
    let x = datos(&llave);
    assert_eq!(x["avisos"]["activo"], d["direccion"]);
    assert_eq!(x["avisos"]["clave"], clave);
    // La clave secreta nunca sale por la página.
    let canal = p.accesos().canal().unwrap();
    assert!(!x.to_string().contains(&canal.firma));
    // Cabe en el Credential Manager de la laptop (2560 bytes) aunque la dirección sea larga.
    assert!(canal.a_texto().unwrap().len() < 700);

    p.pedir("POST", "/avisos", &llave, "{}");
    assert!(p.accesos().canal().unwrap().destinos.is_empty());
    p.pedir("POST", "/avisos", &llave, &d.to_string());
    p.accesos().desvincular(None).unwrap();
    assert!(p.accesos().canal().unwrap().destinos.is_empty());
}
