//! La laptop y la Raspberry con dos bases y un canal falso en lugar de SSH.

mod comun;

use std::cell::RefCell;

use pendientes_core::config::Config;
use pendientes_core::db::{Cambio, Db, PendienteGuardar};
use pendientes_core::excel::leer_hoja;
use pendientes_core::raspberry::{atender, cambiar_con, excel_al_dia, recibir, sola};
use pendientes_core::{Error, Resultado};

const AHORA: i64 = 1_797_000_000;

fn pendiente(titulo: &str) -> PendienteGuardar {
    PendienteGuardar {
        id: None,
        titulo: titulo.into(),
        notas: String::new(),
        fecha_limite: None,
        prioridad: 1,
        hecho: false,
        lista: "Personal".into(),
    }
}

/// Lo que haría `ssh … motor intercambiar`.
fn canal(pi: &RefCell<Db>) -> impl Fn(&[Cambio]) -> Resultado<Vec<u8>> + '_ {
    move |c| {
        let mut salida = Vec::new();
        let entrada = serde_json::to_vec(c).unwrap();
        atender(&mut pi.borrow_mut(), entrada.as_slice(), &mut salida)?;
        Ok(salida)
    }
}

fn titulos(db: &Db) -> Vec<String> {
    let mut t: Vec<_> = db
        .pendientes()
        .unwrap()
        .into_iter()
        .map(|p| p.titulo)
        .collect();
    t.sort();
    t
}

#[test]
fn un_cambio_llega_a_la_raspberry_y_vuelve() {
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let mut laptop = pi.borrow().clon().unwrap();
    let id = cambiar_con(&mut laptop, canal(&pi), "id", |d| {
        d.guardar_pendiente(&pendiente("Uno"), AHORA)
    })
    .unwrap();
    assert_eq!(titulos(&pi.borrow()), ["Uno"]);
    assert_eq!(titulos(&laptop), ["Uno"]);
    cambiar_con(&mut laptop, canal(&pi), "id", |d| d.eliminar_pendiente(id)).unwrap();
    assert!(titulos(&pi.borrow()).is_empty());
    assert!(laptop.diferencias(&pi.borrow()).unwrap().is_empty());
}

/// Las dos crearon una fila con el mismo número: no se pierde ninguna.
#[test]
fn con_una_copia_vieja_se_rehace_sobre_la_nueva() {
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let mut laptop = pi.borrow().clon().unwrap();
    pi.borrow()
        .guardar_pendiente(&pendiente("De la Raspberry"), AHORA)
        .unwrap();
    let mut veces = 0;
    cambiar_con(&mut laptop, canal(&pi), "id", |d| {
        veces += 1;
        d.guardar_pendiente(&pendiente("De la laptop"), AHORA)
    })
    .unwrap();
    assert_eq!(veces, 2);
    for db in [&*pi.borrow(), &laptop] {
        assert_eq!(titulos(db), ["De la Raspberry", "De la laptop"]);
    }
}

#[test]
fn sin_conexion_la_copia_queda_igual() {
    let mut laptop = Db::en_memoria().unwrap();
    let r = cambiar_con(
        &mut laptop,
        |_| Err(Error::SinRaspberry),
        "id",
        |d| d.guardar_pendiente(&pendiente("No llega"), AHORA),
    );
    assert!(matches!(r, Err(Error::SinRaspberry)));
    assert!(titulos(&laptop).is_empty());
}

#[test]
fn un_cambio_a_medias_no_se_aplica() {
    let mut pi = Db::en_memoria().unwrap();
    let nueva = pi.clon().unwrap();
    nueva.guardar_pendiente(&pendiente("Bueno"), AHORA).unwrap();
    let mut cambios = pi.diferencias(&nueva).unwrap();
    let mut otro = cambios[0].clone();
    otro.fila = 99;
    otro.antes = otro.despues.clone();
    cambios.push(otro);
    assert!(!pi.aplicar_cambios(&cambios).unwrap());
    assert!(titulos(&pi).is_empty());
}

