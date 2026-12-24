//! Cliente mínimo de la API de Google Calendar (solo lectura).

use chrono::{DateTime, NaiveDate, SecondsFormat};
use serde_json::Value;

use super::{CalendarioRemoto, EventoRemoto, FuenteCalendario};
use crate::correo::google::{ClienteGoogle, razones};
use crate::correo::http::{codificar, mensaje_error};
use crate::error::{Error, Resultado};
use crate::tiempo::iso;

const API: &str = "https://www.googleapis.com/calendar/v3";

/// Solo los campos que se usan, para bajar lo menos posible.
const CAMPOS_EVENTO: &str = "nextPageToken,items(id,iCalUID,summary,location,htmlLink,eventType,start,end,attendees(self,responseStatus))";
const CAMPOS_LISTA: &str = "nextPageToken,items(id,summary,summaryOverride,selected)";

pub struct GoogleCalendar {
    cliente: ClienteGoogle,
}

impl GoogleCalendar {
    pub fn nuevo(cliente: ClienteGoogle) -> GoogleCalendar {
        GoogleCalendar { cliente }
    }

    fn obtener(&mut self, url: &str) -> Resultado<Value> {
        let (estado, cuerpo) = self.cliente.respuesta(url)?;
        if estado == 200 {
            return Ok(cuerpo);
        }
        let conocido = (estado == 403).then(|| error_de_403(&cuerpo)).flatten();
        Err(conocido.unwrap_or_else(|| {
            Error::Google(format!(
                "Calendar HTTP {estado}: {}",
                mensaje_error(&cuerpo)
            ))
        }))
    }

    /// Junta los elementos de todas las páginas; `url` arma la dirección de cada una.
    fn paginas<T>(
        &mut self,
        url: impl Fn(Option<&str>) -> String,
        leer: impl Fn(&Value) -> Option<T>,
    ) -> Resultado<Vec<T>> {
        let mut salida = Vec::new();
        let mut pagina: Option<String> = None;
        loop {
            let r = self.obtener(&url(pagina.as_deref()))?;
            salida.extend(
                r["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(&leer),
            );
            match r["nextPageToken"].as_str() {
                Some(p) => pagina = Some(p.to_string()),
                None => return Ok(salida),
            }
        }
    }
}

impl FuenteCalendario for GoogleCalendar {
    fn calendarios(&mut self) -> Resultado<Vec<CalendarioRemoto>> {
        self.paginas(
            |p| {
                con_pagina(
                    format!(
                        "{API}/users/me/calendarList?maxResults=250&fields={}",
                        codificar(CAMPOS_LISTA)
                    ),
                    p,
                )
            },
            calendario_de,
        )
    }

