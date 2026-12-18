# Pendientes — Fase 1: diseño

Fecha: 2026-12-18. Estado: aprobado por el usuario (rondas de preguntas 1–3).

## Objetivo

`motor run` lee los correos nuevos de una cuenta de Gmail, los clasifica con reglas
configurables (sin IA), registra todo en SQLite y marca en el Excel del usuario las
postulaciones que se perdieron. Corre en Windows 11 cada hora con el Programador de tareas.

## Alcance

Incluye: workspace Cargo, config, SQLite + migraciones, OAuth de Google (escritorio, PKCE,
loopback), cliente Gmail API, motor de reglas, lectura de la hoja Datos del Excel,
edición quirúrgica del Excel, notificaciones nativas de Windows, comando `motor`,
tarea programada de ejemplo, pruebas.

Excluye: app Tauri, Raspberry/cross, ntfy, calendario (solo se crea la tabla), varias
cuentas, IMAP, agregar filas nuevas al Excel.

## Decisiones

| Tema | Decisión |
|---|---|
| Acceso a correo | Gmail API por HTTPS (`ureq`), OAuth con cliente "App de escritorio", PKCE, redirección a `127.0.0.1:<puerto libre>` |
| Permisos | `gmail.readonly` y `calendar.readonly` |
| Secretos | Token de actualización en el Credential Manager de Windows (`keyring`). `client_id`/`client_secret` en `config.toml` fuera del repo |
| Correos nuevos | Consulta `after:<epoch>` desde la última corrida exitosa menos 1 día; deduplicar por id de Gmail. Primera corrida: últimos 90 días (configurable) |
| Contenido | Remitente, asunto y fecha de todos; cuerpo (`format=raw` + `mail-parser`) solo si una regla lo necesita; guardar extracto de 400 caracteres |
| Estados | Vocabulario del Excel: Postulado, Postulado (antes), Solicitado, CV Visto, En proceso, Test pendiente, Finalista, Finalizado, Rechazado |
| Rango | Un correo nunca baja el estado. Finalizado/Rechazado siempre aplican; una vacante cerrada no se reabre |
| Excel | La hoja **Datos** manda (A "¿Sigue activa?", I "Estado", J "Notas"). Solo cambian postulaciones perdidas: A="No", I=Finalizado/Rechazado, J agrega `[18 dic] Plataforma: motivo`. Todo lo demás queda byte por byte. Nunca se agregan filas |
| Edición | Abrir el .xlsx como ZIP, reescribir solo `Datos` (celdas `inlineStr` conservando el estilo `s`) y forzar `fullCalcOnLoad="1"`; copiar el resto en crudo |
| Excel abierto | El cambio queda en la tabla `cambios_excel` y se reintenta en la siguiente corrida |
| Respaldo | Copia antes de cada escritura, se conservan los últimos 5 |
| Emparejamiento | Plataforma + puesto normalizado (+ empresa si viene). Ambiguo → `revisar`; sin candidato → `sin_coincidencia`; nunca se toca el Excel en esos casos |
| Avisos | Urgentes (entrevista, test, finalista, preseleccionado) → notificación nativa de Windows al final de la corrida |
| Programación | Cada hora de 7:00 a 23:00 y al iniciar sesión |

## Esquema SQLite (migración 1)

`vacantes`, `historial_vacante`, `eventos_correo`, `pendientes`, `avisos`, `calendario`,
`ejecuciones`, `cambios_excel`, `meta`. Versión con `PRAGMA user_version`.
Ver `crates/core/src/db/sql/001_inicial.sql`.

## Reglas

`reglas.toml`, lista `[[regla]]` con condiciones (remitentes, asunto, cuerpo: cualquiera de;
comparación sobre texto normalizado) y efectos combinables (estado, pendiente, aviso,
ignorar, continuar). Captura opcional `(?P<puesto>)`/`(?P<empresa>)` con regex sobre texto
normalizado. Las reglas `ignorar` se evalúan primero.
