# Pendientes — reglas del proyecto

Centro personal de seguimiento de postulaciones. Motor en Rust; app Tauri en la fase 3.

## Reglas generales
- Lenguaje: Rust estable (edición 2024). Sin IA, sin LLMs ni servicios de terceros que decidan:
  toda la lógica es por reglas configurables (`reglas.toml`).
  Única excepción, pedida por el usuario: el resumen del día (`resumen_dia.rs`) lo puede redactar
  Claude con el plan del usuario. Solo escribe texto, sin herramientas; no decide, marca ni guarda nada más.
  Es opcional: sin Claude se arma por reglas. Recibe los pagos de la semana con su monto; nunca el resto del presupuesto ni los correos de acceso.
- Prioridad #1: consumo mínimo de RAM y CPU. Perfil release con opt-level="z", lto=true,
  codegen-units=1, strip=true, panic="abort". Evitar tokio salvo donde Tauri lo exija.
- Varios módulos y archivos pequeños (nada de archivos gigantes). Comentarios en español.
- Código completo, sin placeholders ni TODOs vacíos.
- Nunca guardar contraseñas ni tokens en el repo: usar `keyring` (Credential Manager de Windows).
  `config.toml`, `*.db` y `*.xlsx` están en .gitignore.
- Pruebas para reglas, base de datos y Excel (`cargo test`).
- App solo para Windows (x86_64-pc-windows-msvc); el motor también corre en la Raspberry (aarch64):
  no introducir código que dependa solo de Windows fuera de `#[cfg(windows)]`.

## Excel del usuario (crítico)
- El Excel debe quedar EXACTAMENTE igual. La hoja `Datos` es la fuente: A "¿Sigue activa?",
  I "Estado", J "Notas". `Vacantes` y `Resumen` se calculan con fórmulas.
- El motor solo modifica filas de postulaciones perdidas (A="No", I=Finalizado/Rechazado,
  J agrega nota). Nunca agrega filas. Nunca regenera el archivo: edita el XML de `Datos`
  y copia el resto del ZIP en crudo.
- Estados válidos: Postulado, Postulado (antes), Solicitado, CV Visto, En proceso,
  Test pendiente, Finalista, Finalizado, Rechazado.

## Comandos
- `cargo test` — todas las pruebas.
- `despliegue/windows/limpiar-compilaciones.ps1` — borra las compilaciones de prueba de más de 24 horas. Los otros scripts ya la llaman;
  correrla también después de `cargo test`. Una copia del repo limpia solo su propio `target`.
- `cargo build --release -p motor` — binario `target/release/motor.exe`.
- `despliegue/windows/crear-instalador.ps1` — instalador (app + motor) en `target/release/bundle/nsis/`.
- `despliegue/windows/probar.ps1` — app de prueba sin instalar, con copia de los datos en `target/prueba`
  (`PENDIENTES_PRUEBA`); se actualiza sola. Cada cambio se prueba ahí antes de generar instalador.
- `motor login [--nombre X]` · `motor cuentas` · `motor logout [correo]` · `motor sin-regla [días]`
  · `motor run` · `motor estado` · `motor excel` · `motor reprocesar` · `motor revisar`
  · `motor asignar <#> <fila>` · `motor descartar <#>` · `motor probar-aviso` · `motor mcp`.
- Varias cuentas de Gmail: la de `[google].correo` es la de trabajo (postulaciones y Excel);
  las demás son personales (pagos, paquetes, citas, seguridad). Un token por cuenta en keyring.
- Las recomendaciones de vacantes (alertas de Indeed, LinkedIn, OCC, Computrabajo) nunca se muestran: solo interesan
  las postulaciones que hizo el usuario.
- Modo de Postulaciones (Ajustes, `trabajo.rs`): en «Tengo trabajo» solo se ven y avisan las postulaciones cuyo
  «Sueldo mensual» del Excel supera el monto elegido. Los cierres se siguen escribiendo en el Excel.
- Postulaciones sin respuesta (`plazo.rs`): pasados los días elegidos en Ajustes (30; 0 = nunca) sin ningún correo,
  `motor run` las pasa a Rechazado y lo anota en el Excel. No corre si falló el correo de la cuenta de trabajo.
- Los correos que ya se abrieron en Gmail se marcan leídos en cada corrida y salen del resumen del día.
- Resumen automático (`horario.rs`): `motor run` lo hace a las horas de Ajustes (7:00, 13:00 y 21:00) y avisa en la laptop y en el teléfono, una vez por hora
  elegida aunque lo haga más de una computadora.
