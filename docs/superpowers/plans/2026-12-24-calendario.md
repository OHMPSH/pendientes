# Calendario con eventos reales: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El motor lee los calendarios de Google de cada cuenta conectada y la app los muestra en Calendario y en Hoy.

**Architecture:** El cliente HTTP con token que hoy vive en `Gmail` pasa a `ClienteGoogle` y lo usan Gmail y el nuevo `GoogleCalendar`. La corrida lee el calendario de cada cuenta después de su correo y reemplaza la ventana guardada por calendario. El grupo de cada evento se calcula al consultar, para que un cambio en Ajustes se vea al momento.

**Tech Stack:** Rust 2024 (pendientes-core, motor, pendientes-app), rusqlite, chrono, ureq; Svelte 5 + TypeScript. Sin dependencias nuevas.

**Spec:** `docs/superpowers/specs/2026-12-24-calendario-diseno.md`

## Global Constraints
- Sin IA: la clasificación es por palabras en `reglas.toml`.
- Permisos sin cambios: `gmail.readonly` y `calendar.readonly`. Nada escribe en Google.
- Tokens solo en `keyring`; nunca en el repo, la base ni la bitácora.
- Esta etapa no toca `excel/` ni las reglas de postulaciones.
- Ventana: 60 días antes, 180 después. Grupos: `personal | trabajo | postulaciones`.
- Comentarios y textos en español llano; sin MAYÚSCULAS de etiqueta, sin "·" ni "→". Acento cobre, sin naranjas ni verdes.
- Archivos pequeños; código solo de Windows dentro de `#[cfg(windows)]`; sin tokio en nuestro código.
- Datos de prueba inventados. Hasta la Task 6 no se corre el motor nuevo contra la base real.
- Commits terminan con `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.

## Review Focus
1. **Evento de todo el día.** El 25 de diciembre se ve solo el 25, no también el 26 ni el 24 por zona horaria. Prueba: Task 1 (`todo_el_dia_termina_el_ultimo_dia_real`).
2. **Falla la lectura a la mitad.** Se conservan los eventos anteriores y el correo ya procesado. Prueba: Task 3 (`falla_calendario_conserva_eventos_y_correo`).
3. **Cuenta conectada sin marcar la casilla del calendario.** Mensaje claro; no se marca "Sin sesión". Pruebas: Task 1 (`razones_de_403`) y Task 3.
4. **Calendario con un grupo elegido a mano.** La siguiente corrida no lo pisa. Prueba: Task 2 (`volver_a_guardar_respeta_grupo_y_visible`).
5. **Evento de varios días o que termina a medianoche.** Aparece en cada día que toca, y uno de 20:00 a 00:00 no aparece al día siguiente. Prueba: Task 5 (casos en los datos de ejemplo).

---

### Task 1: Cliente de Google compartido y lectura de Calendar

**Files:**
- Create: `crates/core/src/correo/google.rs`, `crates/core/src/calendario/mod.rs`, `crates/core/src/calendario/google.rs`
- Modify: `crates/core/src/correo/gmail.rs`, `crates/core/src/correo/mod.rs`, `crates/core/src/lib.rs`, `crates/core/src/error.rs`, `crates/core/src/tiempo.rs`
- Test: pruebas unitarias en `calendario/google.rs` y las de `gmail.rs` que ya existen

**Interfaces:**
- Produces:
  - `correo::google::ClienteGoogle` (Clone) con `conectar(&ConfigGoogle, refresh: String) -> Resultado<Self>` y `obtener(&mut self, servicio: &str, url: &str) -> Resultado<Value>`. Se mueven aquí `obtener`, `espera_tras` y `REINTENTOS`.
  - `Gmail::nuevo(ClienteGoogle, excluir_categorias: bool) -> Gmail`; `Gmail::conectar` conserva su firma.
  - `Error::CalendarioSinPermiso` y `Error::CalendarioApagado`.
  - En `calendario`:
    - `CalendarioRemoto { google_id, nombre, elegido: bool }`;
    - `EventoRemoto { uid, titulo, inicio, fin, todo_el_dia: bool, ubicacion, enlace }`, con `inicio` y `fin` ISO locales `AAAA-MM-DDTHH:MM:SS`;
    - `trait FuenteCalendario { fn calendarios(&mut self) -> Resultado<Vec<CalendarioRemoto>>; fn eventos(&mut self, google_id: &str, desde: i64, hasta: i64) -> Resultado<Vec<EventoRemoto>>; }`;
    - `GoogleCalendar::nuevo(ClienteGoogle)`, que lo implementa.

- [ ] **Step 1: Escribir las pruebas que fallan**, sobre funciones puras `calendario_de(&Value) -> Option<CalendarioRemoto>`, `evento_de(&Value) -> Option<EventoRemoto>`, `url_eventos(google_id, desde, hasta, pagina: Option<&str>) -> String` y `error_de_403(&Value) -> Option<Error>`:
  - `todo_el_dia_termina_el_ultimo_dia_real`: `start.date = "2026-12-25"`, `end.date = "2026-12-26"` da inicio `2026-12-25T00:00:00`, fin `2026-12-25T23:59:59`, `todo_el_dia`.
  - `varios_dias`: del `2026-12-24` al `2026-12-27` da fin `2026-12-26T23:59:59`.
  - `hora_con_zona_pasa_a_local`: `start.dateTime = "2026-12-28T17:30:00Z"` da `tiempo::iso(1798479000)`.
  - `rechazado_se_omite`: `attendees = [{self: true, responseStatus: "declined"}]` da `None`; si quien rechazó no es `self`, da `Some`.
  - `lugar_de_trabajo_se_omite`: `eventType = "workingLocation"` da `None`.
  - `sin_titulo`: sin `summary` da `"Sin título"`.
  - `nombre_propio_del_calendario`: `summaryOverride` gana sobre `summary`; sin `selected`, `elegido == false`.
  - `url_codifica_el_id`: `"es.mexican#holiday@group.v.calendar.google.com"` lleva `%23` y `%40`; la URL incluye `singleEvents=true`, `orderBy=startTime`, `maxResults=2500` y `timeMin`/`timeMax` en UTC con `Z`.
  - `razones_de_403`: razón `insufficientPermissions` o `ACCESS_TOKEN_SCOPE_INSUFFICIENT` da `CalendarioSinPermiso`; `accessNotConfigured` o `SERVICE_DISABLED` da `CalendarioApagado`; `rateLimitExceeded` da `None`.
- [ ] **Step 2:** `cargo test -p pendientes-core calendario` — Expected: no compila, faltan las funciones.
- [ ] **Step 3: Implementar.**
  - `uid` es `iCalUID`, o `id` si falta. `enlace` es `htmlLink` solo si empieza con `https://www.google.com/calendar/` o `https://calendar.google.com/`; si no, vacío.
  - `calendarios` y `eventos` siguen `nextPageToken`.
  - `obtener` revisa `error_de_403` después de los reintentos por límite.
