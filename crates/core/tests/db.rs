//! Pruebas de la base de datos: migraciones, sincronización con el Excel y estados.

use pendientes_core::db::{Db, NuevoEvento, PendienteCorreo};
use pendientes_core::modelo::{Estado, FilaDatos, NivelAviso};

const AHORA: i64 = 1_797_000_000;

fn fila(
    n: u32,
    puesto: &str,
    empresa: &str,
    plataforma: &str,
    estado: &str,
    activa: bool,
) -> FilaDatos {
    FilaDatos {
        fila: n,
        activa,
        puesto: puesto.into(),
        empresa: empresa.into(),
        plataforma: plataforma.into(),
        estado: estado.into(),
        notas: String::new(),
        sueldo: String::new(),
    }
}

fn base_con_dos() -> Db {
    let db = Db::en_memoria().unwrap();
    db.sincronizar_vacantes(
        &[
            fila(
                2,
                "Ingeniero de Soporte N1",
                "Nodo Claro",
                "Computrabajo",
                "Postulado",
                true,
            ),
            fila(3, "Analista NOC", "Acme Data", "OCC", "Finalista", true),
        ],
        AHORA,
    )
    .unwrap();
    db
}

#[test]
fn migracion_deja_ultima_version_y_es_idempotente() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("sub").join("p.db");
    let db = Db::abrir(&ruta).unwrap();
    assert_eq!(db.version().unwrap(), 10);
    drop(db);
    let db = Db::abrir(&ruta).unwrap();
    assert_eq!(db.version().unwrap(), 10);
}

#[test]
fn sincronizar_dos_veces_no_duplica() {
    let db = base_con_dos();
    db.sincronizar_vacantes(
        &[
            fila(
                2,
                "Ingeniero de Soporte N1",
                "Nodo Claro",
                "Computrabajo",
                "Postulado",
                true,
            ),
            fila(3, "Analista NOC", "Acme Data", "OCC", "Finalista", true),
        ],
        AHORA,
    )
    .unwrap();
    assert_eq!(db.vacantes().unwrap().len(), 2);
}

#[test]
fn puestos_repetidos_en_el_excel_son_vacantes_distintas() {
    let db = Db::en_memoria().unwrap();
    db.sincronizar_vacantes(
        &[
            fila(2, "Soporte", "Acme", "OCC", "Postulado", true),
            fila(9, "Soporte", "Acme", "OCC", "Postulado", true),
        ],
        AHORA,
    )
    .unwrap();
    let v = db.vacantes().unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(v[1].fila_excel, Some(9));
}

#[test]
fn un_correo_nunca_baja_el_estado() {
    let db = base_con_dos();
    let finalista = db
        .vacantes()
        .unwrap()
        .into_iter()
        .find(|v| v.puesto == "Analista NOC")
        .unwrap();
    assert!(
        !db.aplicar_estado(finalista.id, Estado::CvVisto, "correo", None, AHORA)
            .unwrap()
    );
    let v = db.vacante(finalista.id).unwrap();
    assert_eq!(v.estado, "Finalista");
}

#[test]
fn sube_de_estado_y_guarda_historial() {
    let db = base_con_dos();
    let id = db.vacantes().unwrap()[0].id;
    assert!(
        db.aplicar_estado(id, Estado::EnProceso, "correo", None, AHORA)
            .unwrap()
    );
    assert_eq!(db.vacante(id).unwrap().estado, "En proceso");
    let h = db.historial(id).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].estado_anterior.as_deref(), Some("Postulado"));
    assert_eq!(h[0].estado_nuevo, "En proceso");
}

#[test]
fn el_cierre_siempre_aplica_y_no_se_reabre() {
    let db = base_con_dos();
    let id = db.vacantes().unwrap()[1].id; // Finalista
    assert!(
        db.aplicar_estado(id, Estado::Finalizado, "correo", None, AHORA)
            .unwrap()
    );
    let v = db.vacante(id).unwrap();
    assert!(!v.activa);
    assert_eq!(v.estado, "Finalizado");
    // Ya cerrada: ni siquiera otro avance la reabre.
    assert!(
        !db.aplicar_estado(id, Estado::Finalista, "correo", None, AHORA)
            .unwrap()
    );
}

