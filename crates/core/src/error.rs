//! Tipo de error único de la librería.

use std::path::PathBuf;

/// Resultado con el error de la librería.
pub type Resultado<T> = Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no se pudo leer {ruta}: {fuente}")]
    Archivo {
        ruta: PathBuf,
        #[source]
        fuente: std::io::Error,
    },

    #[error("E/S: {0}")]
    Io(#[from] std::io::Error),

    #[error("configuración inválida en {ruta}: {detalle}")]
    Config { ruta: PathBuf, detalle: String },

    #[error("reglas inválidas: {0}")]
    Reglas(String),

    #[error("base de datos: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("el Excel está abierto en otro programa; se reintentará en la siguiente corrida")]
    ExcelBloqueado,

    #[error("Excel: {0}")]
    Excel(String),

    #[error("Google: {0}")]
    Google(String),

    #[error("no hay sesión de Google guardada; ejecuta `motor login`")]
    SinSesion,

    /// La cuenta se conectó sin marcar la casilla del calendario.
    #[error("no diste permiso para ver el calendario")]
    CalendarioSinPermiso,

    #[error("Falta habilitar Google Calendar API en tu proyecto de Google Cloud.")]
    CalendarioApagado,

    #[error("{0}")]
    Revision(String),

    /// Registro que la app pidió y ya no está (p. ej. se borró mientras se editaba).
    #[error("{0}")]
    NoExiste(String),

    #[error("aviso: {0}")]
    Aviso(String),

    #[error("{0}")]
    Claude(String),

    #[error("No hay conexión con la Raspberry. Por ahora solo puedes consultar.")]
    SinRaspberry,

    #[error("Raspberry: {0}")]
    Raspberry(String),

    #[error("almacén de secretos: {0}")]
    Secretos(String),
}

impl Error {
    /// Atajo para errores de lectura de archivo con su ruta.
    pub fn archivo(ruta: impl Into<PathBuf>, fuente: std::io::Error) -> Self {
        Error::Archivo {
            ruta: ruta.into(),
            fuente,
        }
    }
}

impl From<zip::result::ZipError> for Error {
    fn from(e: zip::result::ZipError) -> Self {
        Error::Excel(e.to_string())
    }
}

impl From<calamine::XlsxError> for Error {
    fn from(e: calamine::XlsxError) -> Self {
        Error::Excel(e.to_string())
    }
}