- [ ] **Step 4:** `cargo test -p pendientes-core` — Expected: todo pasa, también las pruebas de Gmail sin cambiar sus aserciones.
- [ ] **Step 5: Commit** `Motor: leer Google Calendar con el mismo cliente que Gmail`.

### Task 2: Base de datos

**Files:**
- Create: `crates/core/src/db/sql/006_calendarios.sql`
- Modify: `crates/core/src/db/calendario.rs`, `crates/core/src/db/mod.rs`
- Test: `crates/core/tests/db_calendario.rs`; las aserciones de versión en `db.rs` y `db_personal.rs` pasan de 5 a 6

**Interfaces:**
- Consumes: `CalendarioRemoto`, `EventoRemoto` (Task 1).
- Produces:
  - `db::Calendario { id, cuenta_id, cuenta: String, correo: String, google_id, nombre, grupo: String, visible: bool }`.
  - `EventoCalendario { id, titulo, inicio, fin, todo_el_dia, ubicacion, enlace, grupo: String }`.
  - `Db::guardar_calendarios(cuenta_id, grupo_inicial: &str, &[CalendarioRemoto]) -> Resultado<Vec<Calendario>>`: agrega los nuevos, actualiza nombres y borra los que ya no están en Google, con sus eventos.
  - `Db::reemplazar_eventos(calendario_id, &[(EventoRemoto, bool)], ahora) -> Resultado<()>`: en una transacción; el `bool` es "es de postulaciones".
  - `Db::calendarios() -> Resultado<Vec<Calendario>>`, solo de cuentas activas.
  - `Db::configurar_calendario(id, grupo: &str, visible: bool) -> Resultado<()>`: error si el grupo no es válido; `NoExiste` si falta.
  - `Db::eventos_calendario()`, solo visibles de cuentas activas.
  - `Db::copiar_calendarios(&[Calendario]) -> Resultado<()>`: busca la cuenta por correo, porque los ids cambian.