#[test]
fn cierre_pendiente_de_escribir_no_se_pierde_al_resincronizar() {
    let db = base_con_dos();
    let id = db.vacantes().unwrap()[0].id;
    db.aplicar_estado(id, Estado::Finalizado, "correo", None, AHORA)
        .unwrap();
    db.encolar_cambio_excel(
        id,
        "Finalizado",
        "[18 dic] Computrabajo: Proceso finalizado",
        AHORA,
    )
    .unwrap();
    // El Excel todavía dice "Sí" porque no se ha podido escribir.
    db.sincronizar_vacantes(
        &[fila(
            2,
            "Ingeniero de Soporte N1",
            "Nodo Claro",
            "Computrabajo",
            "Postulado",
            true,
        )],
        AHORA,
    )
    .unwrap();
    assert!(!db.vacante(id).unwrap().activa);
    assert_eq!(db.cambios_excel_pendientes().unwrap().len(), 1);
}

#[test]
fn el_excel_manda_si_el_usuario_cierra_a_mano() {
    let db = base_con_dos();
    db.sincronizar_vacantes(
        &[fila(
            2,
            "Ingeniero de Soporte N1",
            "Nodo Claro",
            "Computrabajo",
            "Rechazado",
            false,
        )],
        AHORA,
    )
    .unwrap();
    let v = db.vacantes().unwrap();
    let a = v.iter().find(|v| v.fila_excel == Some(2)).unwrap();
    assert!(!a.activa);
    assert_eq!(a.estado, "Rechazado");
    // La que ya no aparece en el Excel queda sin fila.
    assert!(
        v.iter()
            .any(|v| v.puesto == "Analista NOC" && v.fila_excel.is_none())
    );
}

#[test]
fn eventos_se_detectan_duplicados() {
    let db = Db::en_memoria().unwrap();
    let ev = NuevoEvento {
        gmail_id: "abc".into(),
        remitente: "postulaciones@computrabajo.com".into(),
        asunto: "Proceso finalizado".into(),
        fecha: AHORA,
        extracto: String::new(),
        reglas: "ct-finalizado".into(),
        resultado: "ok".into(),
        vacante_id: None,
        puesto: String::new(),
        empresa: String::new(),
        ..Default::default()
    };
    assert!(!db.existe_evento("abc").unwrap());
    db.insertar_evento(&ev, AHORA).unwrap();
    assert!(db.existe_evento("abc").unwrap());
}

#[test]
fn avisos_pendientes_de_notificar() {
    let db = Db::en_memoria().unwrap();
    db.crear_aviso(NivelAviso::Urgente, "Entrevista", "Acme", None, None, AHORA)
        .unwrap();
    db.crear_aviso(NivelAviso::Normal, "Cambio", "x", None, None, AHORA)
        .unwrap();
    let urgentes = db.avisos_sin_notificar(NivelAviso::Urgente).unwrap();
    assert_eq!(urgentes.len(), 1);
    db.marcar_avisos_notificados(&[urgentes[0].id]).unwrap();
    assert!(
        db.avisos_sin_notificar(NivelAviso::Urgente)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn meta_y_ejecuciones() {
    let db = Db::en_memoria().unwrap();
    assert_eq!(db.meta_leer("ultima").unwrap(), None);
    db.meta_escribir("ultima", "123").unwrap();
    assert_eq!(db.meta_leer("ultima").unwrap().as_deref(), Some("123"));
    let id = db.iniciar_ejecucion("run", AHORA).unwrap();
    db.terminar_ejecucion(id, 3, 2, 0, "ok", "", AHORA).unwrap();
    db.crear_pendiente(
        &PendienteCorreo {
            titulo: "Completar test",
            notas: "Pandapé",
            vacante_id: None,
            evento_id: None,
            prioridad: 2,
            lista: "Trabajo",
            fecha_limite: None,
        },
        AHORA,
    )
    .unwrap();
}

#[test]
fn migracion_002_agrega_puesto_y_empresa() {
    let db = Db::en_memoria().unwrap();
    assert_eq!(db.version().unwrap(), 10);
    let ev = NuevoEvento {
        gmail_id: "x1".into(),
        remitente: "jobs-noreply@linkedin.com".into(),
        asunto: "Alex, se ha enviado tu solicitud a Andatel".into(),
        fecha: AHORA,
        extracto: String::new(),
        reglas: "li-solicitado".into(),
        resultado: "revisar".into(),
        vacante_id: None,
        puesto: "ingeniero de redes".into(),
        empresa: "andatel".into(),
        ..Default::default()
    };
    let id = db.insertar_evento(&ev, AHORA).unwrap();
    let lista = db.eventos_por_revisar().unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].id, id);
    assert_eq!(lista[0].puesto, "ingeniero de redes");
    assert_eq!(lista[0].empresa, "andatel");

    db.cerrar_revision(id, "descartado", None).unwrap();
    assert!(db.eventos_por_revisar().unwrap().is_empty());
    assert_eq!(db.evento(id).unwrap().unwrap().resultado, "descartado");
}

