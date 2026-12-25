-- Desde cuándo se espera respuesta: el último correo que ya estaba ligado o, si no hay, hoy.
ALTER TABLE vacantes ADD COLUMN desde TEXT NOT NULL DEFAULT '';
UPDATE vacantes SET desde = COALESCE(
    (SELECT MAX(e.fecha) FROM eventos_correo e WHERE e.vacante_id = vacantes.id),
    strftime('%Y-%m-%dT%H:%M:%S', 'now', 'localtime'));

-- Los cierres guardados sin saber de qué vacante eran se vuelven a leer una vez.
INSERT OR REPLACE INTO meta (clave, valor) VALUES ('releer_cierres', '1');
