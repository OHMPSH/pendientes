//! Motor de reglas: clasifica correos según reglas.toml (sin IA).

mod definicion;
pub mod fechas;
mod motor;

pub use motor::{Coincidencia, DatoExtraido, MotorReglas};
