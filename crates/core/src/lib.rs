//! Lógica de Pendientes: configuración, base de datos, reglas, Excel y correo.

pub mod config;
pub mod correo;
pub mod db;
pub mod error;
pub mod excel;
pub mod modelo;
pub mod reglas;
pub mod texto;
pub mod tiempo;

pub use error::{Error, Resultado};
