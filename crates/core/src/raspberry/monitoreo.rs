//! Lo que la Raspberry anota de sí misma en `~/monitoreo` (cada 5 minutos) y su reporte de las
//! 8:50. Solo se lee, con una orden por SSH: aquí no se guarda ni se cambia nada.

use serde::Serialize;

use super::Raspberry;
use crate::error::Resultado;

/// Un día de muestras.
const MUESTRAS: usize = 288;
const EVENTOS: usize = 150;
const CORTE_FALLAS: &str = "=== fallas";
const CORTE_EVENTOS: &str = "=== eventos";
const CORTE_REPORTE: &str = "=== reporte";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Muestra {
    /// "2026-12-25T23:30:04", hora de la Raspberry.
    pub hora: String,
    pub temperatura: f64,
    /// Vacío en la primera muestra después de encender.
    pub procesador: Option<f64>,
    pub memoria: f64,
    pub ventilador: Option<f64>,
    pub encendida_horas: f64,
    pub disco_libre: f64,
    /// `vcgencmd get_throttled`: "0x0" es sin avisos de calor ni voltaje.
    pub avisos: String,
    pub tele_abierta: bool,
    pub fallas: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Evento {
    pub hora: String,
    pub texto: String,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Monitoreo {
    /// Hora de la Raspberry al contestar.
    pub ahora: String,
    /// De la más vieja a la más nueva; vacío si no ha registrado nada.
    pub muestras: Vec<Muestra>,
    pub eventos: Vec<Evento>,
    /// Última vez que revisó sus servicios.
    pub revisado: Option<String>,
    /// El último reporte escrito, en Markdown.
    pub reporte: Option<String>,
}

fn con_t(hora: &str) -> String {
    hora.replacen(' ', "T", 1)
}

/// Las columnas se buscan por nombre. Una fila a medio escribir se salta.
fn muestra(columnas: &[&str], linea: &str) -> Option<Muestra> {
    let valores: Vec<&str> = linea.split(',').collect();
    if valores.len() != columnas.len() {
        return None;
    }
    let de = |nombre: &str| {
        columnas
            .iter()
            .position(|c| *c == nombre)
            .map(|i| valores[i])
    };
    let numero = |nombre: &str| de(nombre)?.parse::<f64>().ok();
    Some(Muestra {
        hora: con_t(de("hora")?),
        temperatura: numero("temp_c")?,
        procesador: numero("cpu_pct"),
        memoria: numero("ram_mb")?,
        ventilador: numero("ventilador_rpm"),
        encendida_horas: numero("encendida_h")?,
        disco_libre: numero("disco_libre_mb")?,
        avisos: de("avisos")?.to_string(),
        tele_abierta: de("tele_abierta") == Some("si"),
        fallas: de("fallas_servicios")?.parse().ok()?,
    })
}

pub fn interpretar(texto: &str) -> Monitoreo {
    let texto = texto.replace('\r', "");
    let (resto, reporte) = texto
        .split_once(&format!("{CORTE_REPORTE}\n"))
        .unwrap_or((&texto, ""));
    let (datos, eventos) = resto
        .split_once(&format!("{CORTE_EVENTOS}\n"))
        .unwrap_or((resto, ""));
    let (datos, fallas) = datos
        .split_once(&format!("{CORTE_FALLAS}\n"))
        .unwrap_or((datos, ""));
    let mut lineas = datos.lines();
    let ahora = con_t(lineas.next().unwrap_or_default());
    let columnas: Vec<&str> = lineas.next().unwrap_or_default().split(',').collect();
    Monitoreo {
        ahora,
        muestras: lineas.filter_map(|l| muestra(&columnas, l)).collect(),
        eventos: eventos
            .lines()
            .filter_map(|l| l.split_once("  "))
            .map(|(hora, texto)| Evento {
                hora: con_t(hora),
                texto: texto.to_string(),
            })
            .collect(),
        revisado: serde_json::from_str::<serde_json::Value>(fallas)
            .ok()
            .and_then(|v| v["revisado"].as_str().map(con_t)),
        reporte: Some(reporte.trim().to_string()).filter(|r| !r.is_empty()),
    }
}

impl Raspberry {
    pub fn monitoreo(&self) -> Resultado<Monitoreo> {
        let orden = format!(
            "date '+%Y-%m-%d %H:%M:%S'; cd ~/monitoreo 2>/dev/null && {{ head -n 1 muestras.csv; \
             tail -n +2 muestras.csv | tail -n {MUESTRAS}; \
             echo '{CORTE_FALLAS}'; cat fallas.json; echo; echo '{CORTE_EVENTOS}'; \
             tail -n {EVENTOS} eventos.log; echo '{CORTE_REPORTE}'; cat reporte.md; }} 2>/dev/null; true"
        );
        let salida = self.ssh(&orden, Vec::new())?;
        Ok(interpretar(&String::from_utf8_lossy(&salida)))
    }
}

#[cfg(test)]
mod pruebas {
    use super::interpretar;

    const COLUMNAS: &str = "hora,encendida_h,temp_c,cpu_pct,carga_5min,ram_mb,swap_mb,ventilador_rpm,avisos,disco_libre_mb,tele_abierta,television,chromium,fallas_servicios";

    #[test]
    fn lee_muestras_eventos_y_reporte() {
        let t = format!(
            "2026-12-26 08:51:00\n{COLUMNAS}\n\
             2026-12-26 08:40:04,4.75,55.1,,0.00,650,0,3237,0x0,40700,si,apagada,0,0\n\
             2026-12-26 08:45:04,4.83,56.2,1.5,0.00,660,0,,0x4,40700,no,apagada,0,2\n\
             2026-12-26 08:50:0\n\
             === fallas\n{{\"version\":1,\"revisado\":\"2026-12-26T08:45:04\",\"fallas\":[]}}\n\n\
             === eventos\n2026-12-26 08:30:01  Pendientes: Resumen listo.\nmal\n\
             === reporte\n# Reporte\n\n## Problemas\n- Ninguno\n"
        );
        let m = interpretar(&t);
        assert_eq!(m.ahora, "2026-12-26T08:51:00");
        assert_eq!(m.muestras.len(), 2);
        assert_eq!(m.muestras[0].procesador, None);
        assert!(m.muestras[0].tele_abierta);
        assert_eq!(m.muestras[1].hora, "2026-12-26T08:45:04");
        assert_eq!(m.muestras[1].temperatura, 56.2);
        assert_eq!(m.muestras[1].ventilador, None);
        assert_eq!(
            (m.muestras[1].fallas, m.muestras[1].avisos.as_str()),
            (2, "0x4")
        );
        assert_eq!(m.revisado.as_deref(), Some("2026-12-26T08:45:04"));
        assert_eq!(m.eventos.len(), 1);
        assert_eq!(m.eventos[0].texto, "Pendientes: Resumen listo.");
        assert!(m.reporte.unwrap().ends_with("- Ninguno"));
    }

    #[test]
    fn sin_reporte_o_sin_registro() {
        let m = interpretar(&format!(
            "2026-12-26 02:00:00\n{COLUMNAS}\n=== eventos\n=== reporte\n"
        ));
        assert!(m.muestras.is_empty() && m.reporte.is_none());
        let m = interpretar("2026-12-26 02:00:00\n");
        assert_eq!(m.ahora, "2026-12-26T02:00:00");
        assert!(m.muestras.is_empty() && m.eventos.is_empty() && m.reporte.is_none());
    }
}