#[test]
fn borrar_en_cascada_y_ajustes_de_cada_computadora() {
    use pendientes_core::db::HabitoGuardar;
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let mut laptop = pi.borrow().clon().unwrap();
    pi.borrow().fijar_ajuste("arranque", "0").unwrap();
    laptop.fijar_ajuste("arranque", "1").unwrap();
    let id = cambiar_con(&mut laptop, canal(&pi), "id", |d| {
        let id = d.guardar_habito(
            &HabitoGuardar {
                id: None,
                nombre: "Leer".into(),
                dias: vec![1],
                hora: None,
                color: String::new(),
            },
            AHORA,
        )?;
        d.marcar_habito(id, "2026-12-21")?;
        Ok(id)
    })
    .unwrap();
    cambiar_con(&mut laptop, canal(&pi), "id", |d| d.eliminar_habito(id)).unwrap();
    assert!(pi.borrow().habitos().unwrap().is_empty());
    assert_eq!(laptop.ajuste("arranque").unwrap().as_deref(), Some("1"));
    assert_eq!(
        pi.borrow().ajuste("arranque").unwrap().as_deref(),
        Some("0")
    );
}

/// El cierre espera en la Raspberry; la laptop lo escribe y ella se entera.
#[test]
fn el_excel_se_escribe_desde_la_laptop() {
    let dir = tempfile::tempdir().unwrap();
    let excel = dir.path().join("Vacantes.xlsx");
    comun::crear_excel(&excel);
    let cfg = Config::desde_toml(
        &format!(
            "[google]\nclient_id='x'\nclient_secret='y'\ncorreo='yo@gmail.com'\n[excel]\nruta='{}'\n[rutas]\nrespaldos='{}'",
            excel.display(),
            dir.path().join("r").display()
        ),
        dir.path(),
    )
    .unwrap();
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let mut laptop = pi.borrow().clon().unwrap();
    cambiar_con(&mut laptop, canal(&pi), "id", |d| {
        excel_al_dia(&cfg, d, AHORA)
    })
    .unwrap();
    assert_eq!(pi.borrow().vacantes().unwrap().len(), 3);

    let v = pi.borrow().vacantes().unwrap();
    let v = v.iter().find(|v| v.fila_excel == Some(3)).unwrap().id;
    pi.borrow()
        .encolar_cambio_excel(v, "Finalizado", "[18 dic] nota", AHORA)
        .unwrap();
    recibir(&mut laptop, &canal(&pi)(&[]).unwrap()).unwrap();
    let r = cambiar_con(&mut laptop, canal(&pi), "id", |d| {
        excel_al_dia(&cfg, d, AHORA)
    })
    .unwrap();
    assert_eq!(r.cambios_excel_aplicados, 1);
    assert!(pi.borrow().cambios_excel_pendientes().unwrap().is_empty());
    let hoja = leer_hoja(&excel, "Datos").unwrap();
    let f = hoja.filas.iter().find(|f| f.fila == 3).unwrap();
    assert_eq!((f.activa, f.estado.as_str()), (false, "Finalizado"));
}

fn sin_red(_: &[Cambio]) -> Resultado<Vec<u8>> {
    Err(Error::SinRaspberry)
}

fn correo(db: &Db, gmail_id: &str) -> i64 {
    db.insertar_evento(
        &pendientes_core::db::NuevoEvento {
            gmail_id: gmail_id.into(),
            remitente: "Banco <a@b.mx>".into(),
            asunto: format!("Correo {gmail_id}"),
            fecha: AHORA,
            extracto: String::new(),
            reglas: String::new(),
            resultado: "ok".into(),
            vacante_id: None,
            puesto: String::new(),
            empresa: String::new(),
            cuenta_id: None,
            categoria: "pago".into(),
            datos: "[]".into(),
            limite: None,
            importante: true,
        },
        AHORA,
    )
    .unwrap()
}

