//! Excel del usuario: leer la hoja Datos y modificar celdas sin alterar nada más.

mod edicion;
mod lectura;
mod xml;

pub use edicion::{CambioCelda, escribir_celdas};
pub use lectura::{HojaDatos, leer_hoja};
