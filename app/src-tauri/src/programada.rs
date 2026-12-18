//! Apertura programada: un hilo duerme hasta la hora del resumen y abre la ventana en Hoy.
//! No sondea: espera en un canal con tiempo límite; guardar los ajustes lo despierta para
//! recalcular con la hora nueva.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;

use chrono::{Duration, Local, NaiveDateTime, NaiveTime};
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

/// Siguiente momento a la hora `hora` ("HH:MM"): hoy si aún no llega, si no mañana.
pub fn siguiente_apertura(ahora: NaiveDateTime, hora: &str) -> NaiveDateTime {
    let hoy = ahora.date().and_time(hora_de(hora));
    if hoy > ahora {
        hoy
    } else {
        hoy + Duration::days(1)
    }
}

/// Arranca el hilo y devuelve el despertador para manejarlo como estado de la app.
pub fn iniciar(app: AppHandle) -> Despertador {
    let (tx, rx) = channel();
    thread::spawn(move || esperar(app, rx));
    Despertador(Mutex::new(tx))
}

fn esperar(app: AppHandle, rx: Receiver<()>) {
    loop {
        let hora = app
            .state::<Estado>()
            .con(|d| d.db.ajuste("hora_resumen"))
            .ok()
            .flatten()
            .unwrap_or_else(|| HORA_POR_DEFECTO.into());
        let ahora = Local::now().naive_local();
        let espera = (siguiente_apertura(ahora, &hora) - ahora)
            .to_std()
            .unwrap_or_default();
        match rx.recv_timeout(espera) {
            Ok(()) => continue,
            Err(RecvTimeoutError::Timeout) => {
                let h = app.clone();
                let _ = app.run_on_main_thread(move || {
                    ventana::mostrar(&h);
                    // Si la ventana ya estaba abierta, que vaya a Hoy.
                    let _ = h.emit_to(ventana::ETIQUETA, "ir-a", "hoy");
                });
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::siguiente_apertura;
    use chrono::NaiveDateTime;

    fn t(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    #[test]
    fn antes_de_la_hora_es_hoy() {
        assert_eq!(
            siguiente_apertura(t("2026-12-18 06:00"), "07:30"),
            t("2026-12-18 07:30")
        );
    }

    #[test]
    fn despues_de_la_hora_es_manana() {
        assert_eq!(
            siguiente_apertura(t("2026-12-18 09:00"), "07:30"),
            t("2026-12-19 07:30")
        );
    }

    #[test]
    fn exactamente_a_la_hora_es_manana() {
        assert_eq!(
            siguiente_apertura(t("2026-12-18 07:30"), "07:30"),
            t("2026-12-19 07:30")
        );
    }

    #[test]
    fn fin_de_mes_pasa_al_dia_1() {
        assert_eq!(
            siguiente_apertura(t("2026-12-31 22:00"), "07:30"),
            t("2027-01-01 07:30")
        );
    }

    #[test]
    fn hora_invalida_usa_0730() {
        assert_eq!(
            siguiente_apertura(t("2026-12-18 06:00"), "25:99"),
            t("2026-12-18 07:30")
        );
    }
}