    fn eventos(&mut self, google_id: &str, desde: i64, hasta: i64) -> Resultado<Vec<EventoRemoto>> {
        self.paginas(|p| url_eventos(google_id, desde, hasta, p), evento_de)
    }
}

fn con_pagina(mut url: String, pagina: Option<&str>) -> String {
    if let Some(p) = pagina {
        url.push_str(&format!("&pageToken={}", codificar(p)));
    }
    url
}

fn url_eventos(google_id: &str, desde: i64, hasta: i64, pagina: Option<&str>) -> String {
    let utc = |epoch: i64| {
        codificar(
            &DateTime::from_timestamp(epoch, 0)
                .unwrap_or_default()
                .to_rfc3339_opts(SecondsFormat::Secs, true),
        )
    };
    con_pagina(
        format!(
            "{API}/calendars/{}/events?singleEvents=true&orderBy=startTime&maxResults=2500&timeMin={}&timeMax={}&fields={}",
            codificar(google_id),
            utc(desde),
            utc(hasta),
            codificar(CAMPOS_EVENTO)
        ),
        pagina,
    )
}

fn calendario_de(v: &Value) -> Option<CalendarioRemoto> {
    let google_id = v["id"].as_str()?.to_string();
    let nombre = v["summaryOverride"]
        .as_str()
        .or_else(|| v["summary"].as_str())
        .unwrap_or(&google_id)
        .to_string();
    Some(CalendarioRemoto {
        google_id,
        nombre,
        elegido: v["selected"].as_bool().unwrap_or(false),
    })
}

/// Convierte un evento de Google, o `None` si no debe mostrarse (invitación que
/// rechazaste, "lugar de trabajo") o no trae fechas.
fn evento_de(v: &Value) -> Option<EventoRemoto> {
    let rechazado = v["attendees"].as_array().is_some_and(|a| {
        a.iter()
            .any(|x| x["self"] == true && x["responseStatus"] == "declined")
    });
    if rechazado || v["eventType"] == "workingLocation" {
        return None;
    }
    let texto = |campo: &str| v[campo].as_str().unwrap_or("").trim().to_string();
    let (inicio, fin, todo_el_dia) = horario(&v["start"], &v["end"])?;
    let titulo = texto("summary");
    let enlace = texto("htmlLink");
    let de_google = enlace.starts_with("https://www.google.com/calendar/")
        || enlace.starts_with("https://calendar.google.com/");
    Some(EventoRemoto {
        uid: v["iCalUID"].as_str().or_else(|| v["id"].as_str())?.into(),
        titulo: if titulo.is_empty() {
            "Sin título".into()
        } else {
            titulo
        },
        inicio,
        fin,
        todo_el_dia,
        ubicacion: texto("location"),
        enlace: if de_google { enlace } else { String::new() },
    })
}

/// Inicio, fin y si es de todo el día. Google da como fin de estos últimos el día
/// siguiente; aquí se guarda el último día real.
fn horario(inicio: &Value, fin: &Value) -> Option<(String, String, bool)> {
    if let Some(d) = inicio["date"].as_str() {
        let dia = |t: &str| NaiveDate::parse_from_str(t, "%Y-%m-%d").ok();
        let primero = dia(d)?;
        let ultimo = fin["date"]
            .as_str()
            .and_then(dia)
            .and_then(|f| f.pred_opt())
            .map_or(primero, |f| f.max(primero));
        return Some((
            format!("{primero}T00:00:00"),
            format!("{ultimo}T23:59:59"),
            true,
        ));
    }
    let momento = |v: &Value| {
        DateTime::parse_from_rfc3339(v["dateTime"].as_str()?)
            .ok()
            .map(|f| f.timestamp())
    };
    let i = momento(inicio)?;
    Some((iso(i), iso(momento(fin).unwrap_or(i).max(i)), false))
}

/// Los 403 que se arreglan de una forma concreta.
fn error_de_403(cuerpo: &Value) -> Option<Error> {
    razones(cuerpo).into_iter().find_map(|r| match r {
        "insufficientPermissions" | "ACCESS_TOKEN_SCOPE_INSUFFICIENT" => {
            Some(Error::CalendarioSinPermiso)
        }
        "accessNotConfigured" | "SERVICE_DISABLED" => Some(Error::CalendarioApagado),
        _ => None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::tiempo::iso;
    use serde_json::json;

    fn evento(v: Value) -> EventoRemoto {
        evento_de(&v).expect("debía leerse")
    }

    #[test]
    fn todo_el_dia_termina_el_ultimo_dia_real() {
        let e = evento(json!({"iCalUID": "u1", "summary": "Navidad",
            "start": {"date": "2026-12-25"}, "end": {"date": "2026-12-26"}}));
        assert_eq!(e.inicio, "2026-12-25T00:00:00");
        assert_eq!(e.fin, "2026-12-25T23:59:59");
        assert!(e.todo_el_dia);
    }

    #[test]
    fn varios_dias() {
        let e = evento(json!({"id": "a", "summary": "Viaje",
            "start": {"date": "2026-12-24"}, "end": {"date": "2026-12-27"}}));
        assert_eq!(e.fin, "2026-12-26T23:59:59");
        assert_eq!(e.uid, "a");
    }

    #[test]
    fn hora_con_zona_pasa_a_local() {
        let e = evento(
            json!({"iCalUID": "u", "summary": "Llamada", "location": "Teléfono",
            "start": {"dateTime": "2026-12-28T17:30:00Z"},
            "end": {"dateTime": "2026-12-28T12:00:00-06:00"}}),
        );
        assert_eq!(e.inicio, iso(1_798_479_000));
        assert_eq!(e.fin, iso(1_798_480_800));
        assert!(!e.todo_el_dia);
        assert_eq!(e.ubicacion, "Teléfono");
    }

    #[test]
    fn rechazado_se_omite() {
        let con = |yo: bool| {
            json!({"id": "a", "start": {"date": "2026-12-24"}, "end": {"date": "2026-12-25"},
                "attendees": [{"self": yo, "responseStatus": "declined"}]})
        };
        assert_eq!(evento_de(&con(true)), None);
        assert!(evento_de(&con(false)).is_some());
    }

    #[test]
    fn lugar_de_trabajo_se_omite() {
        let v = json!({"id": "a", "eventType": "workingLocation",
            "start": {"date": "2026-12-24"}, "end": {"date": "2026-12-25"}});
        assert_eq!(evento_de(&v), None);
    }

    #[test]
    fn sin_titulo() {
        let e = evento(json!({"id": "a", "start": {"date": "2026-12-24"},
            "end": {"date": "2026-12-25"}}));
        assert_eq!(e.titulo, "Sin título");
    }

    #[test]
    fn enlace_solo_de_google_calendar() {
        let con = |url: &str| {
            evento(
                json!({"id": "a", "htmlLink": url, "start": {"date": "2026-12-24"},
                "end": {"date": "2026-12-25"}}),
            )
            .enlace
        };
        let bueno = "https://www.google.com/calendar/event?eid=abc";
        assert_eq!(con(bueno), bueno);
        assert_eq!(con("https://otro.example/calendar/"), "");
    }

    #[test]
    fn nombre_propio_del_calendario() {
        let c = calendario_de(&json!({"id": "x", "summary": "a@x.com",
            "summaryOverride": "Mío", "selected": true}))
        .unwrap();
        assert_eq!((c.nombre.as_str(), c.elegido), ("Mío", true));
        let c = calendario_de(&json!({"id": "x", "summary": "Festivos"})).unwrap();
        assert_eq!((c.nombre.as_str(), c.elegido), ("Festivos", false));
        assert_eq!(calendario_de(&json!({"summary": "sin id"})), None);
    }

    #[test]
    fn url_codifica_el_id() {
        let u = url_eventos(
            "es.mexican#holiday@group.v.calendar.google.com",
            1_798_479_000,
            1_798_480_800,
            Some("p/1"),
        );
        assert!(u.contains("es.mexican%23holiday%40group"), "{u}");
        assert!(u.contains("singleEvents=true") && u.contains("orderBy=startTime"));
        assert!(u.contains("maxResults=2500"));
        assert!(u.contains("timeMin=2026-12-28T17%3A30%3A00Z"), "{u}");
        assert!(u.contains("timeMax=2026-12-28T18%3A00%3A00Z"), "{u}");
        assert!(u.contains("pageToken=p%2F1"));
    }

    #[test]
    fn razones_de_403() {
        let clasico = |r: &str| json!({"error": {"errors": [{"reason": r}]}});
        let nuevo = |r: &str| json!({"error": {"details": [{"reason": r}]}});
        for v in [
            clasico("insufficientPermissions"),
            nuevo("ACCESS_TOKEN_SCOPE_INSUFFICIENT"),
        ] {
            assert!(matches!(
                error_de_403(&v),
                Some(Error::CalendarioSinPermiso)
            ));
        }
        for v in [clasico("accessNotConfigured"), nuevo("SERVICE_DISABLED")] {
            assert!(matches!(error_de_403(&v), Some(Error::CalendarioApagado)));
        }
        assert!(error_de_403(&clasico("rateLimitExceeded")).is_none());
    }
}
