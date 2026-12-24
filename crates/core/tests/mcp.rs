//! Pruebas de la conexión con Claude (servidor MCP de solo lectura).

use pendientes_core::db::{Db, NuevoEvento, PendienteGuardar};
use pendientes_core::{Error, mcp};
use serde_json::{Value, json};

/// 2026-12-24 a mediodía, hora local.
fn ahora() -> i64 {
    chrono::NaiveDate::from_ymd_opt(2026, 12, 24)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(chrono::Local)
        .unwrap()
        .timestamp()
}

struct Entorno {
    _dir: tempfile::TempDir,
    ruta: std::path::PathBuf,
    db: Db,
}

fn entorno() -> Entorno {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("p.db");
    let db = Db::abrir(&ruta).unwrap();
    Entorno {
        _dir: dir,
        ruta,
        db,
    }
}

fn correo(e: &Entorno, id: &str, dias: i64, asunto: &str, extracto: &str, resultado: &str) {
    e.db.insertar_evento(
        &NuevoEvento {
            gmail_id: id.into(),
            remitente: "Tienda <avisos@ejemplo.mx>".into(),
            asunto: asunto.into(),
            fecha: ahora() - dias * 86_400,
            extracto: extracto.into(),
            resultado: resultado.into(),
            ..Default::default()
        },
        ahora(),
    )
    .unwrap();
}

fn pedir(e: &Entorno, mensaje: Value) -> Option<Value> {
    mcp::responder(&mensaje.to_string(), &e.ruta, ahora())
        .map(|t| serde_json::from_str(&t).unwrap())
}

fn herramienta(e: &Entorno, nombre: &str, argumentos: Value) -> Value {
    let r = pedir(
        e,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
               "params": {"name": nombre, "arguments": argumentos}}),
    )
    .unwrap();
    assert_eq!(r["result"]["isError"], json!(false), "{r}");
    serde_json::from_str(r["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn saluda_y_lista_solo_herramientas_de_lectura() {
    let e = entorno();
    let r = pedir(
        &e,
        json!({"jsonrpc": "2.0", "id": "a", "method": "initialize",
               "params": {"protocolVersion": "2025-06-18"}}),
    )
    .unwrap();
    assert_eq!(r["id"], "a");
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(r["result"]["serverInfo"]["name"], "pendientes");

    let aviso = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    assert!(pedir(&e, aviso).is_none(), "un aviso no se contesta");

    let r = pedir(
        &e,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    )
    .unwrap();
    let lista = r["result"]["tools"].as_array().unwrap();
    let nombres: Vec<_> = lista.iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(
        nombres,
        [
            "resumen",
            "correos",
            "pendientes",
            "calendario",
            "por_revisar"
        ]
    );
    assert!(
        lista
            .iter()
            .all(|t| t["annotations"]["readOnlyHint"] == true)
    );
}

#[test]
fn errores_del_protocolo() {
    let e = entorno();
    let r = mcp::responder("{mal", &e.ruta, ahora()).unwrap();
    assert!(r.contains("-32700"));
    let r = pedir(&e, json!({"jsonrpc": "2.0", "id": 1, "method": "otra"})).unwrap();
    assert_eq!(r["error"]["code"], -32601);
    let r = pedir(
        &e,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "borrar"}}),
    )
    .unwrap();
    assert_eq!(r["error"]["code"], -32602);
}

#[test]
fn correos_recientes_sin_los_ignorados() {
    let e = entorno();
    correo(&e, "1", 0, "Tu recibo", "Total 100", "ok");
    correo(&e, "2", 1, "Novedades", "", "sin_regla");
    correo(&e, "3", 1, "Publicidad", "", "ignorado");
    correo(&e, "4", 20, "Viejo", "", "ok");
    let r = herramienta(&e, "correos", json!({}));
    let asuntos: Vec<_> = r["correos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["asunto"].as_str().unwrap())
        .collect();
    assert_eq!(asuntos, ["Tu recibo", "Novedades"]);
    assert_eq!(r["correos"][0]["extracto"], "Total 100");
    assert_eq!(r["correos"][1]["categoria"], "sin_clasificar");
    let r = herramienta(&e, "correos", json!({"dias": 30, "limite": 1}));
    assert_eq!(r["correos"].as_array().unwrap().len(), 1);
    assert_eq!(r["hay_mas"], true);
}

#[test]
fn no_entrega_codigos_de_acceso() {
    let e = entorno();
    correo(&e, "1", 0, "Tu código es 482913", "Usa 482913", "ok");
    correo(
        &e,
        "2",
        0,
        "Inicio de sesión",
        "Verification code: 11-22",
        "ok",
    );
    correo(
        &e,
        "3",
        0,
        "Restablece tu contraseña",
        "abre x.mx/t/9",
        "ok",
    );
    let r = herramienta(&e, "correos", json!({})).to_string();
    for secreto in ["482913", "11-22", "x.mx/t/9"] {
        assert!(!r.contains(secreto), "{secreto} en {r}");
    }
}

#[test]
fn pendientes_abiertos_y_resumen() {
    let e = entorno();
    for (titulo, dia, hecho) in [
        ("Vencido", "2026-12-20", false),
        ("Pagar luz", "2026-12-30", false),
        ("Listo", "2026-12-20", true),
    ] {
        let p = PendienteGuardar {
            id: None,
            titulo: titulo.into(),
            notas: String::new(),
            fecha_limite: Some(dia.into()),
            prioridad: 2,
            hecho,
            lista: "Casa".into(),
        };
        e.db.guardar_pendiente(&p, ahora()).unwrap();
    }
    let r = herramienta(&e, "pendientes", json!({}));
    assert_eq!(r["pendientes"].as_array().unwrap().len(), 2);
    let r = herramienta(&e, "resumen", json!({}));
    assert_eq!(r["hoy"], "2026-12-24");
    assert_eq!(r["pendientes_vencidos"], json!(["Vencido"]));
    herramienta(&e, "calendario", json!({"dias": 30}));
    herramienta(&e, "por_revisar", json!({}));
}

#[test]
fn la_base_se_abre_sin_poder_escribir() {
    let e = entorno();
    let lectura = Db::abrir_lectura(&e.ruta).unwrap();
    assert!(matches!(lectura.meta_escribir("a", "b"), Err(Error::Db(_))));
    let falta = e.ruta.with_file_name("otra.db");
    assert!(Db::abrir_lectura(&falta).is_err());
    assert!(!falta.exists(), "no debe crear la base");
}
