# Varias cuentas de Gmail y correo personal: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** El motor lee la cuenta de trabajo y las cuentas personales que conectes, y de los correos personales saca pagos, paquetes, citas y avisos de seguridad con reglas.

**Architecture:**
- Las reglas ganan campos opcionales: categoría, importante, datos extraídos y fecha límite.
- La corrida recorre una lista de cuentas, cada una con su fuente de correo y su propio punto de partida. Si una cuenta falla, las demás siguen.
- El motor conecta cuentas con `users/me/profile`, sin pedir el correo.
- La app conecta y quita cuentas llamando a `motor.exe` y al Credential Manager.

**Tech Stack:** Rust 2024 (pendientes-core, motor, pendientes-app), rusqlite, regex, chrono, ureq, keyring; Svelte 5 + TypeScript.

**Spec:** `docs/superpowers/specs/2026-12-18-varias-cuentas-diseno.md`

## Global Constraints
- "Sin IA, sin LLMs ni servicios de terceros que decidan: toda la lógica es por reglas configurables (`reglas.toml`)."
- "Nunca guardar contraseñas ni tokens en el repo: usar `keyring` (Credential Manager de Windows)."
- Permisos de Google sin cambios: `gmail.readonly` y `calendar.readonly`. Nada escribe en Gmail.
- El Excel queda EXACTAMENTE igual salvo los cierres de postulaciones; esta etapa no toca `excel/`.
- Comentarios en español; archivos pequeños; sin placeholders; sin tokio en nuestro código.
- Código solo de Windows dentro de `#[cfg(windows)]`.
- Textos para el usuario en español llano, sin MAYÚSCULAS de etiqueta, sin "·" ni "→".
- Nada de datos personales en el repo: los correos de ejemplo de las pruebas son inventados.
- Commits terminan con `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus
1. **Sesión caducada en una cuenta personal.** Las demás cuentas se procesan, el aviso de Windows dice cuál cuenta y la app la marca "Sin sesión". Pruebas: Task 3 (`falla_una_cuenta_y_la_otra_sigue`) y Task 6 (DTO con `sesion`).
2. **Primera corrida de una cuenta personal con miles de correos.** Solo 30 días y sin Promociones, Social ni Foros. Pruebas: Task 3 (`personal_primera_vez_30_dias`) y Task 4 (`consulta_lista_personal_excluye_categorias`).
3. **Fechas ambiguas como "01/02/2027".** Se leen como día/mes (México): 1 de febrero. Prueba: Task 1 (`fecha_con_diagonales_es_dia_mes`).
4. **Volver a conectar una cuenta ya conectada.** No se duplica, se reactiva y conserva su nombre. Prueba: Task 2 (`asegurar_cuenta_reactiva_sin_duplicar`).
5. **Una regla personal que se queda con un correo de postulación** (por ejemplo "Recordatorio de entrevista"). Las reglas de postulaciones van primero en `reglas.toml`. Prueba: Task 5 (`entrevista_sigue_siendo_postulacion`).

---

### Task 1: Reglas con categoría, datos extraídos y fecha límite

**Files:**
- Modify: `crates/core/src/reglas/definicion.rs`, `crates/core/src/reglas/motor.rs`, `crates/core/src/reglas/mod.rs`, `crates/core/src/modelo.rs`, `crates/core/src/texto.rs`
- Create: `crates/core/src/reglas/fechas.rs` (con sus pruebas unitarias)
- Test: `crates/core/tests/reglas_personales.rs` (TOML en línea, no el `reglas.toml` real)

**Interfaces:**
- Produces:
  - `modelo::Categoria { Postulacion, Pago, Paquete, Cita, Seguridad }` con `desde_texto(&str) -> Option<Categoria>` y `como_texto(self) -> &'static str`. Los textos son `"postulacion" | "pago" | "paquete" | "cita" | "seguridad"`, iguales a `Categoria` de `app/src/lib/tipos.ts`.
  - `reglas::DatoExtraido { etiqueta: String, valor: String }` (Serialize, para guardarlo como JSON `[{etiqueta, valor}]`).
  - `Coincidencia` gana tres grupos de campos:
    - `categoria: Categoria` e `importante: bool`;
    - `datos: Vec<DatoExtraido>`;
    - `limite: Option<chrono::NaiveDate>`.
  - `reglas::fechas::leer_fecha(texto: &str, referencia: NaiveDate) -> Option<NaiveDate>`.
  - `texto::buscar_en_original(re: &Regex, texto: &str, grupo: &str) -> Option<String>`.

