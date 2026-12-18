//! Lógica de Pendientes: configuración, base de datos, reglas, Excel y correo.

pub mod config;
pub mod error;
pub mod modelo;
pub mod texto;

pub use error::{Error, Resultado};