#[test]
fn migracion_009_limpia_las_recomendaciones() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("vieja.db");
    let casos = [
        ("a", "Indeed <x@jobalert.indeed.com>", "Analista", "oferta"),
        (
            "b",
            "LinkedIn <jobs-noreply@linkedin.com>",
            "NOC",
            "oferta_vista",
        ),
        (
            "c",
            "OCC <no-reply@occ.com.mx>",
            "Tu próximo trabajo",
            "sin_regla",
        ),
        (
            "d",
            "CT <p@computrabajo.com>",
            "Tu candidatura avanza",
            "sin_regla",
        ),
        (
            "e",
            "LinkedIn <security-noreply@linkedin.com>",
            "Acceso",
            "sin_regla",
        ),
        ("f", "Escuela <x@ejemplo.mx>", "Aviso", "sin_regla"),
        ("g", "OCC <info@occ.com.mx>", "Tu CV fue visto", "ok"),
    ];
    {
        // Una base de la versión 8, con un aviso por correo.
        let conn = rusqlite::Connection::open(&ruta).unwrap();
        for (i, sql) in [
            include_str!("../src/db/sql/001_inicial.sql"),
            include_str!("../src/db/sql/002_captura.sql"),
            include_str!("../src/db/sql/003_centro_personal.sql"),
            include_str!("../src/db/sql/004_lista_trabajo.sql"),
            include_str!("../src/db/sql/005_cuentas_activas.sql"),
            include_str!("../src/db/sql/006_calendarios.sql"),
            include_str!("../src/db/sql/007_presupuesto.sql"),
            include_str!("../src/db/sql/008_posicion_gmail.sql"),
        ]
        .into_iter()
        .enumerate()
        {
            conn.execute_batch(sql).unwrap();
            conn.pragma_update(None, "user_version", i as i32 + 1)
                .unwrap();
        }
        for (id, de, asunto, resultado) in casos {
            conn.execute(
                "INSERT INTO eventos_correo (gmail_id, remitente, asunto, fecha, resultado, procesado_en)
                 VALUES (?1, ?2, ?3, '2026-12-20', ?4, 'x')",
                [id, de, asunto, resultado],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO avisos (nivel, titulo, evento_id, creado_en) VALUES ('urgente', ?1, ?2, 'x')",
                rusqlite::params![id, conn.last_insert_rowid()],
            )
            .unwrap();
        }
    }
    let db = Db::abrir(&ruta).unwrap();
    let mut quedan: Vec<_> = db
        .correos_recientes("2000", 20)
        .unwrap()
        .into_iter()
        .map(|c| c.asunto)
        .collect();
    quedan.sort();
    assert_eq!(
        quedan,
        [
            "Acceso",
            "Aviso",
            "Tu CV fue visto",
            "Tu candidatura avanza"
        ]
    );
    let mut avisos: Vec<_> = db
        .avisos_sin_notificar(NivelAviso::Urgente)
        .unwrap()
        .into_iter()
        .map(|a| a.titulo)
        .collect();
    avisos.sort();
    assert_eq!(avisos, ["d", "e", "f", "g"]);
    // El registro se conserva: esos correos no se vuelven a leer.
    assert!(db.existe_evento("a").unwrap() && db.existe_evento("c").unwrap());
}
