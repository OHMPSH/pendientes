//! Compilación y evaluación de las reglas.

use chrono::NaiveDate;
use regex::Regex;
use serde::Serialize;

use super::definicion::{ArchivoReglas, CapturaToml, ReglaToml};
use super::fechas::leer_fecha;
use crate::correo::CorreoEntrante;
use crate::error::{Error, Resultado};
use crate::modelo::{Categoria, Estado, NivelAviso, Plataforma};
use crate::texto::{buscar_en_original, contiene_palabra, normalizar, simplificar};

/// Dato sacado de un correo por una regla, p. ej. Monto: $1,150.00.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DatoExtraido {
    pub etiqueta: String,
    pub valor: String,
}

/// Resultado de una regla que coincidió con un correo.
#[derive(Debug, Clone, PartialEq)]
pub struct Coincidencia {
    pub regla_id: String,
    pub ignorar: bool,
    pub plataforma: Option<Plataforma>,
    pub estado: Option<Estado>,
    pub aviso: Option<NivelAviso>,
    /// Texto del pendiente ya con {asunto}/{puesto}/{empresa} reemplazados.
    pub pendiente: Option<String>,
    /// Puesto y empresa capturados, normalizados (para buscar la vacante).
    pub puesto: Option<String>,
    pub empresa: Option<String>,
    pub categoria: Categoria,
    pub importante: bool,
    /// Datos extraídos con su texto original (mayúsculas incluidas).
    pub datos: Vec<DatoExtraido>,
    /// Fecha límite leída del correo.
    pub limite: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Campo {
    Asunto,
    Cuerpo,
}

struct Regla {
    id: String,
    remitentes: Vec<String>,
    asunto: Vec<String>,
    cuerpo: Vec<String>,
    capturas: Vec<(Campo, Regex)>,
    plataforma: Option<Plataforma>,
    estado: Option<Estado>,
    pendiente: Option<String>,
    aviso: Option<NivelAviso>,
    ignorar: bool,
    continuar: bool,
    categoria: Categoria,
    importante: bool,
    extraer: Vec<(String, Campo, Regex)>,
    limite: Option<(Campo, Regex)>,
}

pub struct MotorReglas {
    reglas: Vec<Regla>,
    /// Palabras (normalizadas) que mandan un evento del calendario a Postulaciones.
    calendario_postulaciones: Vec<String>,
}

impl MotorReglas {
    /// Lee y valida reglas.toml. Cualquier error indica qué regla falla.
    pub fn desde_toml(texto: &str) -> Resultado<MotorReglas> {
        let archivo: ArchivoReglas =
            toml::from_str(texto).map_err(|e| Error::Reglas(e.to_string()))?;
        let reglas = archivo
            .reglas
            .into_iter()
            .map(compilar)
            .collect::<Resultado<Vec<_>>>()?;
        let calendario_postulaciones = archivo
            .calendario
            .postulaciones
            .iter()
            .map(|p| normalizar(p))
            .collect();
        Ok(MotorReglas {
            reglas,
            calendario_postulaciones,
        })
    }

    /// ¿El título de un evento del calendario habla de una postulación?
    pub fn es_postulacion_en_calendario(&self, titulo: &str) -> bool {
        let titulo = normalizar(titulo);
        self.calendario_postulaciones
            .iter()
            .any(|p| contiene_palabra(&titulo, p))
    }

    /// Estado y plataforma de la primera regla con estado entre `ids` ("a,b,c" como se
    /// guarda en la base). Las reglas de ignorar no cuentan.
    pub fn efecto_de(&self, ids: &str) -> (Option<Estado>, Option<Plataforma>) {
        let reglas: Vec<&Regla> = ids
            .split(',')
            .filter_map(|id| self.reglas.iter().find(|r| r.id == id.trim() && !r.ignorar))
            .collect();
        let estado = reglas.iter().find_map(|r| r.estado);
        let plataforma = reglas.iter().find_map(|r| r.plataforma);
        (estado, plataforma)
    }

