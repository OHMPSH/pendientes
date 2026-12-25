//! Tipos del dominio: estados de postulación, plataformas y niveles de aviso.

use crate::texto::normalizar;

/// Estados con el mismo vocabulario que usa el Excel del usuario.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    PostuladoAntes,
    Postulado,
    Solicitado,
    CvVisto,
    EnProceso,
    TestPendiente,
    Finalista,
    Finalizado,
    Rechazado,
}

impl Estado {
    pub const TODOS: [Estado; 9] = [
        Estado::PostuladoAntes,
        Estado::Postulado,
        Estado::Solicitado,
        Estado::CvVisto,
        Estado::EnProceso,
        Estado::TestPendiente,
        Estado::Finalista,
        Estado::Finalizado,
        Estado::Rechazado,
    ];

    /// Texto exacto tal como aparece en la columna "Estado" del Excel.
    pub fn como_texto(self) -> &'static str {
        match self {
            Estado::PostuladoAntes => "Postulado (antes)",
            Estado::Postulado => "Postulado",
            Estado::Solicitado => "Solicitado",
            Estado::CvVisto => "CV Visto",
            Estado::EnProceso => "En proceso",
            Estado::TestPendiente => "Test pendiente",
            Estado::Finalista => "Finalista",
            Estado::Finalizado => "Finalizado",
            Estado::Rechazado => "Rechazado",
        }
    }

    /// Reconoce el estado sin importar mayúsculas ni acentos.
    pub fn desde_texto(texto: &str) -> Option<Estado> {
        let buscado = normalizar(texto);
        Estado::TODOS
            .into_iter()
            .find(|e| normalizar(e.como_texto()) == buscado)
    }

    /// Avance dentro del proceso. Un correo nunca baja el rango de una vacante.
    pub fn rango(self) -> u8 {
        match self {
            Estado::PostuladoAntes | Estado::Postulado | Estado::Solicitado => 1,
            Estado::CvVisto => 2,
            Estado::EnProceso => 3,
            Estado::TestPendiente => 4,
            Estado::Finalista => 5,
            Estado::Finalizado | Estado::Rechazado => 10,
        }
    }

    /// Finalizado y Rechazado cierran la postulación.
    pub fn es_cierre(self) -> bool {
        matches!(self, Estado::Finalizado | Estado::Rechazado)
    }
}

/// Rango de un texto de estado del Excel; 0 si no se reconoce.
pub fn rango_texto(texto: &str) -> u8 {
    Estado::desde_texto(texto).map_or(0, Estado::rango)
}

/// Plataformas de empleo conocidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plataforma {
    Computrabajo,
    Occ,
    LinkedIn,
    Otra,
}

impl Plataforma {
    /// Texto exacto de la columna "Plataforma" del Excel.
    pub fn como_texto(self) -> &'static str {
        match self {
            Plataforma::Computrabajo => "Computrabajo",
            Plataforma::Occ => "OCC",
            Plataforma::LinkedIn => "LinkedIn",
            Plataforma::Otra => "Otra",
        }
    }

    /// Página donde la plataforma muestra las postulaciones hechas (pide iniciar sesión).
    pub fn pagina_postulaciones(self) -> Option<&'static str> {
        match self {
            Plataforma::Computrabajo => {
                Some("https://candidato.mx.computrabajo.com/candidate/match")
            }
            Plataforma::Occ => Some("https://candidato.occ.com.mx/postulaciones"),
            Plataforma::LinkedIn => {
                Some("https://www.linkedin.com/my-items/saved-jobs/?cardType=APPLIED")
            }
            Plataforma::Otra => None,
        }
    }

    pub fn desde_texto(texto: &str) -> Plataforma {
        match normalizar(texto).as_str() {
            "computrabajo" => Plataforma::Computrabajo,
            "occ" | "occ mundial" => Plataforma::Occ,
            "linkedin" => Plataforma::LinkedIn,
            _ => Plataforma::Otra,
        }
    }
}

/// Una fila de la hoja "Datos" del Excel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilaDatos {
    /// Número de fila en Excel (la primera fila de datos es la 2).
    pub fila: u32,
    /// Columna "¿Sigue activa?" = "Sí".
    pub activa: bool,
    pub puesto: String,
    pub empresa: String,
    pub plataforma: String,
    pub estado: String,
    pub notas: String,
    /// Columna "Sueldo mensual", como está escrita ("" si no hay columna).
    pub sueldo: String,
}

/// Importancia de un aviso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NivelAviso {
    Normal,
    Urgente,
}

impl NivelAviso {
    pub fn como_texto(self) -> &'static str {
        match self {
            NivelAviso::Normal => "normal",
            NivelAviso::Urgente => "urgente",
        }
    }

    pub fn desde_texto(texto: &str) -> Option<NivelAviso> {
        match normalizar(texto).as_str() {
            "normal" => Some(NivelAviso::Normal),
            "urgente" => Some(NivelAviso::Urgente),
            _ => None,
        }
    }
}

/// Categoría de un correo: postulaciones o una de las personales.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Categoria {
    Postulacion,
    Pago,
    Paquete,
    Cita,
    Seguridad,
}

impl Categoria {
    /// Acepta el texto de reglas.toml y de la base ("pago", "paquete"…).
    pub fn desde_texto(texto: &str) -> Option<Categoria> {
        match texto.trim() {
            "postulacion" => Some(Categoria::Postulacion),
            "pago" => Some(Categoria::Pago),
            "paquete" => Some(Categoria::Paquete),
            "cita" => Some(Categoria::Cita),
            "seguridad" => Some(Categoria::Seguridad),
            _ => None,
        }
    }

    /// Texto que se guarda en la base y que usa la app.
    pub fn como_texto(self) -> &'static str {
        match self {
            Categoria::Postulacion => "postulacion",
            Categoria::Pago => "pago",
            Categoria::Paquete => "paquete",
            Categoria::Cita => "cita",
            Categoria::Seguridad => "seguridad",
        }
    }
}