- [ ] **Step 1: Escribir la migración.** `calendario` está vacía en todas las bases (nadie la llenaba), así que se recrea con las columnas que lee la versión instalada (`id, titulo, inicio, fin, ubicacion`) más `calendario_id` (`ON DELETE CASCADE`), `uid`, `todo_el_dia`, `enlace`, `postulacion` y `actualizado_en`, con `UNIQUE(calendario_id, uid, inicio)`. Tabla nueva `calendarios` con `UNIQUE(cuenta_id, google_id)`.
- [ ] **Step 2: Escribir las pruebas que fallan:**
  - `calendario_nuevo_toma_grupo_y_visible_de_google`.
  - `volver_a_guardar_respeta_grupo_y_visible`: tras `configurar_calendario(id, "postulaciones", false)`, guardar otra vez no los cambia, pero sí el nombre.
  - `calendario_borrado_en_google_se_lleva_sus_eventos`.
  - `reemplazar_quita_los_que_ya_no_estan` y `reemplazar_no_toca_otro_calendario`.
  - `evento_repetido_guarda_cada_dia`: mismo `uid`, dos inicios, dos filas.
  - `misma_invitacion_en_dos_cuentas_sale_una_vez`: gana el grupo `trabajo`.
  - `postulacion_gana_al_grupo_del_calendario`.
  - `oculto_y_cuenta_quitada_no_salen`; al reactivar la cuenta, vuelven.
  - `grupo_desconocido_es_error`.
  - `copiar_calendarios_con_otros_ids`.
- [ ] **Step 3:** `cargo test -p pendientes-core --test db_calendario` — Expected: falla.
- [ ] **Step 4: Implementar** y correr `cargo test -p pendientes-core` — Expected: todo pasa.
- [ ] **Step 5: Commit** `Base: calendarios por cuenta y sus eventos`.

### Task 3: Corrida y reglas

**Files:**
- Create: `crates/core/src/calendario/sincronizar.rs`
- Modify: `crates/core/src/corrida.rs`, `crates/core/src/reglas/definicion.rs`, `crates/core/src/reglas/motor.rs`, `reglas.toml`, `crates/motor/src/comandos.rs`
- Test: `crates/core/tests/calendario.rs`, `crates/core/tests/corrida.rs`, `crates/core/tests/reglas.rs`

**Interfaces:**
- Consumes: Tasks 1 y 2.
- Produces:
  - `MotorReglas::es_postulacion_en_calendario(&self, titulo: &str) -> bool`: compara sin acentos ni mayúsculas, palabra completa en su inicio ("entrevistas" sí, "preentrevista" no).
  - `calendario::sincronizar(db, reglas, cuenta: &Cuenta, trabajo: bool, fuente: &mut dyn FuenteCalendario, ahora) -> Resultado<usize>`.
  - `CuentaFuente` gana `calendario: Option<&'a mut dyn FuenteCalendario>`; `ResumenCorrida` gana `eventos_calendario: usize`.

- [ ] **Step 1: Escribir las pruebas que fallan:**
  - `ventana_60_antes_180_despues`: la fuente falsa recibe `ahora - 60*86400` y `ahora + 180*86400`.
  - `grupo_inicial_segun_cuenta`: trabajo da `trabajo`; otra da `personal`.
  - `solo_lee_los_visibles`: un calendario oculto no pide eventos.
  - `entrevista_va_a_postulaciones` y `sin_seccion_usa_la_lista_por_defecto`.
  - `falla_calendario_conserva_eventos_y_correo`: correo guardado, cursor del correo avanzado, eventos anteriores intactos, la otra cuenta sincronizada, estado "parcial".
  - `sin_permiso_no_marca_sin_sesion`: el error dice "No diste permiso para ver el calendario de Personal. Conéctala de nuevo y marca esa casilla."
  - `sesion_caducada_en_calendario_marca_sin_sesion`.
  - `correo_sin_sesion_no_intenta_calendario`.
- [ ] **Step 2:** `cargo test -p pendientes-core --test calendario --test corrida` — Expected: falla.
- [ ] **Step 3: Implementar.** En `comandos.rs`, un `ClienteGoogle` por cuenta, clonado para `Gmail::nuevo` y `GoogleCalendar::nuevo`. `reprocesar` copia también los calendarios. La línea de la bitácora agrega ", N eventos de calendario". `reglas.toml` lleva la sección `[calendario]` del diseño, con su comentario.
- [ ] **Step 4:** `cargo test` y `cargo clippy --all-targets` — Expected: todo pasa, sin avisos.
- [ ] **Step 5: Commit** `Corrida: calendario de cada cuenta después de su correo`.

### Task 4: Comandos de la app y Ajustes

**Files:**
- Modify: `app/src-tauri/src/dto.rs`, `app/src-tauri/src/comandos/personal.rs`, `app/src-tauri/src/comandos/ajustes.rs`, `app/src-tauri/src/main.rs`, `app/src/lib/{tipos,api,api-tauri,api-ejemplo,ejemplo-personal}.ts`, `app/src/pantallas/Ajustes.svelte`
- Create: `app/src/componentes/CalendariosAjustes.svelte`

