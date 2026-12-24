-- Migración 6: calendarios de Google por cuenta y sus eventos.

CREATE TABLE calendarios (
    id        INTEGER PRIMARY KEY,
    cuenta_id INTEGER NOT NULL REFERENCES cuentas(id) ON DELETE CASCADE,
    google_id TEXT NOT NULL,
    nombre    TEXT NOT NULL,
    grupo     TEXT NOT NULL,              -- personal | trabajo | postulaciones
    visible   INTEGER NOT NULL DEFAULT 1,
    UNIQUE (cuenta_id, google_id)
);

-- La tabla de la 001 nunca se llenó: se recrea ligada a su calendario.
DROP TABLE calendario;
CREATE TABLE calendario (
    id             INTEGER PRIMARY KEY,
    calendario_id  INTEGER NOT NULL REFERENCES calendarios(id) ON DELETE CASCADE,
    uid            TEXT NOT NULL,          -- igual en todas las copias y repeticiones
    titulo         TEXT NOT NULL,
    inicio         TEXT NOT NULL,          -- hora local
    fin            TEXT NOT NULL,
    todo_el_dia    INTEGER NOT NULL DEFAULT 0,
    ubicacion      TEXT NOT NULL DEFAULT '',
    enlace         TEXT NOT NULL DEFAULT '',
    postulacion    INTEGER NOT NULL DEFAULT 0, -- el título habla de una entrevista o evaluación
    actualizado_en TEXT NOT NULL,
    UNIQUE (calendario_id, uid, inicio)
);
