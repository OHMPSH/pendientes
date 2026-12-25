-- Columna «Sueldo mensual» del Excel, tal como está escrita.
ALTER TABLE vacantes ADD COLUMN sueldo TEXT NOT NULL DEFAULT '';

-- Las recomendaciones de las bolsas de trabajo ya no se muestran. Se conserva el registro
-- (ignorado) para no volver a leer esos correos.
UPDATE eventos_correo SET resultado = 'ignorado', datos = '[]'
WHERE resultado IN ('oferta', 'oferta_vista');

UPDATE eventos_correo SET resultado = 'ignorado'
WHERE resultado = 'sin_regla'
  AND (remitente LIKE '%@occ.com.mx%' OR remitente LIKE '%occmundial%'
       OR remitente LIKE '%computrabajo%' OR remitente LIKE '%indeed.com%'
       OR remitente LIKE '%linkedin.com%')
  AND remitente NOT LIKE '%security%' AND remitente NOT LIKE '%messaging%'
  AND remitente NOT LIKE '%inmail%'
  AND asunto NOT LIKE '%tu postulaci%' AND asunto NOT LIKE '%tu candidatura%'
  AND asunto NOT LIKE '%tu solicitud%' AND asunto NOT LIKE '%entrevista%';

DELETE FROM avisos
WHERE evento_id IN (SELECT id FROM eventos_correo WHERE resultado = 'ignorado');

DELETE FROM meta WHERE clave IN ('app.empresas_reconocidas', 'app.ofertas_repasadas');