/// Las dos trabajan separadas y leen los mismos correos en otro orden.
#[test]
fn al_reconectar_se_junta_lo_de_las_dos() {
    let pi = RefCell::new(Db::en_memoria().unwrap());
    pi.borrow()
        .guardar_pendiente(&pendiente("De antes"), AHORA)
        .unwrap();
    let mut laptop = pi.borrow().clon().unwrap();
    let de_antes = laptop.pendientes().unwrap()[0].id;

    // Sin conexión: motor de la laptop y cambios del usuario.
    correo(&laptop, "g1");
    let g2 = correo(&laptop, "g2");
    sola::cambiar(&mut laptop, sin_red, |d| d.atender_correo(g2, true)).unwrap();
    let nuevo = sola::cambiar(&mut laptop, sin_red, |d| d.pendiente_de_correo(g2, AHORA)).unwrap();
    sola::cambiar(&mut laptop, sin_red, |d| {
        let mut p = pendiente("Editado en la laptop");
        p.id = Some(nuevo);
        d.guardar_pendiente(&p, AHORA)
    })
    .unwrap();
    sola::cambiar(&mut laptop, sin_red, |d| d.eliminar_pendiente(de_antes)).unwrap();
    assert!(sola::trabaja_sola(&laptop).unwrap());

    // La Raspberry siguió por su lado.
    let g2_pi = correo(&pi.borrow(), "g2");
    correo(&pi.borrow(), "g1");
    pi.borrow()
        .guardar_pendiente(&pendiente("De la Raspberry"), AHORA)
        .unwrap();
    assert_ne!(g2, g2_pi);

    sola::juntar(&mut laptop, canal(&pi)).unwrap();
    for db in [&*pi.borrow(), &laptop] {
        assert_eq!(titulos(db), ["De la Raspberry", "Editado en la laptop"]);
        let c = db.correos_con_id(&[g2_pi]).unwrap().remove(0);
        assert!(c.atendido && c.asunto == "Correo g2");
        let p = db.pendientes().unwrap();
        let p = p.iter().find(|p| p.titulo.starts_with("Editado")).unwrap();
        assert_eq!(p.evento_id, Some(g2_pi));
        assert_eq!(db.correos().unwrap().len(), 2);
    }
    assert!(!sola::trabaja_sola(&laptop).unwrap());
    assert!(sola::sin_juntar(&laptop).unwrap().is_empty());
}

/// Lo mismo anotado en el teléfono (que usa la base de la Raspberry) y en la laptop queda una vez.
#[test]
fn lo_mismo_en_los_dos_lados_no_se_duplica() {
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let ya = pendiente("Ya estaba");
    pi.borrow().guardar_pendiente(&ya, AHORA).unwrap();
    correo(&pi.borrow(), "g1");
    let mut laptop = pi.borrow().clon().unwrap();

    let g = laptop.correos().unwrap()[0].id;
    sola::cambiar(&mut laptop, sin_red, |d| {
        d.pendiente_de_correo(g, AHORA + 9)
    })
    .unwrap();
    let pan = sola::cambiar(&mut laptop, sin_red, |d| {
        d.guardar_pendiente(&pendiente("Pan"), AHORA + 9)
    })
    .unwrap();
    sola::cambiar(&mut laptop, sin_red, |d| {
        let mut p = pendiente("Pan");
        p.id = Some(pan);
        p.hecho = true;
        d.guardar_pendiente(&p, AHORA + 10)
    })
    .unwrap();
    // Dos iguales a propósito en la laptop: se respetan.
    for _ in 0..2 {
        let doble = pendiente("Doble");
        sola::cambiar(&mut laptop, sin_red, |d| d.guardar_pendiente(&doble, AHORA)).unwrap();
    }
    sola::cambiar(&mut laptop, sin_red, |d| d.guardar_pendiente(&ya, AHORA)).unwrap();
    // Mismo título con otra nota: no es lo mismo, no se pierde ninguno.
    let mut nota = pendiente("Luz");
    nota.notas = "Laptop".into();
    sola::cambiar(&mut laptop, sin_red, |d| d.guardar_pendiente(&nota, AHORA)).unwrap();

    pi.borrow().pendiente_de_correo(g, AHORA + 5).unwrap();
    for t in ["Pan", "Luz"] {
        pi.borrow()
            .guardar_pendiente(&pendiente(t), AHORA + 5)
            .unwrap();
    }
    sola::juntar(&mut laptop, canal(&pi)).unwrap();
    for db in [&*pi.borrow(), &laptop] {
        assert_eq!(
            titulos(db),
            [
                "Correo g1",
                "Doble",
                "Doble",
                "Luz",
                "Luz",
                "Pan",
                "Ya estaba",
                "Ya estaba"
            ]
        );
        let p = db.pendientes().unwrap();
        assert!(p.iter().any(|p| p.titulo == "Pan" && p.hecho));
    }
}