**Interfaces:**
- Consumes: `Db::calendarios`, `configurar_calendario`, `eventos_calendario`.
- Produces (TS y su DTO en camelCase):
  - `Evento` gana `todoElDia: boolean` y `enlace: string`; `calendario` trae el grupo.
  - `CalendarioCuenta { id, nombre, cuenta, grupo: Calendario, visible }`.
  - `calendarios()`, `configurarCalendario(id, grupo, visible)`, `abrirEvento(id)`. `abrir_evento` busca el enlace en la base por id: la app nunca abre una dirección que venga de la pantalla.

- [ ] **Step 1: Prueba que falla** en `dto.rs`: `evento_dto_lleva_grupo_todo_el_dia_y_enlace`.
- [ ] **Step 2: Implementar comandos y DTO.** `cargo test -p pendientes-app` — Expected: pasa.
- [ ] **Step 3: Sección "Calendarios" en Ajustes**, debajo de las cuentas: nombre, cuenta en texto secundario, selector Personal/Trabajo/Postulaciones e interruptor "Mostrar". Al mostrar uno que estaba oculto: "Sus eventos aparecerán en la siguiente revisión." Vacío: "Aparecerán después de la próxima revisión."
- [ ] **Step 4:** `npm --prefix app run check` — Expected: 0 errores. Revisar en la vista previa a 1440 y 940 px, con teclado.
- [ ] **Step 5: Commit** `App: elegir grupo y visibilidad de cada calendario`.

### Task 5: Pantallas Calendario y Hoy

**Files:**
- Create: `app/src/lib/calendario.ts`
- Modify: `app/src/pantallas/Calendario.svelte`, `app/src/pantallas/Hoy.svelte`, `app/src/lib/ejemplo-personal.ts`

**Interfaces:**
- Produces: `ocurreEn(e: Evento, dia: string): boolean` y `horario(e: Evento, dia: string): string` ("Todo el día", "11:30 a 12:30", "Desde las 20:00", "Hasta las 10:00").

- [ ] **Step 1: Datos de ejemplo** que cubran: todo el día de un día, todo el día de tres días, de 20:00 a 00:00, de 22:00 a 02:00 y sin lugar.
- [ ] **Step 2: Implementar `ocurreEn` y `horario`**, y usarlos en el mes, el panel del día, Próximos y la agenda de Hoy. El fin a las 00:00 no cuenta como otro día. Los de todo el día van primero.
- [ ] **Step 3: Calendario.** Quitar la nota de la Fase 4; estado vacío del diseño; botón "Ver en Google Calendar" cuando hay enlace. Bajo 1150 px el panel va debajo del mes. El fondo azulado del panel pasa a una variable de la paleta.
- [ ] **Step 4: Hoy.** Mensaje "Nada con fecha para hoy. Tienes N pendientes abiertos." cuando hay abiertos; con uno, "Tienes 1 pendiente abierto."; sin ninguno, "Terminaste todo lo de hoy."
- [ ] **Step 5: Verificar** con `npm --prefix app run check` (0 errores) y en la vista previa a 1440 y 940 px. Cada caso del Step 1 aparece solo en sus días, elegir un día siempre muestra su panel y la consola no tiene errores.
- [ ] **Step 6: Commit** `App: calendario real, eventos de varios días y mensaje de Hoy`.

### Task 6: Uso real y entrega

- [ ] **Step 1: Revisión de toda la rama** desde el commit de este plan, con el Review Focus. Una pasada de correcciones con TDD.
- [ ] **Step 2: Respaldar** la base real como `pendientes-antes-calendario.db` y `%APPDATA%\Pendientes\reglas.toml` como `reglas.antes-calendario.toml`. Instalar las reglas nuevas solo si las instaladas no tienen cambios propios; si los tienen, agregar únicamente `[calendario]`.
- [ ] **Step 3: Corrida real** con el motor compilado: sale "ok" y con eventos. Si Google responde que la API está apagada, el usuario la habilita en su consola (paso 3 de `docs/google-cloud.md`). Las cifras de Postulaciones y el Excel no cambian (comparar el hash del Excel antes y después, salvo cierres nuevos).
- [ ] **Step 4: Versión 0.2.0** en `tauri.conf.json`, `app/package.json` y los `Cargo.toml`; generar el instalador con `despliegue/windows/crear-instalador.ps1`.
- [ ] **Step 5: Documentar** en README y `CLAUDE.md`; estado en el diseño; commit `Calendario terminado: documentación` y subir `fase-1`.
- [ ] **Step 6: El usuario instala encima** en su misma carpeta. Después, comprobar que la tarea de cada hora corre con el motor nuevo y que la app muestra sus eventos.
