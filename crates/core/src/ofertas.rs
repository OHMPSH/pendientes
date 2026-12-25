//! Modo «Tengo trabajo»: de los correos de empleo solo interesan las ofertas que pagan
//! más que el sueldo actual o que son de una empresa reconocida.

use std::sync::LazyLock;

use regex::Regex;

use crate::correo::CorreoEntrante;
use crate::db::{Db, OfertaGuardada};
use crate::error::Resultado;
use crate::texto::{contiene_palabra, normalizar, remitente_corto};

const MODO: &str = "con_trabajo";
const SUELDO: &str = "sueldo_minimo";
const EMPRESAS: &str = "empresas_reconocidas";
/// Ya se repasaron las alertas de los días anteriores a activar el modo.
const REPASADO: &str = "ofertas_repasadas";

/// Lista inicial; se cambia en Ajustes.
pub const EMPRESAS_INICIALES: &str = "ABB, Accenture, Aeroméxico, Airbus, Amazon, AMD, América Móvil, Apple, AT&T, Audi, AWS, Banamex, Banco Azteca, Banorte, BBVA, Bimbo, BMW, Boeing, Bosch, Capgemini, Cemex, CFE, Cisco, Citi, Coca-Cola, Cognizant, Continental, Dell, Deloitte, DHL, DiDi, DXC, Emerson, Ericsson, EY, FedEx, Femsa, Ford, Fortinet, General Electric, General Motors, Google, HCLTech, Heineken, Hitachi, Honda, Honeywell, HP, HPE, HSBC, Huawei, IBM, Inbursa, Infosys, Intel, Izzi, Juniper, KIO Networks, KPMG, Kyndryl, LG, Liverpool, Megacable, Mercado Libre, Mercedes-Benz, Meta, Microsoft, Modelo, Movistar, Nestlé, Nissan, Nokia, NTT Data, Nu, NVIDIA, NXP, Oracle, Oxxo, Palo Alto Networks, Pemex, PepsiCo, P&G, PwC, Qualcomm, Rappi, Rockwell Automation, Safran, Samsung, Santander, Schneider Electric, Scotiabank, Siemens, Softtek, Sony, Stellantis, TCS, Telcel, Telefónica, Televisa, Telmex, Tesla, Texas Instruments, Thales, Totalplay, Toyota, Uber, Unilever, UPS, Volaris, Volkswagen, Volvo, Walmart";

/// Quién manda alertas de empleo.
const REMITENTES: [&str; 5] = [
    "indeed.com",
    "jobalerts-noreply@linkedin.com",
    "jobs-noreply@linkedin.com",
    "occ",
    "computrabajo",
];
/// Asuntos de alguien que escribe directo con una oferta.
const ASUNTOS: [&str; 6] = [
    "vacante",
    "oferta de empleo",
    "oferta de trabajo",
    "oferta laboral",
    "oportunidad laboral",
    "oportunidad de trabajo",
];
/// Palabras que no distinguen a una empresa: «Grupo Financiero Banorte» es Banorte.
const GENERICAS: [&str; 20] = [
    "grupo",
    "financiero",
    "mexico",
    "mexicana",
    "de",
    "sa",
    "s",
    "a",
    "c",
    "cv",
    "v",
    "the",
    "inc",
    "corp",
    "corporation",
    "company",
    "ltd",
    "llc",
    "group",
    "latam",
];
/// Un renglón de sueldo es corto; uno largo es la descripción del puesto.
const RENGLON: usize = 120;
/// Más que esto al mes (en centavos) no es un sueldo, es otra cifra del correo.
const TOPE: i64 = 50_000_000;

static MONTO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(us\s?)?\$\s?(\d[\d.,]*)\s*(mil\b|k\b)?").unwrap());

/// Una vacante leída de un correo.
#[derive(Debug, Clone, PartialEq)]
pub struct Oferta {
    pub puesto: String,
    pub empresa: String,
    /// Como viene en el correo; vacío si no lo dice.
    pub sueldo: String,
    /// Lo más que ofrece al mes, en centavos.
    pub mensual: Option<i64>,
}

/// Lo que se elige en Ajustes.
#[derive(Debug, Clone, PartialEq)]
pub struct Preferencias {
    pub con_trabajo: bool,
    /// Centavos al mes; None usa el salario del Presupuesto.
    pub sueldo_minimo: Option<i64>,
    pub empresas: String,
}