    /// Puesto y empresa que capturan del asunto las reglas `ids` (sin revisar sus condiciones).
    /// Sirve para correos guardados antes de que se guardara la captura.
    pub fn capturar_asunto(&self, ids: &str, asunto: &str) -> (Option<String>, Option<String>) {
        let fuente = simplificar(asunto);
        let (mut puesto, mut empresa) = (None, None);
        for id in ids.split(',') {
            let Some(r) = self.reglas.iter().find(|r| r.id == id.trim()) else {
                continue;
            };
            for (_, re) in r.capturas.iter().filter(|(c, _)| *c == Campo::Asunto) {
                if let Some(c) = re.captures(&fuente) {
                    let tomar = |n: &str| {
                        c.name(n)
                            .map(|m| normalizar(m.as_str()))
                            .filter(|s| !s.is_empty())
                    };
                    puesto = puesto.or_else(|| tomar("puesto"));
                    empresa = empresa.or_else(|| tomar("empresa"));
                }
            }
        }
        (puesto, empresa)
    }

    /// ¿Hace falta descargar el cuerpo para evaluar este correo?
    pub fn necesita_cuerpo(&self, remitente: &str, asunto: &str) -> bool {
        let (rem, asu) = (remitente.to_lowercase(), normalizar(asunto));
        self.reglas.iter().any(|r| {
            let usa_cuerpo = !r.cuerpo.is_empty()
                || r.capturas.iter().any(|(c, _)| *c == Campo::Cuerpo)
                || r.extraer.iter().any(|(_, c, _)| *c == Campo::Cuerpo)
                || r.limite.as_ref().is_some_and(|(c, _)| *c == Campo::Cuerpo);
            usa_cuerpo && r.cumple_encabezados(&rem, &asu)
        })
    }

    /// Reglas que coinciden, en orden. Si una regla de ignorar coincide, solo se devuelve esa.
    pub fn evaluar(&self, correo: &CorreoEntrante) -> Vec<Coincidencia> {
        let rem = correo.remitente.to_lowercase();
        let asu = normalizar(&correo.asunto);
        let cuerpo = correo.cuerpo.as_deref().map(normalizar).unwrap_or_default();
        let cumple = |r: &Regla| {
            r.cumple_encabezados(&rem, &asu)
                && (r.cuerpo.is_empty() || r.cuerpo.iter().any(|f| contiene_palabra(&cuerpo, f)))
        };

        if let Some(r) = self.reglas.iter().find(|r| r.ignorar && cumple(r)) {
            return vec![r.coincidencia(correo)];
        }
        let mut salida = Vec::new();
        for r in self.reglas.iter().filter(|r| !r.ignorar) {
            if cumple(r) {
                salida.push(r.coincidencia(correo));
                if !r.continuar {
                    break;
                }
            }
        }
        salida
    }
}

impl Regla {
    fn cumple_encabezados(&self, remitente: &str, asunto: &str) -> bool {
        (self.remitentes.is_empty()
            || self
                .remitentes
                .iter()
                .any(|r| remitente.contains(r.as_str())))
            && (self.asunto.is_empty() || self.asunto.iter().any(|f| contiene_palabra(asunto, f)))
    }

