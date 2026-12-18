-- Migración 4: los pendientes que el motor creó antes de la 003 son de postulaciones,
-- así que van a la lista Trabajo (la 003 los dejó en Personal por defecto).
UPDATE pendientes SET lista = 'Trabajo' WHERE origen = 'correo' AND lista = 'Personal';