pub fn preferencias(db: &Db) -> Resultado<Preferencias> {
    Ok(Preferencias {
        con_trabajo: con_trabajo(db)?,
        sueldo_minimo: db.ajuste(SUELDO)?.and_then(|s| s.parse().ok()),
        empresas: db
            .ajuste(EMPRESAS)?
            .unwrap_or_else(|| EMPRESAS_INICIALES.into()),
    })
}

pub fn guardar_preferencias(db: &Db, p: &Preferencias) -> Resultado<()> {
    // Al volver a activar el modo se repasan otra vez los últimos días.
    if !p.con_trabajo {
        db.fijar_ajuste(REPASADO, "0")?;
    }
    db.fijar_ajuste(MODO, if p.con_trabajo { "1" } else { "0" })?;
    let sueldo = p.sueldo_minimo.filter(|s| *s > 0);
    db.fijar_ajuste(SUELDO, &sueldo.map(|s| s.to_string()).unwrap_or_default())?;
    db.fijar_ajuste(EMPRESAS, p.empresas.trim())
}

pub fn con_trabajo(db: &Db) -> Resultado<bool> {
    Ok(db.ajuste(MODO)?.as_deref() == Some("1"))
}

pub fn falta_repasar(db: &Db) -> Resultado<bool> {
    Ok(db.ajuste(REPASADO)?.as_deref() != Some("1"))
}

pub fn marcar_repasado(db: &Db) -> Resultado<()> {
    db.fijar_ajuste(REPASADO, "1")
}

/// El salario del Presupuesto, en centavos al mes (0 si no se ha escrito).
pub fn sueldo_actual(db: &Db) -> Resultado<i64> {
    let (salario, cada) = db.salario()?;
    Ok(al_mes(salario, &cada))
}

/// Qué hace que una oferta interese.
#[derive(Debug, Clone)]
pub struct Criterio {
    /// Centavos al mes; None si no se sabe cuánto gana.
    sueldo: Option<i64>,
    empresas: Vec<String>,
}

impl Criterio {
    pub fn nuevo(sueldo: Option<i64>, empresas: &str) -> Criterio {
        Criterio {
            sueldo: sueldo.filter(|s| *s > 0),
            empresas: empresas
                .split([',', '\n'])
                .map(nombre_propio)
                .filter(|e| !e.is_empty())
                .collect(),
        }
    }

    /// El de los Ajustes, o `None` en el modo «Busco trabajo».
    pub fn leer(db: &Db) -> Resultado<Option<Criterio>> {
        let p = preferencias(db)?;
        if !p.con_trabajo {
            return Ok(None);
        }
        let sueldo = match p.sueldo_minimo {
            Some(s) => s,
            None => sueldo_actual(db)?,
        };
        Ok(Some(Criterio::nuevo(Some(sueldo), &p.empresas)))
    }

    pub fn es_reconocida(&self, empresa: &str) -> bool {
        empresa
            .split(['(', ')'])
            .map(nombre_propio)
            .any(|n| !n.is_empty() && self.empresas.contains(&n))
    }

    pub fn paga_mas(&self, o: &Oferta) -> bool {
        matches!((o.mensual, self.sueldo), (Some(m), Some(s)) if m > s)
    }

    /// Las ofertas del cuerpo que interesan, sin repetir.
    pub fn elegir(&self, cuerpo: &str) -> Vec<Oferta> {
        let mut salida: Vec<Oferta> = Vec::new();
        for o in self.leer_ofertas(cuerpo) {
            let repetida = salida.iter().any(|x| x.clave() == o.clave());
            if !repetida && (self.paga_mas(&o) || self.es_reconocida(&o.empresa)) {
                salida.push(o);
            }
        }
        salida
    }

