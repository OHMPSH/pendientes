//! Tipos que viajan a la interfaz, con los mismos nombres que `app/src/lib/tipos.ts`.

use std::collections::HashMap;

use pendientes_core::consultas::{CambioReciente, Resumen as ResumenCore};
use pendientes_core::db;
use serde::{Deserialize, Serialize};

/// La interfaz usa prioridad 1–3; en la base 0 significa "sin prioridad".
fn prioridad(p: u8) -> u8 {
    p.clamp(1, 3)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vacante {
    pub id: i64,
    pub fila: u32,
    pub puesto: String,
    pub empresa: String,
    pub plataforma: String,
    /// La hoja Datos que lee el motor no trae lugar, sueldo, modalidad ni requisitos.
    pub lugar: String,
    pub sueldo: String,
    pub modalidad: String,
    pub requisitos: String,
    pub estado: String,
    pub activa: bool,
    pub notas: String,
    pub actualizado: String,
}

impl From<db::Vacante> for Vacante {
    fn from(v: db::Vacante) -> Self {
        Vacante {
            id: v.id,
            fila: v.fila_excel.unwrap_or(0),
            puesto: v.puesto,
            empresa: v.empresa,
            plataforma: v.plataforma,
            lugar: String::new(),
            sueldo: String::new(),
            modalidad: String::new(),
            requisitos: String::new(),
            estado: v.estado,
            activa: v.activa,
            notas: v.notas,
            actualizado: v.actualizado_en,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cambio {
    pub fecha: String,
    pub anterior: Option<String>,
    pub nuevo: String,
    pub origen: String,
    pub detalle: String,
}

impl From<db::Historial> for Cambio {
    fn from(h: db::Historial) -> Self {
        Cambio {
            fecha: h.fecha,
            anterior: h.estado_anterior,
            nuevo: h.estado_nuevo,
            origen: h.origen,
            detalle: h.detalle,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pendiente {
    pub id: i64,
    pub titulo: String,
    pub detalle: String,
    pub limite: Option<String>,
    pub prioridad: u8,
    pub hecho: bool,
    pub lista: String,
    /// manual | correo | postulacion
    pub origen: String,
    /// Correo del que salió, para abrirlo en Gmail.
    pub correo: Option<i64>,
}

impl From<db::Pendiente> for Pendiente {
    fn from(p: db::Pendiente) -> Self {
        let origen = match (p.origen.as_str(), p.vacante_id) {
            ("correo", Some(_)) => "postulacion".to_string(),
            _ => p.origen,
        };
        Pendiente {
            id: p.id,
            titulo: p.titulo,
            detalle: p.notas,
            limite: p.fecha_limite,
            prioridad: prioridad(p.prioridad),
            hecho: p.hecho,
            lista: p.lista,
            origen,
            correo: p.evento_id,
        }
    }
}

/// Pendiente que llega de la interfaz: nuevo (sin id) o editado.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendienteEntrada {
    pub id: Option<i64>,
    pub titulo: String,
    #[serde(default)]
    pub detalle: String,
    pub limite: Option<String>,
    pub prioridad: u8,
    #[serde(default)]
    pub hecho: bool,
    pub lista: String,
}

impl From<PendienteEntrada> for db::PendienteGuardar {
    fn from(p: PendienteEntrada) -> Self {
        db::PendienteGuardar {
            id: p.id,
            titulo: p.titulo.trim().to_string(),
            notas: p.detalle,
            fecha_limite: p.limite.filter(|l| !l.is_empty()),
            prioridad: prioridad(p.prioridad),
            hecho: p.hecho,
            lista: p.lista,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sugerencia {
    pub fila: u32,
    pub puesto: String,
    pub empresa: String,
    pub estado: String,
    pub activa: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Revision {
    pub id: i64,
    pub fecha: String,
    pub remitente: String,
    pub asunto: String,
    pub estado: Option<String>,
    pub motivo: String,
    pub sugerencias: Vec<Sugerencia>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoAsignar {
    pub estado: Option<String>,
    pub escrito_en_excel: bool,
    pub en_espera: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reciente {
    pub vacante: String,
    pub empresa: String,
    pub anterior: Option<String>,
    pub nuevo: String,
    pub fecha: String,
}

impl From<CambioReciente> for Reciente {
    fn from(c: CambioReciente) -> Self {
        Reciente {
            vacante: c.puesto,
            empresa: c.empresa,
            anterior: c.anterior,
            nuevo: c.nuevo,
            fecha: c.fecha,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resumen {
    pub nombre: String,
    pub por_estado: HashMap<String, i64>,
    pub activas: i64,
    pub cerradas: i64,
    pub evaluaciones: Vec<Pendiente>,
    pub vencidos: Vec<Pendiente>,
    pub recientes: Vec<Reciente>,
    pub por_revisar: i64,
    pub ofertas: Option<i64>,
    pub ultima_revision: String,
}

impl Resumen {
    pub fn desde(r: ResumenCore, nombre: String) -> Self {
        Resumen {
            nombre,
            por_estado: r.por_estado,
            activas: r.activas,
            cerradas: r.cerradas,
            evaluaciones: r.evaluaciones.into_iter().map(Into::into).collect(),
            vencidos: r.vencidos.into_iter().map(Into::into).collect(),
            recientes: r.recientes.into_iter().map(Into::into).collect(),
            por_revisar: r.por_revisar,
            ofertas: r.ofertas,
            ultima_revision: r.ultima_revision.unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cuenta {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub color: String,
    /// Hay token guardado en el Credential Manager.
    pub sesion: bool,
    /// Es la cuenta de `[google].correo` (postulaciones y Excel).
    pub trabajo: bool,
    /// Lugar entre las sesiones de Google del navegador (0 = la primera).
    pub posicion: Option<i64>,
}

impl Cuenta {
    pub fn de(c: db::Cuenta, correo_trabajo: &str, sesion: bool) -> Self {
        Cuenta {
            id: c.id,
            trabajo: c.correo.eq_ignore_ascii_case(correo_trabajo),
            nombre: c.nombre,
            correo: c.correo,
            color: c.color,
            sesion,
            posicion: c.posicion,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct DatoCorreo {
    pub etiqueta: String,
    pub valor: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Correo {
    pub id: i64,
    pub cuenta: i64,
    pub categoria: String,
    pub remitente: String,
    pub asunto: String,
    pub fecha: String,
    pub extracto: String,
    pub datos: Vec<DatoCorreo>,
    pub limite: Option<String>,
    pub importante: bool,
    pub leido: bool,
    pub atendido: bool,
    pub con_pendiente: bool,
}

impl From<db::Correo> for Correo {
    fn from(c: db::Correo) -> Self {
        Correo {
            id: c.id,
            cuenta: c.cuenta_id.unwrap_or(0),
            categoria: c.categoria,
            remitente: c.remitente,
            asunto: c.asunto,
            fecha: c.fecha,
            extracto: c.extracto,
            // Un JSON dañado no debe tumbar la lista: se muestra sin datos extraídos.
            datos: serde_json::from_str(&c.datos).unwrap_or_default(),
            limite: c.limite,
            importante: c.importante,
            leido: c.leido,
            atendido: c.atendido,
            con_pendiente: c.con_pendiente,
        }
    }
}

/// Número de portadas distintas de los deseos en la interfaz.
const PORTADAS: i64 = 11;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Deseo {
    pub id: i64,
    pub nombre: String,
    pub tipo: String,
    pub precio: Option<i64>,
    pub enlace: String,
    pub prioridad: u8,
    pub nota: String,
    pub cumplido: bool,
    pub portada: i64,
}

impl From<db::Deseo> for Deseo {
    fn from(d: db::Deseo) -> Self {
        Deseo {
            portada: d.id % PORTADAS,
            id: d.id,
            nombre: d.nombre,
            tipo: d.tipo,
            precio: d.precio,
            enlace: d.enlace,
            prioridad: prioridad(d.prioridad),
            nota: d.nota,
            cumplido: d.cumplido,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeseoEntrada {
    pub id: Option<i64>,
    pub nombre: String,
    pub tipo: String,
    pub precio: Option<i64>,
    #[serde(default)]
    pub enlace: String,
    pub prioridad: u8,
    #[serde(default)]
    pub nota: String,
    #[serde(default)]
    pub cumplido: bool,
}

impl From<DeseoEntrada> for db::DeseoGuardar {
    fn from(d: DeseoEntrada) -> Self {
        db::DeseoGuardar {
            id: d.id,
            nombre: d.nombre.trim().to_string(),
            tipo: d.tipo,
            precio: d.precio,
            enlace: d.enlace,
            prioridad: prioridad(d.prioridad),
            nota: d.nota,
            cumplido: d.cumplido,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Habito {
    pub id: i64,
    pub nombre: String,
    pub dias: Vec<u8>,
    pub hora: Option<String>,
    pub color: String,
    pub hechos: Vec<String>,
}

impl From<db::Habito> for Habito {
    fn from(h: db::Habito) -> Self {
        Habito {
            id: h.id,
            nombre: h.nombre,
            dias: h.dias,
            hora: h.hora,
            color: h.color,
            hechos: h.hechos,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HabitoEntrada {
    pub id: Option<i64>,
    pub nombre: String,
    pub dias: Vec<u8>,
    pub hora: Option<String>,
    #[serde(default)]
    pub color: String,
}

impl From<HabitoEntrada> for db::HabitoGuardar {
    fn from(h: HabitoEntrada) -> Self {
        db::HabitoGuardar {
            id: h.id,
            nombre: h.nombre.trim().to_string(),
            dias: h.dias.into_iter().filter(|d| *d < 7).collect(),
            hora: h.hora.filter(|x| !x.is_empty()),
            color: h.color,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evento {
    pub id: i64,
    pub titulo: String,
    pub inicio: String,
    pub fin: String,
    pub todo_el_dia: bool,
    /// Grupo: personal, trabajo o postulaciones.
    pub calendario: String,
    pub lugar: String,
    /// Página en Google Calendar, o vacío.
    pub enlace: String,
}

impl From<db::EventoCalendario> for Evento {
    fn from(e: db::EventoCalendario) -> Self {
        Evento {
            id: e.id,
            titulo: e.titulo,
            inicio: e.inicio,
            fin: e.fin,
            todo_el_dia: e.todo_el_dia,
            calendario: e.grupo,
            lugar: e.ubicacion,
            enlace: e.enlace,
        }
    }
}

/// Un calendario de una cuenta, para elegir su grupo en Ajustes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarioCuenta {
    pub id: i64,
    pub nombre: String,
    pub cuenta: String,
    pub grupo: String,
    pub visible: bool,
}

impl From<db::Calendario> for CalendarioCuenta {
    fn from(c: db::Calendario) -> Self {
        CalendarioCuenta {
            id: c.id,
            nombre: c.nombre,
            cuenta: c.cuenta,
            grupo: c.grupo,
            visible: c.visible,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ajustes {
    pub hora_resumen: String,
    #[serde(default)]
    pub cuentas: Vec<Cuenta>,
    #[serde(default)]
    pub ruta_excel: String,
    pub ntfy_tema: Option<String>,
    pub arranque_windows: bool,
}

/// Modo de Postulaciones. Montos en centavos al mes.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModoTrabajo {
    pub con_trabajo: bool,
    pub sueldo_minimo: Option<i64>,
    pub empresas: String,
    /// El del Presupuesto (0 si no se ha escrito); al guardar no se usa.
    #[serde(default)]
    pub sueldo_actual: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Oferta {
    pub puesto: String,
    pub empresa: String,
    pub sueldo: String,
    pub paga_mas: bool,
}

/// Un correo con una o varias ofertas que interesan.
#[derive(Serialize)]
pub struct CorreoOferta {
    pub id: i64,
    pub fecha: String,
    pub remitente: String,
    pub ofertas: Vec<Oferta>,
}

impl From<db::CorreoOferta> for CorreoOferta {
    fn from(c: db::CorreoOferta) -> Self {
        CorreoOferta {
            id: c.id,
            fecha: c.fecha,
            remitente: c.remitente,
            ofertas: c
                .ofertas
                .into_iter()
                .map(|o| Oferta {
                    puesto: o.puesto,
                    empresa: o.empresa,
                    sueldo: o.sueldo,
                    paga_mas: o.paga_mas,
                })
                .collect(),
        }
    }
}

#[derive(Serialize)]
pub struct EstadoApp {
    pub listo: bool,
    pub error: Option<String>,
    /// Es la app de prueba, con datos copiados.
    pub prueba: bool,
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cuenta_dto_marca_trabajo_y_sesion() {
        let c = db::Cuenta {
            id: 1,
            nombre: "Trabajo".into(),
            correo: "a@x.com".into(),
            color: String::new(),
            activa: true,
            posicion: Some(1),
        };
        let dto = Cuenta::de(c, "A@x.com", false);
        assert!(dto.trabajo);
        assert!(!dto.sesion);
        assert_eq!(dto.posicion, Some(1));
    }

    #[test]
    fn evento_dto_lleva_grupo_todo_el_dia_y_enlace() {
        let json = serde_json::to_value(Evento::from(db::EventoCalendario {
            id: 3,
            titulo: "Entrevista".into(),
            inicio: "2026-12-25T00:00:00".into(),
            fin: "2026-12-25T23:59:59".into(),
            todo_el_dia: true,
            ubicacion: "En línea".into(),
            enlace: "https://calendar.google.com/x".into(),
            grupo: "postulaciones".into(),
        }))
        .unwrap();
        assert_eq!(json["calendario"], "postulaciones");
        assert_eq!(json["todoElDia"], true);
        assert_eq!(json["enlace"], "https://calendar.google.com/x");
        assert_eq!(json["lugar"], "En línea");
    }

    fn pendiente(origen: &str, vacante: Option<i64>) -> db::Pendiente {
        db::Pendiente {
            id: 7,
            titulo: "Completar test".into(),
            notas: String::new(),
            fecha_limite: Some("2026-12-20".into()),
            prioridad: 0,
            hecho: false,
            lista: "Trabajo".into(),
            origen: origen.into(),
            vacante_id: vacante,
            evento_id: Some(7),
        }
    }

    #[test]
    fn pendiente_dto_en_camel_case() {
        let json = serde_json::to_value(Pendiente::from(pendiente("correo", Some(3)))).unwrap();
        assert_eq!(json["limite"], "2026-12-20");
        assert_eq!(json["lista"], "Trabajo");
        assert_eq!(json["origen"], "postulacion");
        assert_eq!(json["prioridad"], 1);
        assert_eq!(json["correo"], 7);
        let manual = serde_json::to_value(Pendiente::from(pendiente("manual", None))).unwrap();
        assert_eq!(manual["origen"], "manual");
    }

    #[test]
    fn correo_con_datos_danados_no_falla() {
        let c = db::Correo {
            id: 1,
            cuenta_id: None,
            categoria: "pago".into(),
            remitente: "a".into(),
            asunto: "b".into(),
            fecha: "2026-12-18T07:00:00".into(),
            extracto: String::new(),
            datos: "{no es json".into(),
            limite: None,
            importante: true,
            leido: false,
            atendido: false,
            con_pendiente: false,
        };
        let json = serde_json::to_value(Correo::from(c)).unwrap();
        assert_eq!(json["datos"], serde_json::json!([]));
        assert_eq!(json["cuenta"], 0);
    }

    #[test]
    fn ajustes_llegan_en_camel_case() {
        let a: Ajustes = serde_json::from_str(
            r#"{"horaResumen":"08:15","ntfyTema":null,"arranqueWindows":true}"#,
        )
        .unwrap();
        assert_eq!(a.hora_resumen, "08:15");
        assert!(a.arranque_windows);
    }
}