/// Se aplicó pero la respuesta se perdió: no se duplica, ni al trabajar sola ni al juntar.
#[test]
fn una_respuesta_perdida_no_duplica() {
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let mut laptop = pi.borrow().clon().unwrap();
    let cortado = |c: &[Cambio]| {
        canal(&pi)(c)?;
        Err(Error::SinRaspberry)
    };
    sola::cambiar(&mut laptop, cortado, |d| {
        d.guardar_pendiente(&pendiente("Uno"), AHORA)
    })
    .unwrap();
    sola::cambiar(&mut laptop, sin_red, |d| {
        d.guardar_pendiente(&pendiente("Dos"), AHORA)
    })
    .unwrap();
    // Al juntar también se corta después de aplicarse.
    let corta_al_cambiar = |c: &[Cambio]| {
        let r = canal(&pi)(c)?;
        if c.is_empty() {
            Ok(r)
        } else {
            Err(Error::SinRaspberry)
        }
    };
    assert!(sola::juntar(&mut laptop, corta_al_cambiar).is_err());
    assert!(sola::trabaja_sola(&laptop).unwrap());
    assert_eq!(titulos(&laptop), ["Dos", "Uno"]);
    sola::juntar(&mut laptop, canal(&pi)).unwrap();
    assert_eq!(titulos(&pi.borrow()), ["Dos", "Uno"]);
    assert_eq!(titulos(&laptop), ["Dos", "Uno"]);
}

#[test]
fn lo_que_no_se_puede_juntar_se_dice() {
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let mut laptop = pi.borrow().clon().unwrap();
    let g = correo(&laptop, "borrado");
    sola::cambiar(&mut laptop, sin_red, |d| d.atender_correo(g, true)).unwrap();
    sola::juntar(&mut laptop, canal(&pi)).unwrap();
    assert_eq!(sola::sin_juntar(&laptop).unwrap(), ["Correo borrado"]);
    sola::visto_sin_juntar(&laptop).unwrap();
    assert!(sola::sin_juntar(&laptop).unwrap().is_empty());
}

#[test]
fn apagado_solo_deja_consultar() {
    let mut laptop = Db::en_memoria().unwrap();
    sola::fijar_automatico(&laptop, false).unwrap();
    let r = sola::cambiar(&mut laptop, sin_red, |d| {
        d.guardar_pendiente(&pendiente("X"), AHORA)
    });
    assert!(matches!(r, Err(Error::SinRaspberry)));
    assert!(titulos(&laptop).is_empty());
}

/// La laptop ya escribió el cierre cuando trabajó sola: el de la Raspberry no agrega otra nota.
#[test]
fn un_cierre_repetido_no_toca_el_excel() {
    let dir = tempfile::tempdir().unwrap();
    let excel = dir.path().join("Vacantes.xlsx");
    comun::crear_excel(&excel);
    let cfg = Config::desde_toml(
        &format!(
            "[google]\nclient_id='x'\nclient_secret='y'\ncorreo='yo@gmail.com'\n[excel]\nruta='{}'\n[rutas]\nrespaldos='{}'",
            excel.display(),
            dir.path().join("r").display()
        ),
        dir.path(),
    )
    .unwrap();
    let db = Db::en_memoria().unwrap();
    excel_al_dia(&cfg, &db, AHORA).unwrap();
    let v = db.vacantes().unwrap();
    let v = v.iter().find(|v| v.fila_excel == Some(3)).unwrap().id;
    for nota in [
        "[25 dic] Sin respuesta en 30 días",
        "[27 dic] Sin respuesta en 30 días",
    ] {
        db.encolar_cambio_excel(v, "Rechazado", nota, AHORA)
            .unwrap();
        excel_al_dia(&cfg, &db, AHORA).unwrap();
        assert!(db.cambios_excel_pendientes().unwrap().is_empty());
        let hoja = leer_hoja(&excel, "Datos").unwrap();
        let f = hoja.filas.iter().find(|f| f.fila == 3).unwrap();
        assert!(!f.notas.contains("27 dic"), "{}", f.notas);
        assert!(f.notas.contains("25 dic"));
    }
}

