//! Busca a qué vacante del Excel se refiere un correo. Ante la duda, no elige.

use crate::db::Vacante;
use crate::modelo::Plataforma;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emparejamiento {
    /// Exactamente una vacante coincide.
    Unica(i64),
    /// Varias podrían ser: no se toca nada y se marca para revisar.
    Ambigua,
    /// Ninguna coincide.
    Ninguna,
}

/// Mínimo de caracteres para aceptar que un puesto contenga al otro.
const MIN_PARCIAL: usize = 8;

/// `puesto` y `empresa` ya vienen normalizados (así los entrega el motor de reglas).
/// Solo se consideran vacantes que siguen en el Excel.
pub fn emparejar(
    vacantes: &[Vacante],
    plataforma: Option<Plataforma>,
    puesto: Option<&str>,
    empresa: Option<&str>,
) -> Emparejamiento {
    if puesto.is_none() && empresa.is_none() {
        return Emparejamiento::Ninguna;
    }
    let misma_plataforma = |v: &&Vacante| {
        v.fila_excel.is_some()
            && plataforma.is_none_or(|p| {
                p == Plataforma::Otra || Plataforma::desde_texto(&v.plataforma) == p
            })
    };
    let parecidos = |a: &str, b: &str| {
        a == b || (a.len().min(b.len()) >= MIN_PARCIAL && (a.contains(b) || b.contains(a)))
    };

    let mut candidatas: Vec<&Vacante> = vacantes.iter().filter(misma_plataforma).collect();
    if let Some(p) = puesto {
        candidatas.retain(|v| parecidos(&v.puesto_norm, p));
        // Si hay coincidencias exactas, las parciales sobran.
        if candidatas.iter().any(|v| v.puesto_norm == p) {
            candidatas.retain(|v| v.puesto_norm == p);
        }
    }
    if let Some(e) = empresa {
        let con_empresa: Vec<&Vacante> = candidatas
            .iter()
            .copied()
            .filter(|v| {
                !v.empresa_norm.is_empty()
                    && (v.empresa_norm.contains(e) || e.contains(&v.empresa_norm))
            })
            .collect();
        if con_empresa.is_empty() && puesto.is_some() && !candidatas.is_empty() {
            // El puesto coincide pero la empresa no: mejor no adivinar.
            return Emparejamiento::Ambigua;
        }
        candidatas = con_empresa;
    }
    match candidatas.as_slice() {
        [] => Emparejamiento::Ninguna,
        [una] => Emparejamiento::Unica(una.id),
        _ => Emparejamiento::Ambigua,
    }
}

/// Vacantes del Excel que se parecen a lo capturado, para sugerir al revisar a mano.
/// Primero las de puesto exacto, luego las que contienen el puesto o comparten la empresa.
pub fn sugerencias<'a>(
    vacantes: &'a [Vacante],
    plataforma: Option<Plataforma>,
    puesto: &str,
    empresa: &str,
    max: usize,
) -> Vec<&'a Vacante> {
    let puntos = |v: &Vacante| {
        let mut p = 0;
        if !puesto.is_empty() {
            if v.puesto_norm == puesto {
                p += 4;
            } else if v.puesto_norm.len().min(puesto.len()) >= 4
                && (v.puesto_norm.contains(puesto) || puesto.contains(&v.puesto_norm))
            {
                p += 2;
            }
        }
        if !empresa.is_empty()
            && !v.empresa_norm.is_empty()
            && (v.empresa_norm.contains(empresa) || empresa.contains(&v.empresa_norm))
        {
            p += 3;
        }
        p
    };
    let mut lista: Vec<(u8, &Vacante)> = vacantes
        .iter()
        .filter(|v| {
            v.fila_excel.is_some()
                && plataforma.is_none_or(|p| {
                    p == Plataforma::Otra || Plataforma::desde_texto(&v.plataforma) == p
                })
        })
        .map(|v| (puntos(v), v))
        .filter(|(p, _)| *p > 0)
        .collect();
    // Más puntos primero; a igualdad, las activas antes que las cerradas.
    lista.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.activa.cmp(&a.1.activa)));
    lista.into_iter().take(max).map(|(_, v)| v).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn v(id: i64, plataforma: &str, puesto: &str, empresa: &str) -> Vacante {
        Vacante {
            id,
            plataforma: plataforma.into(),
            puesto: puesto.into(),
            empresa: empresa.into(),
            puesto_norm: crate::texto::normalizar(puesto),
            empresa_norm: crate::texto::normalizar(empresa),
            estado: "Postulado".into(),
            activa: true,
            fila_excel: Some(id as u32 + 1),
            notas: String::new(),
            sueldo: String::new(),
            actualizado_en: String::new(),
        }
    }

    fn lista() -> Vec<Vacante> {
        vec![
            v(1, "Computrabajo", "Operador de monitoreo", "PRISMA"),
            v(
                2,
                "Computrabajo",
                "Operador de monitoreo nocturno",
                "Otra SA",
            ),
            v(3, "Computrabajo", "Soporte", "Acme"),
            v(4, "Computrabajo", "Soporte", "Acme"),
            v(5, "LinkedIn", "Ingeniero RF", "Acme Data México"),
            v(6, "OCC", "Operador de monitoreo", "PRISMA"),
        ]
    }

    const CT: Option<Plataforma> = Some(Plataforma::Computrabajo);

    #[test]
    fn exacta_gana_a_parcial() {
        assert_eq!(
            emparejar(&lista(), CT, Some("operador de monitoreo"), None),
            Emparejamiento::Unica(1)
        );
    }

    #[test]
    fn parcial_unica() {
        assert_eq!(
            emparejar(&lista(), CT, Some("monitoreo nocturno"), None),
            Emparejamiento::Unica(2)
        );
    }

    #[test]
    fn puesto_duplicado_es_ambiguo() {
        assert_eq!(
            emparejar(&lista(), CT, Some("soporte"), Some("acme")),
            Emparejamiento::Ambigua
        );
    }

    #[test]
    fn empresa_distinta_es_ambigua() {
        assert_eq!(
            emparejar(&lista(), CT, Some("operador de monitoreo"), Some("pemex")),
            Emparejamiento::Ambigua
        );
    }

    #[test]
    fn solo_empresa_en_linkedin() {
        let li = Some(Plataforma::LinkedIn);
        assert_eq!(
            emparejar(&lista(), li, None, Some("acme data")),
            Emparejamiento::Unica(5)
        );
    }

    #[test]
    fn sin_datos_o_sin_candidatos() {
        assert_eq!(emparejar(&lista(), CT, None, None), Emparejamiento::Ninguna);
        assert_eq!(
            emparejar(&lista(), CT, Some("astronauta"), None),
            Emparejamiento::Ninguna
        );
    }

    #[test]
    fn ignora_vacantes_que_ya_no_estan_en_el_excel() {
        let mut l = lista();
        l[0].fila_excel = None;
        // Sin la fila 1 solo queda la parcial (la 2).
        assert_eq!(
            emparejar(&l, CT, Some("operador de monitoreo"), None),
            Emparejamiento::Unica(2)
        );
    }
}