    /// Las ofertas de un correo que interesan, listas para guardarse.
    pub fn buscar(&self, correo: &CorreoEntrante) -> Vec<OfertaGuardada> {
        let cuerpo = correo.cuerpo.as_deref().unwrap_or_default();
        let lista = if es_bolsa_de_trabajo(&correo.remitente) {
            self.elegir(cuerpo)
        } else if puede_traer_ofertas(correo) && self.cuerpo_paga_mas(cuerpo) {
            // Alguien escribió directo: el correo entero es la oferta.
            vec![Oferta {
                puesto: correo.asunto.trim().into(),
                empresa: remitente_corto(&correo.remitente),
                sueldo: String::new(),
                mensual: None,
            }]
        } else {
            Vec::new()
        };
        lista
            .into_iter()
            .map(|o| {
                let puesto = if o.puesto.is_empty() {
                    correo.asunto.trim().to_string()
                } else {
                    o.puesto.clone()
                };
                OfertaGuardada {
                    etiqueta: o.empresa.clone(),
                    valor: if o.sueldo.is_empty() {
                        puesto.clone()
                    } else {
                        format!("{puesto}, {}", o.sueldo)
                    },
                    clave: o.clave(),
                    paga_mas: self.paga_mas(&o) || !es_bolsa_de_trabajo(&correo.remitente),
                    reconocida: self.es_reconocida(&o.empresa),
                    puesto,
                    empresa: o.empresa,
                    sueldo: o.sueldo,
                }
            })
            .collect()
    }

    /// ¿El cuerpo de un correo directo ofrece más de lo que gana?
    pub fn cuerpo_paga_mas(&self, cuerpo: &str) -> bool {
        renglones(cuerpo).iter().any(|r| {
            sueldo_mensual(r).is_some_and(|m| self.sueldo.is_some_and(|actual| m > actual))
        })
    }

    /// Las alertas ponen cada vacante en renglones seguidos: puesto, «Empresa - lugar» (o
    /// empresa y lugar aparte) y, si lo dicen, el sueldo.
    fn leer_ofertas(&self, cuerpo: &str) -> Vec<Oferta> {
        let r = renglones(cuerpo);
        let en = |i: Option<usize>| i.and_then(|i| r.get(i)).copied().unwrap_or_default();
        let mut salida = Vec::new();
        for (i, linea) in r.iter().enumerate() {
            if let Some(m) = sueldo_mensual(linea) {
                let (puesto, empresa) = match partir_empresa(en(i.checked_sub(1))) {
                    Some(e) => (en(i.checked_sub(2)), e),
                    None => (en(i.checked_sub(3)), en(i.checked_sub(2))),
                };
                salida.push(Oferta {
                    puesto: puesto.into(),
                    empresa: empresa.into(),
                    sueldo: linea.to_string(),
                    mensual: Some(m),
                });
                continue;
            }
            let empresa = partir_empresa(linea).unwrap_or(linea);
            if !self.es_reconocida(empresa) {
                continue;
            }
            // Con sueldo, la vacante ya sale por su renglón de sueldo.
            let con_sueldo = (1..=2).any(|n| {
                r.get(i + n).is_some_and(|x| {
                    sueldo_mensual(x).is_some() && (n == 1 || partir_empresa(r[i + 1]).is_none())
                })
            });
            if !con_sueldo {
                salida.push(Oferta {
                    puesto: en(i.checked_sub(1)).into(),
                    empresa: empresa.into(),
                    sueldo: String::new(),
                    mensual: None,
                });
            }
        }
        salida
    }
}

impl Oferta {
    /// Para reconocer la misma vacante en otra alerta.
    pub fn clave(&self) -> String {
        format!("{}|{}", normalizar(&self.puesto), normalizar(&self.empresa))
    }
}

/// ¿Es de una bolsa de trabajo?
pub fn es_bolsa_de_trabajo(remitente: &str) -> bool {
    let de = remitente.to_lowercase();
    REMITENTES.iter().any(|r| match *r {
        "occ" => de.contains("@occ.com.mx") || de.contains("occmundial"),
        r => de.contains(r),
    })
}

/// ¿Puede traer ofertas? Decide si vale la pena descargar el cuerpo.
pub fn puede_traer_ofertas(correo: &CorreoEntrante) -> bool {
    let asunto = normalizar(&correo.asunto);
    es_bolsa_de_trabajo(&correo.remitente) || ASUNTOS.iter().any(|a| contiene_palabra(&asunto, a))
}

/// Un monto por semana o quincena, llevado al mes.
fn al_mes(monto: i64, cada: &str) -> i64 {
    match cada {
        "semana" => monto * 52 / 12,
        "quincena" => monto * 2,
        _ => monto,
    }
}

