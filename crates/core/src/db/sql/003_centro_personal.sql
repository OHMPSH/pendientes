-- Migración 3: centro personal (Fase 3b).

-- Cuentas de Gmail conectadas (solo lectura).
CREATE TABLE cuentas (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL,
    correo TEXT NOT NULL UNIQUE,
    color  TEXT NOT NULL DEFAULT ''
);

-- Notas de la hoja Datos (columna J), para verlas en la app.
ALTER TABLE vacantes ADD COLUMN notas TEXT NOT NULL DEFAULT '';

-- Lista del pendiente: Personal, Casa o Trabajo.
ALTER TABLE pendientes ADD COLUMN lista TEXT NOT NULL DEFAULT 'Personal';

-- Correo personal: cuenta, categoría y lo que las reglas extrajeron.
ALTER TABLE eventos_correo ADD COLUMN cuenta_id INTEGER REFERENCES cuentas(id);
ALTER TABLE eventos_correo ADD COLUMN categoria TEXT NOT NULL DEFAULT 'postulacion';
ALTER TABLE eventos_correo ADD COLUMN datos TEXT NOT NULL DEFAULT '[]'; -- JSON [{etiqueta, valor}]
ALTER TABLE eventos_correo ADD COLUMN limite TEXT;
ALTER TABLE eventos_correo ADD COLUMN importante INTEGER NOT NULL DEFAULT 0;
ALTER TABLE eventos_correo ADD COLUMN leido INTEGER NOT NULL DEFAULT 0;
ALTER TABLE eventos_correo ADD COLUMN atendido INTEGER NOT NULL DEFAULT 0;

CREATE TABLE deseos (
    id        INTEGER PRIMARY KEY,
    nombre    TEXT NOT NULL,
    tipo      TEXT NOT NULL,              -- comprar | viaje | aprender | meta
    precio    INTEGER,                    -- pesos aproximados; NULL sin precio
    enlace    TEXT NOT NULL DEFAULT '',
    prioridad INTEGER NOT NULL DEFAULT 1, -- 1 baja … 3 alta
    nota      TEXT NOT NULL DEFAULT '',
    cumplido  INTEGER NOT NULL DEFAULT 0,
    creado_en TEXT NOT NULL
);

CREATE TABLE habitos (
    id        INTEGER PRIMARY KEY,
    nombre    TEXT NOT NULL,
    dias      TEXT NOT NULL,              -- días de la semana, 0 = domingo: "1,3,5"
    hora      TEXT,                       -- "21:00" para el recordatorio, o NULL
    color     TEXT NOT NULL DEFAULT '',
    creado_en TEXT NOT NULL
);

CREATE TABLE habito_hechos (
    habito_id INTEGER NOT NULL REFERENCES habitos(id) ON DELETE CASCADE,
    dia       TEXT NOT NULL,              -- AAAA-MM-DD
    PRIMARY KEY (habito_id, dia)
);
