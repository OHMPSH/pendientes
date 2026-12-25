//! La parte de la corrida que guarda ofertas en el modo «Tengo trabajo».

use crate::correo::{CorreoEntrante, FuenteCorreo};
use crate::db::{Db, OfertaGuardada};
use crate::error::{Error, Resultado};
use crate::modelo::NivelAviso;
use crate::ofertas::{self, Criterio};

const DIA: i64 = 24 * 3600;
/// Al activar el modo se repasan las alertas de estos días.
const DIAS_REPASO: i64 = 7;
/// Una vacante que ya se mostró no vuelve a salir en este tiempo.
const DIAS_REPETIDA: i64 = 60;

/// Si el correo trae ofertas nuevas que interesan, lo pasa a la lista de Ofertas.
pub(crate) fn registrar(
    db: &Db,
    criterio: &Criterio,
    correo: &CorreoEntrante,
    evento_id: i64,
    ahora: i64,
) -> Resultado<Vec<OfertaGuardada>> {
    let mut nuevas = criterio.buscar(correo);
    if !nuevas.is_empty() {
        let vistas = db.claves_de_ofertas(ahora - DIAS_REPETIDA * DIA)?;
        nuevas.retain(|o| !vistas.contains(&o.clave));
    }
    if !nuevas.is_empty() {
        db.guardar_ofertas(evento_id, &nuevas)?;
    }
    Ok(nuevas)
}

/// Aviso de una oferta recién llegada. Sin montos: también va al celular.
pub(crate) fn avisar(
    db: &Db,
    nuevas: &[OfertaGuardada],
    evento_id: i64,
    ahora: i64,
) -> Resultado<()> {
    let Some(o) = nuevas.first() else {
        return Ok(());
    };
    let titulo = match (nuevas.len(), o.paga_mas) {
        (1, true) => "Una oferta paga más que tu sueldo".to_string(),
        (1, false) => format!("Oferta de {}", o.empresa),
        (n, _) => format!("{n} ofertas que te pueden interesar"),
    };
    let cuerpo = [o.puesto.as_str(), o.empresa.as_str()]
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(" — ");
    db.crear_aviso(
        NivelAviso::Urgente,
        &titulo,
        &cuerpo,
        None,
        Some(evento_id),
        ahora,
    )?;
    Ok(())
}

/// La primera corrida después de activar el modo busca en lo que ya se había ignorado.
pub(crate) fn repasar(
    db: &Db,
    criterio: &Criterio,
    cuenta_id: i64,
    fuente: &mut dyn FuenteCorreo,
    ahora: i64,
) -> Resultado<()> {
    if !ofertas::falta_repasar(db)? {
        return Ok(());
    }
    for (evento_id, mut correo) in db.no_tomados(cuenta_id, ahora - DIAS_REPASO * DIA)? {
        if !ofertas::puede_traer_ofertas(&correo) {
            continue;
        }
        match fuente.cuerpo(&correo.id) {
            Ok(cuerpo) => correo.cuerpo = Some(cuerpo),
            Err(Error::SinSesion) => return Err(Error::SinSesion),
            // Un correo que ya se borró de Gmail no detiene el repaso.
            Err(_) => continue,
        }
        registrar(db, criterio, &correo, evento_id, ahora)?;
    }
    ofertas::marcar_repasado(db)
}
