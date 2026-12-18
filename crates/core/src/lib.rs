//! Lógica de Pendientes: configuración, base de datos, reglas, Excel y correo.

pub mod config;
pub mod correo;
pub mod corrida;
pub mod db;
pub mod emparejar;
pub mod error;
pub mod excel;
pub mod modelo;
pub mod reglas;
pub mod secretos;
pub mod texto;
pub mod tiempo;

pub use error::{Error, Resultado};
