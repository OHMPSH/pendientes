# Pendientes Fase 3: diseño de la app de escritorio

Decisiones confirmadas por el usuario el 2026-12-18 (Q1–Q8, "Sí a todo").

## Qué es
Una app de escritorio con Tauri v2, Svelte 5 y TypeScript. Muestra y maneja lo que el motor guarda en la base de datos. **La app no revisa correo**: eso lo sigue haciendo `motor.exe` desde la tarea programada, aunque la app esté cerrada. **La app no notifica**: notifica el motor (Windows y la app del teléfono).

## Etapas
1. **3a, diseño con datos de ejemplo.** Terminada. Se construye toda la interfaz con datos inventados realistas, se ve en el navegador (Vite) y en la ventana de Tauri, y se espera la revisión del usuario. No toca la base de datos real.
2. **3b, conexión.** Terminada el 2026-12-18. Comandos de Tauri que leen y escriben en SQLite a través de `pendientes-core`. También bandeja, arranque con Windows, una sola instancia y apertura programada.

## Estructura
- `app/`: proyecto Vite + Svelte 5 + TypeScript. La CLI `@tauri-apps/cli` va como dependencia de desarrollo, sin instalación global.
  - `app/src/lib/api.ts`: única puerta a los datos.
    - Dentro de Tauri llama a `invoke`.
    - En el navegador usa `app/src/lib/api-ejemplo.ts`. Así el diseño siempre se puede revisar sin tocar datos reales.
  - `app/src/lib/tipos.ts`: tipos compartidos (Vacante, Pendiente, Evento, Resumen, Ajustes).
  - `app/src/pantallas/`: un archivo por módulo (Hoy, Correo, Pendientes, Postulaciones, Deseos, Rutina, Calendario, Ajustes) y subvistas.
  - `app/src/componentes/`: barra lateral, tarjeta, chip de estado, tabla, panel de detalle, campo, botón. Archivos pequeños.
  - `app/src/estilo/`: tokens (radios, espacios, tipografía) y colores del tema oscuro.
- `app/src-tauri/`: crate `pendientes-app`, miembro del workspace. Usa `pendientes-core` para los datos.

## Cambio de alcance: centro personal
Decidido el 2026-12-18 tras ver el primer diseño ("sí a todo"). Pendientes deja de ser solo un seguimiento de postulaciones: es el centro personal donde se junta lo pendiente de todos los correos, las tareas, los deseos y la rutina. Postulaciones queda como un módulo más, sin cambios en sus reglas ni en el Excel.

Orden de trabajo:
1. Rediseño completo con datos de ejemplo de los 7 módulos (revisión del usuario).
2. Conexión de la app a SQLite.
3. Motor: varias cuentas de Gmail (cada una con su inicio de sesión, solo lectura) y reglas de las categorías personales.

## Interfaz
- **Solo tema oscuro.**
- **Estructura**:
  - Riel de iconos a la izquierda (como Discord): iconos de línea en cuadros grafito, el módulo abierto con tinte cobre, contadores en cobre y Ajustes abajo.
  - Barra secundaria (como Apple Music) con las vistas del módulo y sus contadores. En ventanas angostas se vuelve una fila de pestañas sobre el contenido.
  - Hoy y Ajustes ocupan todo el ancho, sin barra secundaria.
- **Estilo visual** (paleta aprobada el 2026-12-18, sin naranjas ni verdes):
  - Fondo negro puro `#000000`. Sin degradados difuminados.
  - Tarjetas `#121214` con borde `rgba(255,255,255,0.08)` y una muesca arriba a la derecha con el botón para abrir el módulo.
  - Superficies inactivas `#1C1C1E`.
  - Acento cobre rosado `#E08E79`: palomitas (con el icono en `#121214`), bordes activos y celdas llenas del mapa de constancia.
  - Hábitos cumplidos y elemento activo del menú con `#4A2B24` o el cobre al 13 %.
  - Texto `#F5F5F7` y secundario `#8E8E93`.
  - Iconos de línea delgada en cuadros grafito.
  - Letra Onest, incluida en la app (sin descargas).
  - Animaciones breves que respetan "reducir movimiento".
- **Módulos**:
  1. **Hoy**: saludo y mosaicos con datos vivos de cada módulo:
     - agenda del día;
     - pendientes para hoy (se marcan ahí mismo);
     - hábitos del día;
     - correo importante: pagos por vencer y paquetes;
     - embudo de postulaciones;
     - un deseo destacado.
  2. **Correo**: lo importante de todas las cuentas.
     - Vistas: Importante, Pagos, Paquetes, Citas, Seguridad, y una por cuenta.
     - Lista y detalle con el dato extraído (monto, fecha límite, estado del paquete).
     - Acciones "Crear pendiente" y "Marcar como atendido".
  3. **Pendientes**: estilo Recordatorios.
     - Vistas: Hoy, Programados, Todos, Prioridad alta, Hechos, más listas (Personal, Casa, Trabajo).
     - Cada pendiente dice su origen (correo, postulación o manual).
  4. **Postulaciones**: el módulo de la 3a.
     - Vistas: Resumen (embudo y cambios recientes), Activas, Todas, Por revisar.
  5. **Deseos**: mosaicos con portada de degradado y título (estilo playlists).
     - Tipos: comprar, viaje, aprender y meta.
     - Cada deseo tiene precio aproximado, enlace, prioridad y "cumplido".
     - Se muestra el total aproximado de lo que quieres comprar. No hay seguimiento de precios.
  6. **Rutina**: hábitos con días de la semana y hora opcional de recordatorio.
     - Se marcan cada día.
     - Muestra la racha y un mapa de constancia de las últimas 12 semanas.
  7. **Calendario**: vista de mes con eventos por calendario (Personal, Trabajo, Postulaciones) y lista de próximos. Los datos reales llegan en la Fase 4 (ICS).
- **Ajustes**:
  - Cuentas de correo conectadas.
  - "Revisar ahora" y "Abrir Excel".
  - Hora del resumen y avisos al celular.
  - Arrancar con Windows.

## Comportamiento de la ventana (3b)
- Arranca con Windows directo en la bandeja, sin ventana.
- Al cerrar la ventana se **destruye** el webview y queda solo el icono de la bandeja. El icono vuelve a crear la ventana.
- Solo puede haber una copia abierta. Abrir otra copia muestra la que ya existe.
- A la hora configurada se abre sola en Hoy. Lo hace un hilo que duerme hasta la siguiente hora, sin sondeo; guardar los ajustes lo despierta para recalcular.
- Medido en release (2026-12-18): con la ventana cerrada la app usa unos 31 MB (7 MB privados). Con la ventana abierta, WebView2 suma unos 250 MB privados. Tras 10 ciclos de abrir y cerrar, cerrada sigue en 33 MB (8 MB privados): no hay fuga.
- Si falta `config.toml` o la base, Hoy explica qué hacer (`motor login`) y la app no pide datos.
- `motor.exe` va en la misma carpeta que `pendientes-app.exe`: "Revisar ahora" lo busca ahí.

## Restricciones
- El Excel no cambia salvo los cierres. La app no tiene "Exportar Excel".
- Sin IA, sin dependencias pesadas de interfaz y sin librerías de componentes.
- Tauri puede traer tokio internamente; nuestro código no lo usa.
- Nada de datos personales en el repo. `api-ejemplo.ts` usa empresas y puestos inventados.
