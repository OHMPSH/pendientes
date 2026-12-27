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
pub mod horario;
pub mod mcp;
pub mod modelo;
pub mod navegador;
pub mod plazo;
pub mod raspberry;
pub mod redactar;
pub mod reglas;
pub mod resumen_dia;
pub mod revision;
pub mod secretos;
pub mod telefono;
pub mod texto;
pub mod tiempo;
pub mod trabajo;

pub use error::{Error, Resultado};