    fn coincidencia(&self, correo: &CorreoEntrante) -> Coincidencia {
        // Cada captura completa lo que las anteriores no encontraron.
        let (mut puesto, mut empresa) = (None, None);
        for (campo, re) in &self.capturas {
            let fuente = match campo {
                Campo::Asunto => simplificar(&correo.asunto),
                Campo::Cuerpo => correo
                    .cuerpo
                    .as_deref()
                    .map(simplificar_lineas)
                    .unwrap_or_default(),
            };
            if let Some(c) = re.captures(&fuente) {
                let tomar = |n: &str| {
                    c.name(n)
                        .map(|m| normalizar(m.as_str()))
                        .filter(|s| !s.is_empty())
                };
                puesto = puesto.or_else(|| tomar("puesto"));
                empresa = empresa.or_else(|| tomar("empresa"));
            }
        }
        let pendiente = self.pendiente.as_ref().map(|p| {
            p.replace("{asunto}", correo.asunto.trim())
                .replace("{puesto}", puesto.as_deref().unwrap_or(""))
                .replace("{empresa}", empresa.as_deref().unwrap_or(""))
        });
        let original = |campo: Campo| match campo {
            Campo::Asunto => correo.asunto.as_str(),
            Campo::Cuerpo => correo.cuerpo.as_deref().unwrap_or(""),
        };
        let datos = self
            .extraer
            .iter()
            .filter_map(|(etiqueta, campo, re)| {
                buscar_en_original(re, original(*campo), "valor").map(|valor| DatoExtraido {
                    etiqueta: etiqueta.clone(),
                    valor,
                })
            })
            .collect();
        let limite = self.limite.as_ref().and_then(|(campo, re)| {
            let texto = buscar_en_original(re, original(*campo), "fecha")?;
            leer_fecha(&texto, crate::tiempo::dia_de(correo.fecha))
        });
        Coincidencia {
            regla_id: self.id.clone(),
            ignorar: self.ignorar,
            plataforma: self.plataforma,
            estado: self.estado,
            aviso: self.aviso,
            pendiente,
            puesto,
            empresa,
            categoria: self.categoria,
            importante: self.importante,
            datos,
            limite,
        }
    }
}

/// "asunto" o "cuerpo"; cualquier otro texto es error.
fn campo_de(texto: &str) -> Option<Campo> {
    match texto {
        "asunto" => Some(Campo::Asunto),
        "cuerpo" => Some(Campo::Cuerpo),
        _ => None,
    }
}

/// Como `simplificar`, pero respetando los saltos de línea del cuerpo para que
/// un patrón pueda tomar "el resto de la línea".
fn simplificar_lineas(texto: &str) -> String {
    texto
        .lines()
        .map(simplificar)
        .collect::<Vec<_>>()
        .join("\n")
}

fn compilar(r: ReglaToml) -> Resultado<Regla> {
    let error = |detalle: String| Error::Reglas(format!("regla «{}»: {detalle}", r.id));

    if r.remitentes.is_empty() && r.asunto.is_empty() && r.cuerpo.is_empty() {
        return Err(error(
            "necesita al menos una condición (remitentes, asunto o cuerpo)".into(),
        ));
    }
    let estado = match &r.estado {
        Some(t) => {
            Some(Estado::desde_texto(t).ok_or_else(|| error(format!("estado desconocido «{t}»")))?)
        }
        None => None,
    };
    let aviso = match &r.aviso {
        Some(t) => Some(
            NivelAviso::desde_texto(t)
                .ok_or_else(|| error(format!("aviso debe ser normal o urgente, no «{t}»")))?,
        ),
        None => None,
    };
    let categoria = match &r.categoria {
        Some(t) => Categoria::desde_texto(t)
            .filter(|c| *c != Categoria::Postulacion)
            .ok_or_else(|| {
                error(format!(
                    "categoría desconocida «{t}» (usa pago, paquete, cita o seguridad)"
                ))
            })?,
        None => Categoria::Postulacion,
    };
    if estado.is_some() && categoria != Categoria::Postulacion {
        return Err(error("estado solo en reglas de postulaciones".into()));
    }
    let patron = |c: &CapturaToml, que: &str| -> Resultado<(Campo, Regex)> {
        let campo = campo_de(&c.campo).ok_or_else(|| {
            error(format!(
                "campo de {que} «{}» (usa asunto o cuerpo)",
                c.campo
            ))
        })?;
        let re = Regex::new(&c.patron).map_err(|e| error(format!("patrón inválido: {e}")))?;
        Ok((campo, re))
    };
    let mut capturas = Vec::new();
    for c in r.capturar.lista() {
        capturas.push(patron(&c, "captura")?);
    }
    let mut extraer = Vec::new();
    for x in r.extraer {
        let (campo, re) = patron(
            &CapturaToml {
                campo: x.campo,
                patron: x.patron,
            },
            "extraer",
        )?;
        if !re.capture_names().any(|n| n == Some("valor")) {
            return Err(error(format!(
                "extraer «{}» necesita el grupo (?P<valor>…)",
                x.etiqueta
            )));
        }
        extraer.push((x.etiqueta, campo, re));
    }
    let limite = match &r.limite {
        Some(l) => {
            let (campo, re) = patron(l, "límite")?;
            if !re.capture_names().any(|n| n == Some("fecha")) {
                return Err(error("límite necesita el grupo (?P<fecha>…)".into()));
            }
            Some((campo, re))
        }
        None => None,
    };
    Ok(Regla {
        remitentes: r.remitentes.iter().map(|s| s.to_lowercase()).collect(),
        asunto: r.asunto.iter().map(|s| normalizar(s)).collect(),
        cuerpo: r.cuerpo.iter().map(|s| normalizar(s)).collect(),
        plataforma: r.plataforma.as_deref().map(Plataforma::desde_texto),
        capturas,
        estado,
        aviso,
        pendiente: r.pendiente,
        ignorar: r.ignorar,
        continuar: r.continuar,
        categoria,
        importante: r.importante,
        extraer,
        limite,
        id: r.id,
    })
}
