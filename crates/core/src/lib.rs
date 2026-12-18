//! Lógica de Pendientes: configuración, base de datos, reglas, Excel y correo.

pub mod config;
pub mod db;
pub mod error;
pub mod modelo;
pub mod texto;
pub mod tiempo;

pub use error::{Error, Resultado};
