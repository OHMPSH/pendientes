//! Lógica de Pendientes: configuración, base de datos, reglas, Excel y correo.

pub mod avisos;
pub mod calendario;
pub mod claude;
pub mod config;
pub mod consultas;
pub mod correo;
pub mod corrida;
pub mod db;
pub mod emparejar;
pub mod error;
pub mod excel;
pub mod mcp;
pub mod modelo;
pub mod navegador;
pub mod ofertas;
mod ofertas_corrida;
pub mod reglas;
pub mod resumen_dia;
pub mod revision;
pub mod secretos;
pub mod texto;
pub mod tiempo;

pub use error::{Error, Resultado};