- [ ] **Step 1: Write the failing tests** in `reglas_personales.rs`. Use a helper `correo(remitente, asunto, cuerpo, fecha_iso)` that sets `CorreoEntrante.fecha` from the date.
  - `categoria_e_importante_se_copian`: given a rule with `categoria = "pago"` and `importante = true`, the match has `categoria == Categoria::Pago` and `importante`.
  - `sin_categoria_es_postulacion`: an existing-style rule gives `Categoria::Postulacion` and `!importante`.
  - `extraer_conserva_mayusculas`:
    - rule: `[[regla.extraer]] etiqueta = "Guía", campo = "cuerpo", patron = 'numero de guia:\s*(?P<valor>\w+)'`;
    - body: `"Tu Número de guía: 7H2K9QX llega mañana"`;
    - expected: `datos == [DatoExtraido { etiqueta: "Guía", valor: "7H2K9QX" }]`.
  - `extraer_monto_del_asunto`: pattern `'pago minimo de (?P<valor>\$[\d,.]+)'` on subject `"Tu Pago mínimo de $1,150.00 vence pronto"` gives valor `"$1,150.00"`.
  - `limite_desde_cuerpo`: `limite = { campo = "cuerpo", patron = 'fecha limite de pago:?\s*(?P<fecha>.+)' }` on body line `"Fecha límite de pago: 5 de enero de 2027"` gives `limite == 2027-01-05`.
  - `necesita_cuerpo_si_extrae_del_cuerpo`: a rule with only `remitentes` plus a body `extraer` makes `necesita_cuerpo` true for that sender.
  - Validation errors. Each message names the rule id:
    - `categoria = "compras"` gives "categoría desconocida";
    - an `extraer` without `(?P<valor>` gives "necesita el grupo (?P<valor>…)";
    - a `limite` without `(?P<fecha>` gives "necesita el grupo (?P<fecha>…)";
    - `estado` together with `categoria` gives "estado solo en reglas de postulaciones".
- [ ] **Step 2: Write the failing unit tests in `fechas.rs`**
  - `formatos`. Table of (texto, referencia 2026-12-20, esperado):
    - `"5 de enero de 2027"` gives 2027-01-05;
    - `"15 ene 2027"` gives 2027-01-15;
    - `"15/01/2027"` gives 2027-01-15;
    - `"15/01/27"` gives 2027-01-15;
    - `"2027-01-15"` gives 2027-01-15;
    - `"vence el 3 de sept."` gives 2027-09-03;
    - `"sin fecha"` gives None;
    - `"31/02/2027"` gives None.
  - `fecha_con_diagonales_es_dia_mes`: `"01/02/2027"` gives 2027-02-01.
  - `sin_anio_mas_de_30_dias_atras_pasa_al_siguiente`: `"5 de enero"` with reference 2026-12-20 gives 2027-01-05.
  - `sin_anio_dentro_de_30_dias_se_queda`: `"10 de diciembre"` with reference 2026-12-20 gives 2026-12-10.
