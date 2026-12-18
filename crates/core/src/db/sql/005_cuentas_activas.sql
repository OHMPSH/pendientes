-- Migración 5: cuentas que se pueden quitar sin perder sus correos guardados.
ALTER TABLE cuentas ADD COLUMN activa INTEGER NOT NULL DEFAULT 1;
