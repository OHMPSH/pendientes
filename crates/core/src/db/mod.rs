//! SQLite: apertura, migraciones y operaciones por tabla (un archivo por tema).

mod ajustes;
mod avisos;
mod calendario;
mod cambios_excel;
mod cobros;
mod copia;
mod correos;
mod cuentas;
mod deseos;
mod ejecuciones;
mod eventos;
mod habitos;
mod juntar;
mod pendientes;
mod presupuesto;
mod vacantes;

use std::path::Path;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};

use crate::error::{Error, Resultado};

pub use avisos::Aviso;
pub use calendario::{Calendario, EventoCalendario};
pub use cambios_excel::CambioExcel;
pub(crate) use cobros::pesos;
pub use cobros::{Cobro, Deuda, Suscripcion};
pub use copia::{BITACORA, Cambio};
pub use correos::Correo;
pub use cuentas::{COLORES_CUENTA, Cuenta};
pub use deseos::{Deseo, DeseoGuardar};
pub use eventos::{EventoRevisar, NuevoEvento};
pub use habitos::{Habito, HabitoGuardar};
pub use pendientes::{Pendiente, PendienteCorreo, PendienteGuardar};
pub use presupuesto::{Apartado, Movimiento, Presupuesto};
pub use vacantes::{Historial, UltimoCorreo, Vacante};

/// Migraciones en orden; la posición + 1 es la versión.
const MIGRACIONES: &[&str] = &[
    include_str!("sql/001_inicial.sql"),
    include_str!("sql/002_captura.sql"),
    include_str!("sql/003_centro_personal.sql"),
    include_str!("sql/004_lista_trabajo.sql"),
    include_str!("sql/005_cuentas_activas.sql"),
    include_str!("sql/006_calendarios.sql"),
    include_str!("sql/007_presupuesto.sql"),
    include_str!("sql/008_posicion_gmail.sql"),
    include_str!("sql/009_sueldo_vacantes.sql"),
    include_str!("sql/010_plazo_respuesta.sql"),
];

pub struct Db {
    conn: Connection,
}

impl Db {
    /// Abre (o crea) la base en disco y aplica las migraciones pendientes.
    pub fn abrir(ruta: &Path) -> Resultado<Db> {
        if let Some(carpeta) = ruta.parent() {
            std::fs::create_dir_all(carpeta).map_err(|e| Error::archivo(carpeta, e))?;
        }
        Db::preparar(Connection::open(ruta)?)
    }

    /// Abre la base solo para leer: no la crea, no la migra y no puede modificarla.
    pub fn abrir_lectura(ruta: &Path) -> Resultado<Db> {
        let conn = Connection::open_with_flags(ruta, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        conn.execute_batch("PRAGMA cache_size = -512;")?;
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        Ok(Db { conn })
    }

    /// Base temporal en memoria (pruebas).
    pub fn en_memoria() -> Resultado<Db> {
        Db::preparar(Connection::open_in_memory()?)
    }

    fn preparar(conn: Connection) -> Resultado<Db> {
        // Caché pequeña (≈512 KiB) para mantener baja la RAM. Si el motor y la app escriben
        // a la vez, se espera hasta 3 s en lugar de fallar con "database is locked".
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA cache_size = -512;")?;
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        let db = Db { conn };
        db.migrar()?;
        Ok(db)
    }

    fn migrar(&self) -> Resultado<()> {
        let actual = self.version()? as usize;
        for (i, sql) in MIGRACIONES.iter().enumerate().skip(actual) {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", (i + 1) as i32)?;
            tx.commit()?;
        }
        Ok(())
    }

    /// Versión del esquema (`PRAGMA user_version`).
    pub fn version(&self) -> Resultado<i32> {
        Ok(self
            .conn
            .pragma_query_value(None, "user_version", |f| f.get(0))?)
    }

    pub fn meta_leer(&self, clave: &str) -> Resultado<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT valor FROM meta WHERE clave = ?1", [clave], |f| {
                f.get(0)
            })
            .optional()?)
    }

    pub fn meta_escribir(&self, clave: &str, valor: &str) -> Resultado<()> {
        self.conn.execute(
            "INSERT INTO meta (clave, valor) VALUES (?1, ?2)
             ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
            params![clave, valor],
        )?;
        Ok(())
    }
}