fn nombre_propio(empresa: &str) -> String {
    normalizar(empresa)
        .split(' ')
        .filter(|p| !GENERICAS.contains(p))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Renglones con texto, sin direcciones ni la lista de enlaces que agrega el lector de correo.
fn renglones(cuerpo: &str) -> Vec<&str> {
    cuerpo
        .lines()
        .map(str::trim)
        .take_while(|l| *l != "[enlaces]")
        .filter(|l| !l.is_empty() && !l.contains("http"))
        .collect()
}

/// «Empresa - Ciudad» o «Empresa · Ciudad» → «Empresa».
fn partir_empresa(linea: &str) -> Option<&str> {
    linea
        .rsplit_once(" - ")
        .or_else(|| linea.split_once(" · "))
        .map(|(e, _)| e.trim())
}

/// Lo más que ofrece el renglón al mes, en centavos. No cuenta lo que va por hora (no se
/// sabe cuántas horas son) ni en dólares.
fn sueldo_mensual(linea: &str) -> Option<i64> {
    if !linea.contains('$') || linea.chars().count() > RENGLON {
        return None;
    }
    let n = normalizar(linea);
    let dice = |palabras: &[&str]| palabras.iter().any(|p| contiene_palabra(&n, p));
    let dolares = MONTO.captures_iter(linea).any(|c| c.get(1).is_some());
    if dolares || dice(&["hora", "usd", "dolar"]) {
        return None;
    }
    let monto = MONTO
        .captures_iter(linea)
        .filter_map(|c| {
            let v = leer_monto(&c[2])?;
            Some(if c.get(3).is_some() { v * 1000 } else { v })
        })
        .max()?;
    // Lo que queda sin los montos: si no dice cada cuánto, solo se cree si no hay más texto.
    let resto = normalizar(&MONTO.replace_all(linea, " "));
    let mensual = if dice(&["dia", "diario"]) {
        monto * 30
    } else if dice(&["semana"]) {
        al_mes(monto, "semana")
    } else if dice(&["quincena"]) {
        al_mes(monto, "quincena")
    } else if dice(&["ano", "anual"]) {
        monto / 12
    } else if dice(&["mes", "mensual", "sueldo", "salario"])
        || resto.split_whitespace().all(|p| {
            [
                "a", "mxn", "mx", "pesos", "neto", "netos", "bruto", "brutos",
            ]
            .contains(&p)
        })
    {
        monto
    } else {
        return None;
    };
    (mensual <= TOPE).then_some(mensual)
}

/// "35,000", "35,000.50" o "35.000" → centavos.
fn leer_monto(texto: &str) -> Option<i64> {
    let t = texto.trim_end_matches(['.', ',']);
    let decimales = t
        .rfind(['.', ','])
        .filter(|i| t.len() - i - 1 <= 2)
        .map(|i| (&t[..i], &t[i + 1..]));
    let (entero, cent) = decimales.unwrap_or((t, ""));
    let entero: i64 = entero.replace([',', '.'], "").parse().ok()?;
    let cent: i64 = format!("{cent:0<2}").parse().ok()?;
    entero.checked_mul(100)?.checked_add(cent)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const INDEED: &str = "Alerta de empleo de Indeed\n\nVe los resultados: https://ejemplo.mx/jobs\n\n\
        ANALISTA DE PROYECTOS\nGrupo Financiero Banorte - Ciudad de México, CDMX\nLicenciatura concluida.\nhace 2 días\nhttps://ejemplo.mx/1\n\n\
        Analista de Datos\nTienda Ejemplo - Ciudad de México, CDMX\n$35,000 a $50,000 por mes\nPostúlate rápidamente\nhttps://ejemplo.mx/2\n\n\
        Analista de procesos\nLogística Ejemplo - Coyoacán, CDMX\n$15,000 por mes\nManejo de Microsoft Excel y Cisco\nhttps://ejemplo.mx/3\n\n[enlaces]\nhttps://ejemplo.mx/4";

    fn criterio() -> Criterio {
        Criterio::nuevo(Some(2_000_000), EMPRESAS_INICIALES)
    }

    fn elegidas(cuerpo: &str) -> Vec<(String, String, Option<i64>)> {
        criterio()
            .elegir(cuerpo)
            .into_iter()
            .map(|o| (o.puesto, o.empresa, o.mensual))
            .collect()
    }

    #[test]
    fn indeed_deja_la_reconocida_y_la_que_paga_mas() {
        assert_eq!(
            elegidas(INDEED),
            [
                (
                    "ANALISTA DE PROYECTOS".into(),
                    "Grupo Financiero Banorte".into(),
                    None
                ),
                (
                    "Analista de Datos".into(),
                    "Tienda Ejemplo".into(),
                    Some(5_000_000)
                ),
            ]
        );
    }

    #[test]
    fn linkedin_pone_empresa_y_lugar_en_renglones_aparte() {
        let cuerpo = "Hola:\nFortinet está contratando para un puesto de Systems Engineer.\nSystems Engineer\nFortinet\nCiudad de México\n\nVer: https://ejemplo.mx\n-----\nNetwork Engineer\nEmpresa Ejemplo\nMéxico\n$40,000-$45,000/mes\nVer: https://ejemplo.mx";
        assert_eq!(
            elegidas(cuerpo),
            [
                ("Systems Engineer".into(), "Fortinet".into(), None),
                (
                    "Network Engineer".into(),
                    "Empresa Ejemplo".into(),
                    Some(4_500_000)
                ),
            ]
        );
    }

    #[test]
    fn occ_no_dice_cada_cuanto() {
        let cuerpo = "Especialista de seguridad\nBanorte · Ciudad de México\n$74,000 - $84,000\nSoporte\nOtra SC · Puebla\n$18,000 - $19,000";
        assert_eq!(
            elegidas(cuerpo),
            [(
                "Especialista de seguridad".into(),
                "Banorte".into(),
                Some(8_400_000)
            )]
        );
    }

    #[test]
    fn la_misma_vacante_sale_una_vez() {
        let cuerpo = "Ingeniero\nCisco\nMéxico\nIngeniero\nCisco\nMéxico";
        assert_eq!(elegidas(cuerpo).len(), 1);
    }

    #[test]
    fn sueldos_segun_cada_cuanto() {
        for (texto, pesos) in [
            ("$20,000 por mes", Some(20_000)),
            ("Sueldo: $20,000.00 a $25,000.00", Some(25_000)),
            ("$12,000 quincenales", Some(24_000)),
            ("$3,000 por semana", Some(13_000)),
            ("$600 diarios", Some(18_000)),
            ("$360,000 anual", Some(30_000)),
            ("$25.000 mensuales", Some(25_000)),
            ("$25 mil al mes", Some(25_000)),
            ("$247.00 a $247.49 por hora", None),
            ("1,5 mil US$-2,5 mil US$/mes", None),
            ("$2,000 USD al mes", None),
            ("Manejo de cartera de $900,000 con clientes", None),
            ("Ventas de $900,000 al mes", None),
        ] {
            assert_eq!(sueldo_mensual(texto), pesos.map(|p| p * 100), "{texto}");
        }
    }

    #[test]
    fn empresa_reconocida_por_nombre_completo() {
        let c = criterio();
        for si in [
            "BBVA México",
            "Luxoft (DXC)",
            "NTT DATA",
            "at&t",
            "Grupo Modelo",
        ] {
            assert!(c.es_reconocida(si), "{si}");
        }
        for no in ["Ingeniero Cisco", "Grupo de México", "", "Metalúrgica"] {
            assert!(!c.es_reconocida(no), "{no}");
        }
    }

    #[test]
    fn sin_sueldo_solo_cuentan_las_empresas() {
        let c = Criterio::nuevo(Some(0), "Banorte");
        let o = c.elegir(INDEED);
        assert_eq!(o.len(), 1);
        assert_eq!(o[0].empresa, "Grupo Financiero Banorte");
    }

    #[test]
    fn criterio_usa_el_salario_del_presupuesto_o_el_de_ajustes() {
        let db = Db::en_memoria().unwrap();
        assert!(Criterio::leer(&db).unwrap().is_none());
        db.guardar_salario(1_000_000, "quincena").unwrap();
        let mut p = preferencias(&db).unwrap();
        p.con_trabajo = true;
        guardar_preferencias(&db, &p).unwrap();
        assert_eq!(
            Criterio::leer(&db).unwrap().unwrap().sueldo,
            Some(2_000_000)
        );
        p.sueldo_minimo = Some(3_000_000);
        guardar_preferencias(&db, &p).unwrap();
        assert_eq!(preferencias(&db).unwrap(), p);
        assert_eq!(
            Criterio::leer(&db).unwrap().unwrap().sueldo,
            Some(3_000_000)
        );
    }
}
