-- Migración 1: esquema inicial.

-- Espejo de la hoja "Datos" del Excel más lo que se aprende de los correos.
CREATE TABLE vacantes (
    id            INTEGER PRIMARY KEY,
    clave         TEXT NOT NULL UNIQUE,   -- plataforma|puesto|empresa|ocurrencia (normalizados)
    plataforma    TEXT NOT NULL,
    puesto        TEXT NOT NULL,
    empresa       TEXT NOT NULL,
    puesto_norm   TEXT NOT NULL,
    empresa_norm  TEXT NOT NULL,
    estado        TEXT NOT NULL,
    activa        INTEGER NOT NULL DEFAULT 1,
    fila_excel    INTEGER,                -- NULL si ya no está en el Excel
    actualizado_en TEXT NOT NULL
);
CREATE INDEX ix_vacantes_plataforma ON vacantes(plataforma, puesto_norm);

-- Cada cambio de estado con su origen.
CREATE TABLE historial_vacante (
    id              INTEGER PRIMARY KEY,
    vacante_id      INTEGER NOT NULL REFERENCES vacantes(id) ON DELETE CASCADE,
    estado_anterior TEXT,
    estado_nuevo    TEXT NOT NULL,
    origen          TEXT NOT NULL,        -- correo | excel | manual
    evento_id       INTEGER REFERENCES eventos_correo(id),
    fecha           TEXT NOT NULL
);

-- Correos procesados (uno por mensaje de Gmail).
CREATE TABLE eventos_correo (
    id           INTEGER PRIMARY KEY,
    gmail_id     TEXT NOT NULL UNIQUE,
    remitente    TEXT NOT NULL,
    asunto       TEXT NOT NULL,
    fecha        TEXT NOT NULL,
    extracto     TEXT NOT NULL DEFAULT '',
    reglas       TEXT NOT NULL DEFAULT '', -- ids de reglas que coincidieron
    resultado    TEXT NOT NULL,            -- ok | revisar | sin_coincidencia | ignorado | sin_regla
    vacante_id   INTEGER REFERENCES vacantes(id),
    procesado_en TEXT NOT NULL
);

CREATE TABLE pendientes (
    id           INTEGER PRIMARY KEY,
    titulo       TEXT NOT NULL,
    notas        TEXT NOT NULL DEFAULT '',
    fecha_limite TEXT,
    prioridad    INTEGER NOT NULL DEFAULT 0, -- 0 ninguna … 3 alta
    hecho        INTEGER NOT NULL DEFAULT 0,
    hecho_en     TEXT,
    origen       TEXT NOT NULL,
    vacante_id   INTEGER REFERENCES vacantes(id),
    evento_id    INTEGER REFERENCES eventos_correo(id),
    creado_en    TEXT NOT NULL
);

CREATE TABLE avisos (
    id          INTEGER PRIMARY KEY,
    nivel       TEXT NOT NULL,            -- normal | urgente
    titulo      TEXT NOT NULL,
    cuerpo      TEXT NOT NULL DEFAULT '',
    vacante_id  INTEGER REFERENCES vacantes(id),
    evento_id   INTEGER REFERENCES eventos_correo(id),
    notificado  INTEGER NOT NULL DEFAULT 0,
    leido       INTEGER NOT NULL DEFAULT 0,
    creado_en   TEXT NOT NULL
);

-- Se llena en la fase 4 (calendario).
CREATE TABLE calendario (
    id             INTEGER PRIMARY KEY,
    uid            TEXT NOT NULL UNIQUE,
    titulo         TEXT NOT NULL,
    inicio         TEXT NOT NULL,
    fin            TEXT,
    todo_el_dia    INTEGER NOT NULL DEFAULT 0,
    ubicacion      TEXT,
    descripcion    TEXT,
    actualizado_en TEXT NOT NULL
);

-- Bitácora de cada corrida.
CREATE TABLE ejecuciones (
    id             INTEGER PRIMARY KEY,
    modo           TEXT NOT NULL,
    inicio         TEXT NOT NULL,
    fin            TEXT,
    correos_nuevos INTEGER NOT NULL DEFAULT 0,
    acciones       INTEGER NOT NULL DEFAULT 0,
    errores        INTEGER NOT NULL DEFAULT 0,
    estado         TEXT NOT NULL,         -- en_curso | ok | parcial | error
    detalle        TEXT NOT NULL DEFAULT ''
);

-- Cambios al Excel que esperan a que el archivo esté libre.
CREATE TABLE cambios_excel (
    id          INTEGER PRIMARY KEY,
    vacante_id  INTEGER NOT NULL REFERENCES vacantes(id),
    estado      TEXT NOT NULL,
    nota        TEXT NOT NULL,
    creado_en   TEXT NOT NULL,
    aplicado_en TEXT
);

CREATE TABLE meta (
    clave TEXT PRIMARY KEY,
    valor TEXT NOT NULL
);