- [ ] **Step 3: Run them and see them fail.** Run `cargo test -p pendientes-core --test reglas_personales` and `cargo test -p pendientes-core fechas`. Expected: compile errors (missing types and fields).
- [ ] **Step 4: Implement**
  - **`definicion.rs`** adds these fields to `ReglaToml`: `categoria: Option<String>`, `importante: bool` (default), `extraer: Vec<ExtraerToml>` (default; `ExtraerToml { etiqueta, campo, patron }` with `deny_unknown_fields`) and `limite: Option<CapturaToml>`.
  - **`fechas.rs`**:
    - First run `simplificar` on the text. Then look for the first match of, in this order: `yyyy-mm-dd`; `dd/mm/yyyy` or `dd/mm/yy`; `d [de] mes [[de] yyyy]`.
    - Month names are full or abbreviated (`ene feb mar abr may jun jul ago sep sept oct nov dic`), with an optional period.
    - Two-digit years mean 20yy.
    - Invalid dates give None.
    - Without a year, use the reference year; if the result is more than 30 days before the reference, add one year.
  - **`texto::buscar_en_original`**:
    - Fold the text one character at a time: lowercase (first char of `to_lowercase`) plus `sin_acento`. Every character maps to exactly one, so offsets line up.
    - Run `re` on the folded text.
    - Map the group's byte range to char indices, then back to the same char range of the original. Return it trimmed; empty gives None.
  - **`motor.rs`**:
    - Compile the new fields with the validations from Step 1.
    - `coincidencia()` fills `datos` (one per `extraer` that matched, in order) and `limite` (`leer_fecha` on the `fecha` group, with the email's local date as reference).
    - `necesita_cuerpo` also counts `extraer` and `limite` on the body.
  - **`mod.rs`** re-exports `DatoExtraido`.
  - Update the doc comment at the top of `reglas.toml`: describe `categoria`, `importante`, `extraer` and `limite` in the same style as the other fields.
- [ ] **Step 5: Run `cargo test -p pendientes-core`.** Expected: all pass, including the existing `tests/reglas.rs`.
- [ ] **Step 6: Commit.** Message: `Reglas: categoría, importante, datos extraídos y fecha límite`.

### Task 2: Base de datos para varias cuentas y correo personal

**Files:**
- Create: `crates/core/src/db/sql/005_cuentas_activas.sql`
- Modify: `crates/core/src/db/mod.rs`, `crates/core/src/db/cuentas.rs`, `crates/core/src/db/eventos.rs`, `crates/core/src/db/pendientes.rs`, `crates/core/src/corrida.rs` (callers only), `crates/core/tests/db.rs`, `crates/core/tests/db_personal.rs`

**Interfaces:**
- Produces:
  - Migration 5: `ALTER TABLE cuentas ADD COLUMN activa INTEGER NOT NULL DEFAULT 1;`.
  - `Cuenta` gains `activa: bool`.
  - Account methods:
    - `Db::cuentas_activas() -> Resultado<Vec<Cuenta>>`;
    - `Db::asegurar_cuenta(nombre, correo, color) -> Resultado<i64>`: inserts, or reactivates an existing account without renaming it;
    - `Db::renombrar_cuenta(correo: &str, nombre: &str) -> Resultado<()>`;
    - `Db::quitar_cuenta(correo: &str) -> Resultado<()>`: sets `activa = 0`; `Error::NoExiste` if missing;
    - `Db::siguiente_nombre_personal() -> Resultado<String>`: "Personal", then "Personal 2", "Personal 3"…, counting accounts whose name starts with "Personal".
  - `NuevoEvento` gains:
    - `cuenta_id: Option<i64>` and `categoria: String`;
    - `datos: String` (JSON);
    - `limite: Option<String>` (`YYYY-MM-DD`) and `importante: bool`.
  - `PendienteCorreo<'a> { titulo: &'a str, notas: &'a str, vacante_id: Option<i64>, evento_id: Option<i64>, prioridad: u8, lista: &'a str, fecha_limite: Option<String> }`. It is used by `Db::crear_pendiente(&self, p: &PendienteCorreo, ahora: i64) -> Resultado<i64>`, which replaces the positional signature.
  - `Db::remitentes_sin_regla(desde: i64, limite: usize) -> Resultado<Vec<(String, i64)>>`: senders with `resultado = 'sin_regla'` and `fecha >= desde`, grouped by the address inside `<…>` (the whole sender if it has none), most frequent first.

- [ ] **Step 1: Write the failing tests** in `db_personal.rs`:
  - `asegurar_cuenta_reactiva_sin_duplicar`: insert "Personal"/a@x.com, `quitar_cuenta("a@x.com")`, then `asegurar_cuenta("Otro", "a@x.com", "")`. Same id, `activa`, name still "Personal", `cuentas().len() == 1`.
  - `quitar_cuenta_inexistente_es_error`: gives `Err(Error::NoExiste(_))`.
  - `nombres_personales_en_orden`: with Trabajo and Personal present, `siguiente_nombre_personal() == "Personal 2"`.
  - `cuentas_activas_excluye_quitadas`.
  - `evento_guarda_cuenta_categoria_datos_y_limite`: insert with `categoria "pago"`, `datos r#"[{"etiqueta":"Monto","valor":"$10"}]"#`, `limite Some("2027-01-05")` and `importante`. `correos()[0]` returns the same values.
  - `pendiente_de_correo_personal_con_fecha`: `crear_pendiente` with `lista "Personal"` and `fecha_limite Some("2027-01-05")` gives `pendientes()[0].lista == "Personal"` and `fecha_limite == Some("2027-01-05")`.
  - `remitentes_sin_regla_agrupa_por_direccion`: three `sin_regla` events, two from `"Banco <avisos@banco.mx>"` and one from `"tienda@x.com"`. Expected `[("avisos@banco.mx", 2), ("tienda@x.com", 1)]`.
  - Change every `version() == 4` assertion in `db.rs` and `db_personal.rs` to `5`.
- [ ] **Step 2: Run `cargo test -p pendientes-core --test db_personal`.** Expected: FAIL to compile.
- [ ] **Step 3: Implement.** Write the migration and register it in `db/mod.rs`. Update `insertar_evento` and `crear_pendiente`. Change every existing caller (`corrida.rs` and anything `grep -rn crear_pendiente crates` finds) to the new signatures, with `lista "Trabajo"`, `categoria "postulacion"`, `datos "[]"`, `cuenta_id None`.
- [ ] **Step 4: Run `cargo test -p pendientes-core`.** Expected: all pass.
- [ ] **Step 5: Commit.** Message: `Base: cuentas activas, correo con categoría y datos, pendientes con lista y fecha`.

### Task 3: Corrida con varias cuentas

**Files:**
- Modify: `crates/core/src/corrida.rs`, `crates/core/tests/corrida.rs`, `crates/core/tests/comun/mod.rs`

**Interfaces:**
- Consumes:
  - Task 1: the new `Coincidencia` fields and `Categoria`.
  - Task 2: `NuevoEvento`, `PendienteCorreo`, `Cuenta`.
- Produces:
  - `pub struct CuentaFuente<'a> { pub cuenta: Cuenta, pub trabajo: bool, pub fuente: &'a mut dyn FuenteCorreo }`.
  - `pub fn ejecutar(cfg: &Config, db: &Db, reglas: &MotorReglas, cuentas: &mut [CuentaFuente], errores_previos: Vec<String>, ahora: i64) -> Resultado<ResumenCorrida>`.
  - `ResumenCorrida` gains `sin_sesion: Vec<String>`: names of the accounts whose source returned `Error::SinSesion` during the run.
  - Constants: `DIAS_PERSONAL: i64 = 30`; per-account cursor key `format!("ultima_corrida_ok:{correo}")`. The old key `ultima_corrida_ok` is only a fallback for the work account.

- [ ] **Step 1: Write the failing tests** in `corrida.rs`. Adapt `FuenteFalsa` so it records the `desde` it receives and can fail on `listar_desde` with a given error.
  - `dos_cuentas_se_procesan_con_su_cuenta_id`: one email per account. Each event has its own account's `cuenta_id`.
  - `falla_una_cuenta_y_la_otra_sigue`:
    - setup: the personal source fails with `Error::SinSesion`;
    - the work account's events are stored;
    - `resumen.sin_sesion == ["Personal"]`;
    - the run is saved as `"parcial"`;
    - `meta_leer("ultima_corrida_ok:personal@x.com")` is None.
  - `cursor_por_cuenta`: two runs at `t1` and `t2`. On the second run each source received `desde == t1 - 24*3600`.
  - `trabajo_usa_la_clave_vieja_la_primera_vez`: with `ultima_corrida_ok = t0` in `meta`, the work source receives `t0 - 24*3600`.
  - `personal_primera_vez_30_dias`: the personal source receives `ahora - 30*24*3600`.
  - `correo_personal_crea_pendiente_en_personal_con_limite`:
    - setup: a rule with `categoria = "pago"`, a `limite` and `pendiente = "Pagar {asunto}"`;
    - the event has `categoria "pago"`;
    - the pendiente is in list "Personal" with the extracted date and priority 2.
  - `errores_previos_dejan_la_corrida_parcial`: `errores_previos = ["Personal: sin sesión"]` saves the run as `"parcial"` with that text in `detalle`.
  - Update the existing tests to the new signature with a helper in `comun` that wraps one work account.
- [ ] **Step 2: Run `cargo test -p pendientes-core --test corrida`.** Expected: FAIL to compile.
- [ ] **Step 3: Implement.**
  - Sync the Excel first, as today.
  - Then, for each account:
    - compute `desde`;
    - process its emails (save `cuenta_id`; categoria, importante and limite from the first non-ignoring match; `datos` from all matches);
    - on error from the source, push `"{nombre}: {error}"` to `errores` (and the name to `sin_sesion` if it is `SinSesion`), keep its cursor and move to the next account;
    - write the account's cursor only when it finished without error.
  - Apply the Excel closures once at the end.
  - Pendientes from non-postulation emails go to list `"Personal"` with `fecha_limite = limite` and priority 2 (3 if the warning is urgent).
- [ ] **Step 4: Run `cargo test -p pendientes-core`.** Expected: all pass.
- [ ] **Step 5: Commit.** Message: `Corrida: varias cuentas, cada una con su punto de partida`.

### Task 4: Motor y Gmail para conectar y revisar varias cuentas

**Files:**
- Modify: `crates/core/src/correo/gmail.rs`, `crates/core/src/correo/oauth.rs`, `crates/motor/src/main.rs`, `crates/motor/src/comandos.rs`
- Create: `crates/motor/src/cuentas.rs` (login, cuentas, logout, sin-regla)

**Interfaces:**
- Consumes:
  - Task 2: account methods and `remitentes_sin_regla`.
  - Task 3: `ejecutar` and `CuentaFuente`.
- Produces:
  - `Gmail::conectar(google: &ConfigGoogle, refresh: String, excluir_categorias: bool) -> Resultado<Gmail>`.
  - `Gmail::perfil(&mut self) -> Resultado<String>`: the account's email.
  - Pure functions: `gmail::consulta_lista(desde: i64, excluir_categorias: bool) -> String` and `gmail::correo_de_perfil(r: &Value) -> Option<String>`.
  - `oauth::extraer_codigo` returns `Error::Google(ACCESO_DENEGADO)` when the redirect carries `error=access_denied`. `ACCESO_DENEGADO = "Google rechazó el acceso. Si tu proyecto de Google Cloud está en modo de prueba, agrega esta cuenta como usuario de prueba en la pantalla de consentimiento."`
  - Commands: `motor login [--nombre TEXTO]`, `motor cuentas`, `motor logout [correo]`, `motor sin-regla [días]`.
  - Account colors, assigned in order of creation: `["#b7a6d9", "#c9a9b4", "#9fb4c7", "#d8c3a5", "#8fa9c9"]`. The work account always gets the first one.

- [ ] **Step 1: Write the failing unit tests**
  - In `gmail.rs`:
    - `consulta_lista_trabajo_lee_todo`: `consulta_lista(100, false) == "after:100"`;
    - `consulta_lista_personal_excluye_categorias`: `consulta_lista(100, true) == "after:100 -category:promotions -category:social -category:forums"`;
    - `perfil_da_el_correo`: `correo_de_perfil(&json!({"emailAddress":"a@x.com"})) == Some("a@x.com")`.
  - In `oauth.rs`, `acceso_denegado_explica_usuarios_de_prueba`: `"GET /?error=access_denied&state=xyz HTTP/1.1"` with state `xyz` gives `Err(Error::Google(m))` where `m == ACCESO_DENEGADO`.
- [ ] **Step 2: Run `cargo test -p pendientes-core gmail oauth`.** Expected: FAIL.
- [ ] **Step 3: Implement the core changes** (`consulta_lista`, `perfil`, `conectar` with the flag, `access_denied`).
- [ ] **Step 4: Implement the motor.**
  - **`login`**:
    1. Start the OAuth sign-in.
    2. Connect with the new token and read `perfil()`.
    3. The account is the work account if its email equals `cfg.google.correo` (case-insensitive).
    4. The name is `--nombre`; otherwise "Trabajo" for a new work account, `siguiente_nombre_personal()` for a new personal one, or the existing name.
    5. Save the token under the email, then `asegurar_cuenta`, plus `renombrar_cuenta` if `--nombre` was given.
    6. Print `Cuenta conectada: {nombre} ({correo}).`
  - **`run`**:
    - Call `asegurar_cuenta("Trabajo", cfg.google.correo, colores[0])`, so an install from phase 1 keeps working.
    - For each active account: read the token. If there is none, or connecting gives `SinSesion`, push `"{nombre}: sin sesión"` to `errores_previos` and show `notificar::mostrar("Pendientes", "La sesión de {nombre} caducó. Conéctala de nuevo en Ajustes.")`.
    - Call `ejecutar` with the accounts that connected.
    - Show the same notice for each name in `resumen.sin_sesion`.
    - If no account connected at all, return `Error::SinSesion` as today.
  - **`cuentas`**: print one line per account: name, email, "con sesión" or "sin sesión (motor login)", "quitada" if inactive, and its last check from the `ultima_corrida_ok:{correo}` key as a local date.
  - **`logout [correo]`**: default is `cfg.google.correo`. Delete the token, then `quitar_cuenta` (if the account is not in the table, print that and still delete the token).
  - **`sin-regla [días]`**: default 30. Print the 20 most frequent senders as `"{n:>4}  {remitente}"`, plus a closing line: "Agrega reglas para los que te interesen en reglas.toml."
  - `main.rs`: collect extra args for `login` (`--nombre X`), `logout`, `sin-regla`. Update `AYUDA` and the doc comment.
  - `estado`: replace the single "Sesión de Google" line with the `cuentas` summary.
- [ ] **Step 5: Run `cargo test` and `cargo clippy --all-targets`.** Expected: all pass, no warnings.
- [ ] **Step 6: Commit.** Message: `Motor: conectar y revisar varias cuentas de Gmail`.

### Task 5: Reglas iniciales de correo personal

**Files:**
- Modify: `reglas.toml` (new section at the END, after every postulation rule; the "código de verificación" ignore rule goes in the ignore section at the top)
- Test: `crates/core/tests/reglas.rs` (uses the real `reglas.toml`)

**Interfaces:**
- Consumes: Task 1 fields.
- Rule ids:
  - `pago-estado-de-cuenta`, `pago-recibo`;
  - `paquete-envio`, `paquete-entregado`;
  - `cita-confirmacion`, `cita-invitacion`;
  - `seguridad-inicio-sesion`;
  - `ignorar-codigos`.
- Phrases and senders: the ones listed in the spec under "Reglas iniciales". Payments are `importante`, with `Monto` (pattern on "pago minimo" / "total a pagar"), a deadline ("fecha limite de pago" / "pagar antes del") and `pendiente = "Pagar: {asunto}"`. Security is `importante` with `aviso = "urgente"`.

- [ ] **Step 1: Write the failing tests** in `reglas.rs`. All emails are invented.
  - `estado_de_cuenta_es_pago_con_monto_y_limite`:
    - email: from `"Banco Ejemplo <avisos@bancoejemplo.mx>"`, subject `"Tu estado de cuenta de diciembre"`, body with `"Pago mínimo: $1,150.00"` and `"Fecha límite de pago: 5 de enero de 2027"`;
    - expected: `categoria Pago`, `importante`, `datos` has `Monto "$1,150.00"`, `limite 2027-01-05`, `pendiente Some("Pagar: Tu estado de cuenta de diciembre")`.
  - `paquete_en_camino_con_guia`: from `"Mercado Libre <envios@mercadolibre.com.mx>"`, subject `"Tu paquete está en camino"`, body `"Número de guía: 7H2K9QX"`. Expected: `Paquete` with `Guía "7H2K9QX"`.
  - `paquete_entregado`: from `"DHL <noreply@dhl.com>"`, subject `"Tu envío fue entregado"`. Expected: `Paquete`.
  - `alerta_de_inicio_de_sesion_es_urgente`: from `"Google <no-reply@accounts.google.com>"`, subject `"Alerta de seguridad"`. Expected: `Seguridad`, `importante`, `aviso Urgente`.
  - `codigo_de_verificacion_se_ignora`: subject `"Tu código de verificación es 123456"` gives `ignorar`.
  - `invitacion_de_calendario_es_cita`: from `"calendar-notification@google.com"`, subject `"Invitación: Dentista el vie 8 ene 2027"`. Expected: `Cita` with `limite 2027-01-08`.
  - `entrevista_sigue_siendo_postulacion`: from `"Reclutamiento <rh@empresa.mx>"`, subject `"Recordatorio de entrevista para Ingeniero de Campo"`. The first match is `Postulacion` (the existing interview rule).
  - Every existing test in `reglas.rs` still passes unchanged.
- [ ] **Step 2: Run `cargo test -p pendientes-core --test reglas`.** Expected: the new tests FAIL.
- [ ] **Step 3: Write the rules** in `reglas.toml`.
- [ ] **Step 4: Run `cargo test`.** Expected: all pass.
- [ ] **Step 5: Commit.** Message: `Reglas iniciales de pagos, paquetes, citas y seguridad`.

### Task 6: La app conecta, muestra y quita cuentas

**Files:**
- Modify:
  - Rust: `app/src-tauri/src/comandos/ajustes.rs`, `app/src-tauri/src/dto.rs`, `app/src-tauri/src/main.rs`;
  - TypeScript: `app/src/lib/tipos.ts`, `app/src/lib/api-tauri.ts`, `app/src/lib/api-ejemplo.ts`, `app/src/lib/api.ts`;
  - screen: `app/src/pantallas/Ajustes.svelte`.

**Interfaces:**
- Consumes:
  - Task 2: `cuentas_activas`, `quitar_cuenta`.
  - Task 4: `motor login`.
  - `secretos::leer_token` and `secretos::borrar_token`.
- Produces:
  - Tauri commands `conectar_cuenta() -> Result<(), String>` and `quitar_cuenta(correo: String) -> Result<(), String>`.
  - `conectar_cuenta` runs `motor.exe login` next to the app (`CREATE_NO_WINDOW` under `cfg(windows)`) and waits for it to finish. A non-zero exit gives `Err("No se conectó la cuenta. Si Google rechazó el acceso, revisa que la cuenta esté en los usuarios de prueba.")`.
  - `quitar_cuenta` refuses the work account with `Err("La cuenta de trabajo se quita con motor logout.")`. Otherwise it deletes the token, then calls `quitar_cuenta`.
  - DTO `Cuenta` (and `tipos.ts`) gains `sesion: boolean` (the token exists) and `trabajo: boolean`. `ajustes()` lists only active accounts.
  - `api.ts` exports `conectarCuenta()` and `quitarCuenta(correo)`. `api-ejemplo.ts` resolves both without changes and has sample accounts with `sesion` and `trabajo`.

- [ ] **Step 1: Write the failing test** in `dto.rs`, `cuenta_dto_marca_trabajo_y_sesion`: building the DTO from `Cuenta { correo: "a@x.com", .. }` with work email `"A@x.com"` and `sesion = false` gives `trabajo == true` and `sesion == false`.
- [ ] **Step 2: Run `cargo test -p pendientes-app`.** Expected: FAIL.
- [ ] **Step 3: Implement the commands and the DTO.** Register them in `main.rs`.
- [ ] **Step 4: Update Ajustes.**
  - **Each account row**:
    - color dot, name and email;
    - if `!sesion`, a "Sin sesión" chip and a "Conectar de nuevo" button (same command);
    - if `!trabajo`, a "Quitar" button that asks inline first: "¿Quitar {nombre}? Sus correos guardados se quedan." with "Quitar" and "Cancelar".
  - **"Conectar" button**:
    - while waiting it is disabled and the help text says "Termina el inicio de sesión en tu navegador.";
    - when it finishes, reload `ajustes()` and say "Cuenta conectada.";
    - remove the old "llega con la siguiente etapa" message.
  - Errors use the existing `mostrarError` toast.
- [ ] **Step 5: Check.** Run `npm --prefix app run check`: 0 errors. Run `cargo test -p pendientes-app` and `cargo clippy -p pendientes-app`: clean. Look at Ajustes in the browser preview (sample data) at 1440 and 940 px.
- [ ] **Step 6: Commit.** Message: `App: conectar, ver y quitar cuentas de Gmail`.

### Task 7: Prueba con tus cuentas reales y entrega

**Files:**
- Modify: `docs/superpowers/specs/2026-12-18-varias-cuentas-diseno.md` (state and measurements), `CLAUDE.md` (command list), `README.md` (how to connect accounts)

- [ ] **Step 1: Release build and backups.**
  - Run `cargo build --release -p motor` and `npx --prefix app tauri build --no-bundle`. Both binaries end up in `target/release/`.
  - Back up `%LOCALAPPDATA%\Pendientes\pendientes.db` as `pendientes-antes-cuentas.db`.
  - Back up `%APPDATA%\Pendientes\reglas.toml` as `reglas.antes-cuentas.toml`, then copy the repo's `reglas.toml` there.
- [ ] **Step 2: The user, if the Google Cloud project is in test mode, adds each personal account as a test user.** They do this themselves in the Google Cloud console; Claude only explains where.
- [ ] **Step 3: Connect a personal account from Ajustes,** then run `target\release\motor.exe run`.
  - Expected: `motor cuentas` shows both accounts "con sesión".
  - The Correo module shows the account's view with pagos, paquetes, citas or seguridad.
  - Postulaciones has the same numbers as before (209/33/8/1/3 or newer).
- [ ] **Step 4: Run `motor sin-regla`.**
  - Show the user the frequent senders.
  - With the user's OK, add phrases or senders for the ones that matter.
  - Rerun the Task 5 tests, copy `reglas.toml` to `%APPDATA%` again and run `motor run`.
- [ ] **Step 5: Token-expiry test.**
  - Delete the personal account's token by hand (`cmdkey /delete:` on the `pendientes-google` entry for that email, after the user's OK), then run `motor run`.
  - Expected: the Windows notice names the account, the run is "parcial", work emails are still processed and Ajustes shows "Sin sesión". Reconnect it from Ajustes.
- [ ] **Step 6: Update the spec, `CLAUDE.md` and `README.md`,** then push.
  - Commit message: `Varias cuentas terminada: documentación`.
  - Run `git push origin fase-1`, then wait for the user's review.