/// Una tarjeta nueva trae una base vacía: nunca reemplaza a la copia de la laptop.
#[test]
fn otra_base_no_pisa_la_copia() {
    let mut laptop = Db::en_memoria().unwrap();
    laptop.guardar_pendiente(&pendiente("Mío"), AHORA).unwrap();
    laptop.meta_escribir("base_principal", "a").unwrap();
    let suya = laptop.clon().unwrap();
    let pi = RefCell::new(Db::en_memoria().unwrap());
    let r = recibir(&mut laptop, &canal(&pi)(&[]).unwrap());
    assert!(matches!(r, Err(Error::SinRaspberry)));
    assert!(sola::juntar(&mut laptop, canal(&pi)).is_err());
    assert_eq!(titulos(&laptop), ["Mío"]);
    let pi = RefCell::new(suya);
    recibir(&mut laptop, &canal(&pi)(&[]).unwrap()).unwrap();
}

#[test]
fn la_configuracion_de_la_raspberry_no_lleva_rutas_de_windows() {
    use pendientes_core::raspberry::estreno::config_para_la_raspberry;
    let t = config_para_la_raspberry(
        "[google]\nclient_id='x'\nclient_secret='y'\ncorreo='yo@gmail.com'\n[excel]\nruta='C:\\V.xlsx'\nhoja='Datos'\n\
         [avisos]\nresumen='no'\n[resumen]\nprograma='C:\\claude.exe'\nmodelo='haiku'\n[rutas]\nrespaldos='C:\\r'\n\
         [enlaces]\nnavegador='C:\\n.exe'\n[raspberry]\ndestino='pi@x'\n",
    )
    .unwrap();
    assert!(!t.contains("C:"), "{t}");
    let cfg = Config::desde_toml(&t, std::path::Path::new("/x")).unwrap();
    assert!(cfg.excel.remoto && cfg.raspberry.is_none());
    assert_eq!(
        cfg.avisos.resumen,
        pendientes_core::config::AvisoResumen::No
    );
    assert_eq!(cfg.excel.hoja, "Datos");
}

/// Con una copia de la base real (`PENDIENTES_COPIA=ruta`): va y viene completa. No muestra datos.
#[test]
#[ignore = "necesita PENDIENTES_COPIA"]
fn una_copia_real_va_y_viene_igual() {
    let ruta = std::env::var("PENDIENTES_COPIA").unwrap();
    let mut laptop = Db::abrir(std::path::Path::new(&ruta)).unwrap();
    let original = laptop.clon().unwrap();
    let pi = RefCell::new(laptop.clon().unwrap());
    let ev = laptop.correos().unwrap().first().map(|c| c.id).unwrap();
    let inicio = std::time::Instant::now();
    cambiar_con(&mut laptop, canal(&pi), "id", |d| {
        d.guardar_pendiente(&pendiente("X"), AHORA)
    })
    .unwrap();
    println!(
        "cambio en {:?}, base de {} KB",
        inicio.elapsed(),
        laptop.a_bytes().unwrap().len() / 1024
    );
    // Solo la fila nueva y la marca del último cambio.
    assert_eq!(original.diferencias(&pi.borrow()).unwrap().len(), 2);
    sola::cambiar(&mut laptop, sin_red, |d| d.atender_correo(ev, true)).unwrap();
    sola::cambiar(&mut laptop, sin_red, |d| d.pendiente_de_correo(ev, AHORA)).unwrap();
    sola::juntar(&mut laptop, canal(&pi)).unwrap();
    assert!(sola::sin_juntar(&laptop).unwrap().is_empty());
    assert!(laptop.diferencias(&pi.borrow()).unwrap().is_empty());
    assert!(pi.borrow().correos_con_id(&[ev]).unwrap()[0].atendido);
}
