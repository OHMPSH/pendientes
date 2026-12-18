-- Fase 2: puesto y empresa que capturó la regla, para sugerir vacantes al revisar.
ALTER TABLE eventos_correo ADD COLUMN puesto TEXT NOT NULL DEFAULT '';
ALTER TABLE eventos_correo ADD COLUMN empresa TEXT NOT NULL DEFAULT '';