- Resumen del día: explicación corta de lo importante (sin publicidad ni redes), por prioridad, y, abajo, puntos que se despliegan. Los pagos los agrega
  `resumen_dia::con_pagos` por reglas (7 días antes, 1 día antes y ese día), con su monto, no Claude: él solo los conoce para no repetirlos. Cada parte y cada punto
  llevan los id de sus correos para quitarse al abrirlos.
- Calendario: `motor run` lee Google Calendar (solo lectura) de cada cuenta después de su correo.
  El grupo y la visibilidad se eligen en Ajustes; ninguna corrida los cambia.

- Claude: `motor mcp` es un servidor MCP por stdin/stdout, solo lectura (`crates/core/src/mcp.rs`).
  No decide ni escribe nada; oculta los correos con códigos de acceso.
- Los correos se abren en Gmail con el navegador de `[enlaces].navegador` o el predeterminado.

- Presupuesto: montos en centavos (`db/presupuesto.rs`, `db/cobros.rs`). `motor run` pasa al historial
  los cobros que ya ocurrieron y avisa antes de cada uno, con su monto.

- Raspberry (`crates/core/src/raspberry/`): con `[raspberry]` en config.toml la base principal está allá y la laptop
  tiene una copia. En la app todo cambio del usuario va con `Estado::cambiar` (puede correr más de una vez); `con` es
  para leer. Sin conexión la laptop trabaja sola y anota solo lo del usuario en `cambios_laptop`, que se junta al volver.
  Una tabla nueva necesita su identidad en `db/juntar.rs`. Laptop y Raspberry deben tener la misma versión.
- Fuera de casa (`raspberry/ssh.rs`): primero la IP de casa (`destino`) y, si no contesta, la de Tailscale (`fuera`), con la misma clave de equipo.
  Una orden que pudo haber corrido nunca se repite por la otra dirección. Tailscale en la laptop es solo para el Home Lab: sin DNS, rutas ni nodo de salida.
- Al juntar, lo mismo anotado en la laptop y en el teléfono queda una sola vez (`gemela` en `db/juntar.rs`); los movimientos de dinero nunca se funden.
- Sección «Raspberry» de la app (`raspberry/monitoreo.rs`): lee por SSH lo que ella anota en `~/monitoreo` (muestras cada 5 min,
  eventos y el reporte de las 8:50). Solo lectura; esos archivos los escribe otro programa, fuera de este repo.
- Fallas de la Raspberry (`raspberry/fallas.rs`): su monitoreo decide qué es una falla y la escribe en `~/monitoreo/fallas.json`
  (versión 1); `motor aviso-falla <id>` la guarda y la manda al teléfono una sola vez. Nunca se avisa si todo está bien ni cuando se arregla.
  Si falla, el monitoreo usa `motor aviso-directo <id> <título> <cuerpo>` (solo abre `telefono.db`), y si el motor está dañado, `/usr/local/bin/motor-anterior`, que guarda `instalar.sh`.
- Teléfono (`crates/core/src/telefono/`): página web en la Raspberry detrás de Nginx y Tailscale Funnel. Nunca manda
  el texto de los correos, no guarda cambios sin conexión, solo usa Claude con el botón «Actualizar» (`pendientes-pedido.path`) y solo contesta a teléfonos vinculados (`telefono.db`, solo huellas de las llaves).
  Presupuesto (`dinero.rs`, `web/presupuesto.js`): viaja solo el mes y lo ya sumado; desde ahí se anotan movimientos y abonos, lo demás se edita en la laptop.
  Notificaciones (`avisos/push.rs`, `web/avisos.js`): Web Push cifrado, con montos y sin nada encendido en el teléfono. La firma y los destinos están en `telefono.db`;
  la laptop guarda una copia en el Credential Manager (`motor avisos-telefono`) para avisar si no está la Raspberry. Si la página pública contesta, la Raspberry está bien y avisa ella.
  Funnel apunta a 127.0.0.1:8444, nunca al 443 de la casa. Órdenes: `motor vincular-telefono|telefonos|desvincular-telefono [#]`.
- `motor revisar-ahora|sincronizar|estrenar-raspberry` (laptop) · `redactar|intercambiar|claude` (Raspberry).

## Documentos
- Diseño: `docs/superpowers/specs/` · Planes: `docs/superpowers/plans/`.
