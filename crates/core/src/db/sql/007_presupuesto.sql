-- Migración 7: presupuesto. Todos los montos van en centavos.
CREATE TABLE presupuesto (
    id      INTEGER PRIMARY KEY CHECK (id = 1),
    salario INTEGER NOT NULL DEFAULT 0,
    -- semana | quincena | mes
    cada    TEXT NOT NULL DEFAULT 'quincena'
);
INSERT INTO presupuesto (id) VALUES (1);

CREATE TABLE apartados (
    id     INTEGER PRIMARY KEY,
    nombre TEXT NOT NULL,
    -- gasto | ahorro | suscripciones | deudas
    clase  TEXT NOT NULL DEFAULT 'gasto',
    -- porcentaje (del salario) | monto (centavos al mes) | automatico (suma de su lista)
    modo   TEXT NOT NULL DEFAULT 'monto',
    valor  INTEGER NOT NULL DEFAULT 0
);
INSERT INTO apartados (nombre, clase, modo, valor) VALUES
    ('Ahorro', 'ahorro', 'porcentaje', 20),
    ('Suscripciones', 'suscripciones', 'automatico', 0),
    ('Deudas', 'deudas', 'automatico', 0),
    ('Casa y servicios', 'gasto', 'monto', 0),
    ('Comida', 'gasto', 'monto', 0),
    ('Transporte', 'gasto', 'monto', 0),
    ('Salud', 'gasto', 'monto', 0),
    ('Gustos', 'gasto', 'monto', 0);

CREATE TABLE suscripciones (
    id           INTEGER PRIMARY KEY,
    nombre       TEXT NOT NULL,
    monto        INTEGER NOT NULL,
    -- Se cobra cada `cada` semanas, meses o años.
    cada         INTEGER NOT NULL DEFAULT 1,
    unidad       TEXT NOT NULL DEFAULT 'mes',
    proximo      TEXT NOT NULL,
    -- Día original del cobro: el 31 pasa por el 28 de febrero y vuelve al 31.
    dia          INTEGER NOT NULL,
    -- Días antes en que se avisa, "7,3,1".
    avisar       TEXT NOT NULL DEFAULT '7,3,1',
    -- El usuario quiere cancelarla antes del próximo cobro.
    cancelar     INTEGER NOT NULL DEFAULT 0,
    ultimo_aviso TEXT NOT NULL DEFAULT ''
);

CREATE TABLE deudas (
    id           INTEGER PRIMARY KEY,
    nombre       TEXT NOT NULL,
    total        INTEGER NOT NULL,
    -- Lo que se paga al mes.
    pago         INTEGER NOT NULL DEFAULT 0,
    -- Día del mes en que vence el pago.
    dia          INTEGER,
    ultimo_aviso TEXT NOT NULL DEFAULT ''
);

CREATE TABLE movimientos (
    id             INTEGER PRIMARY KEY,
    dia            TEXT NOT NULL,
    -- ingreso | egreso
    tipo           TEXT NOT NULL,
    monto          INTEGER NOT NULL,
    concepto       TEXT NOT NULL,
    apartado_id    INTEGER REFERENCES apartados(id) ON DELETE SET NULL,
    deuda_id       INTEGER REFERENCES deudas(id) ON DELETE SET NULL,
    suscripcion_id INTEGER REFERENCES suscripciones(id) ON DELETE SET NULL
);
CREATE INDEX idx_movimientos_dia ON movimientos(dia);
