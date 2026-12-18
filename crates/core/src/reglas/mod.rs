//! Motor de reglas: clasifica correos según reglas.toml (sin IA).

mod definicion;
mod motor;

pub use motor::{Coincidencia, MotorReglas};
