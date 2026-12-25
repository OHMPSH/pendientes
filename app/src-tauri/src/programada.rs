//! Apertura programada: abre la ventana en Hoy la primera vez del día, al encender la
//! computadora o a la hora del resumen. Un hilo duerme en un canal con tiempo límite; guardar
//! los ajustes lo despierta para usar la hora nueva.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;

use chrono::{Duration, Local, NaiveDateTime, NaiveTime};
use pendientes_core::{resumen_dia, tiempo};
use tauri::{AppHandle, Emitter, Manager};

use crate::comandos::ajustes::HORA_POR_DEFECTO;
use crate::estado::Estado;
use crate::ventana;

/// Para avisar al hilo que la hora cambió.
pub struct Despertador(pub Mutex<Sender<()>>);

impl Despertador {
    pub fn avisar(&self) {
        if let Ok(tx) = self.0.lock() {
            // Si el hilo ya terminó no hay a quién avisar.
            let _ = tx.send(());
        }
    }
}

fn hora_de(texto: &str) -> NaiveTime {
    NaiveTime::parse_from_str(texto, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(HORA_POR_DEFECTO, "%H:%M"))
        .unwrap_or(NaiveTime::MIN)
}

/// Tope de cada espera. Windows no cuenta el tiempo dormido, así que al despertar la
/// computadora se nota en unos minutos que la hora ya pasó.
const TOPE: Duration = Duration::minutes(5);

/// Cuánto esperar: hasta la hora del resumen, sin pasar del tope.
pub fn espera(ahora: NaiveDateTime, hora: &str) -> Duration {
    let falta = ahora.date().and_time(hora_de(hora)) - ahora;
    if falta > Duration::zero() {
        falta.min(TOPE)
    } else {
        TOPE
    }
}

/// Toca abrir si hoy no se ha abierto y ya es hora. Al encender la computadora no se espera
/// a la hora.
pub fn toca(ahora: NaiveDateTime, hora: &str, abierta_hoy: bool, al_arrancar: bool) -> bool {
    !abierta_hoy && (al_arrancar || ahora.time() >= hora_de(hora))
}

/// Arranca el hilo y devuelve el despertador para manejarlo como estado de la app.
pub fn iniciar(app: AppHandle) -> Despertador {
    let (tx, rx) = channel();
    thread::spawn(move || esperar(app, rx));
    Despertador(Mutex::new(tx))
}

fn esperar(app: AppHandle, rx: Receiver<()>) {
    let mut al_arrancar = true;
    loop {
        let (hora, ultima) = app
            .state::<Estado>()
            .con(|d| {
                Ok((
                    d.db.ajuste("hora_resumen")?,
                    d.db.ajuste(ventana::ULTIMA_APERTURA)?,
                ))
            })
            .unwrap_or_default();
        let hora = hora.unwrap_or_else(|| HORA_POR_DEFECTO.into());
        let abierta_hoy = ultima.is_some_and(|u| u == resumen_dia::jornada(tiempo::ahora()));
        let ahora = Local::now().naive_local();
        if toca(ahora, &hora, abierta_hoy, al_arrancar) {
            let h = app.clone();
            let _ = app.run_on_main_thread(move || {
                ventana::mostrar(&h);
                // Si la ventana ya estaba abierta, que vaya a Hoy y se vuelva a leer.
                let _ = h.emit_to(ventana::ETIQUETA, "ir-a", "hoy");
            });
        }
        al_arrancar = false;
        match rx.recv_timeout(espera(ahora, &hora).to_std().unwrap_or_default()) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::{espera, toca};
    use chrono::{Duration, NaiveDateTime};

    fn t(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn espera_hasta_la_hora_sin_pasar_del_tope() {
        assert_eq!(espera(t("2026-12-18 07:28"), "07:30"), Duration::minutes(2));
        assert_eq!(espera(t("2026-12-18 01:00"), "07:30"), Duration::minutes(5));
        assert_eq!(espera(t("2026-12-18 07:30"), "07:30"), Duration::minutes(5));
    }

    #[test]
    fn abre_una_vez_al_dia_desde_la_hora() {
        assert!(!toca(t("2026-12-18 07:29"), "07:30", false, false));
        assert!(toca(t("2026-12-18 07:30"), "07:30", false, false));
        // La computadora despertó tarde.
        assert!(toca(t("2026-12-18 10:15"), "07:30", false, false));
        assert!(!toca(t("2026-12-18 10:15"), "07:30", true, false));
    }

    #[test]
    fn al_encender_no_espera_la_hora() {
        assert!(toca(t("2026-12-18 06:10"), "07:30", false, true));
        assert!(!toca(t("2026-12-18 06:10"), "07:30", true, true));
    }

    #[test]
    fn hora_invalida_usa_0730() {
        assert!(!toca(t("2026-12-18 07:00"), "25:99", false, false));
        assert!(toca(t("2026-12-18 07:30"), "25:99", false, false));
    }
}
