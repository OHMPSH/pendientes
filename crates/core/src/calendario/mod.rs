//! Calendario: los eventos que lee el motor y la fuente de donde vienen.

pub mod google;
mod sincronizar;

pub use sincronizar::sincronizar;

use crate::error::Resultado;

/// Un calendario de la cuenta, tal como lo da la fuente.
#[derive(Debug, Clone, PartialEq)]
pub struct CalendarioRemoto {
    pub google_id: String,
    pub nombre: String,
    /// Si el usuario lo tiene marcado para verse en Google Calendar.
    pub elegido: bool,
}

/// Un evento ya convertido a hora local ("AAAA-MM-DDTHH:MM:SS").
#[derive(Debug, Clone, PartialEq)]
pub struct EventoRemoto {
    /// Igual en todas las copias de una invitación y en todas sus repeticiones.
    pub uid: String,
    pub titulo: String,
    pub inicio: String,
    pub fin: String,
    pub todo_el_dia: bool,
    pub ubicacion: String,
    /// Página del evento en Google Calendar, o vacío.
    pub enlace: String,
}

/// De dónde salen los eventos. Google en producción; una lista fija en las pruebas.
pub trait FuenteCalendario {
    fn calendarios(&mut self) -> Resultado<Vec<CalendarioRemoto>>;
    /// Eventos de un calendario entre dos momentos (segundos Unix), con las repeticiones separadas.
    fn eventos(&mut self, google_id: &str, desde: i64, hasta: i64) -> Resultado<Vec<EventoRemoto>>;
}
