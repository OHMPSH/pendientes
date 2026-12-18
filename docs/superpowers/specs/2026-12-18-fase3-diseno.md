# Pendientes Fase 3: diseño de la app de escritorio

Decisiones confirmadas por el usuario el 2026-12-18 (Q1–Q8, "Sí a todo").

## Qué es
Una app de escritorio con Tauri v2, Svelte 5 y TypeScript. Muestra y maneja lo que el motor guarda en la base de datos. **La app no revisa correo**: eso lo sigue haciendo `motor.exe` desde la tarea programada, aunque la app esté cerrada. **La app no notifica**: notifica el motor (Windows y ntfy).

## Etapas
1. **3a, diseño con datos de ejemplo.** Se construye toda la interfaz con datos inventados realistas, se ve en el navegador (Vite) y en la ventana de Tauri, y se espera la revisión del usuario. No toca la base de datos real.
2. **3b, conexión.** Comandos de Tauri que leen y escriben en SQLite a través de `pendientes-core`. También bandeja, arranque con Windows, una sola instancia y apertura programada.

## Estructura
- `app/`: proyecto Vite + Svelte 5 + TypeScript. La CLI `@tauri-apps/cli` va como dependencia de desarrollo, sin instalación global.
  - `app/src/lib/api.ts`: única puerta a los datos.
    - Dentro de Tauri llama a `invoke`.
    - En el navegador usa `app/src/lib/ejemplo.ts`. Así el diseño siempre se puede revisar sin tocar datos reales.
  - `app/src/lib/tipos.ts`: tipos compartidos (Vacante, Pendiente, Evento, Resumen, Ajustes).
  - `app/src/pantallas/`: Inicio, Postulaciones, Pendientes, PorRevisar, Ajustes. Un archivo por pantalla.
  - `app/src/componentes/`: barra lateral, tarjeta, chip de estado, tabla, panel de detalle, campo, botón. Archivos pequeños.
  - `app/src/estilo/`: tokens (colores, radios, sombras, espacios, tipografía) y temas oscuro y claro.
- `app/src-tauri/`: crate `pendientes-app`, miembro del workspace. Usa `pendientes-core` para los datos.

## Interfaz
- **Barra lateral** con iconos: Inicio, Postulaciones, Pendientes, Por revisar (con contador) y Ajustes. El Calendario se agrega en la Fase 4.
- **Estilo**:
  - Moderno y sobrio, inspirado en Discord y en las apps de Apple.
  - Oscuro por defecto, con tema claro.
  - Esquinas redondeadas, tarjetas con sombra suave y mucho aire.
  - Letra Segoe UI Variable (la del sistema).
  - Animaciones sutiles que respetan "reducir movimiento".
- **Inicio**:
  - Saludo y fecha.
  - Contadores: activas, en proceso, finalistas y cerradas.
  - Tarjetas "Hoy": evaluaciones pendientes, pendientes vencidos y cambios de estado recientes.
  - Correos por revisar.
- **Postulaciones**:
  - Tabla con búsqueda, filtros por plataforma y por estado, y chips de color por estado.
  - Al hacer clic se abre un panel de detalle: lugar, sueldo, lo que piden, notas e historial de cambios con fecha y origen (correo, manual o Excel).
- **Pendientes**:
  - Lista al estilo Recordatorios de Apple.
  - Permite agregar, marcar como hecho, poner fecha límite y prioridad.
  - Se guardan solo en la base de datos.
- **Por revisar**:
  - Cada correo aparece con hasta 3 filas sugeridas.
  - Botones "Es esta" (asignar) y "Descartar", que hacen lo mismo que `motor asignar` y `motor descartar`.
  - Un cierre muestra antes qué se escribirá en el Excel.
- **Ajustes**:
  - Botones "Revisar ahora" (lanza `motor.exe run`) y "Abrir Excel".
  - Hora del resumen diario (7:30 por defecto).
  - Ruta del Excel y tema de ntfy (solo lectura en 3b; se editan en config.toml).
  - Tema oscuro o claro.
  - Arrancar con Windows.

## Comportamiento de la ventana (3b)
- Arranca con Windows directo en la bandeja, sin ventana.
- Al cerrar la ventana se **destruye** el webview y queda solo el icono de la bandeja. El icono vuelve a crear la ventana.
- Solo puede haber una copia abierta. Abrir otra copia muestra la que ya existe.
- A la hora configurada se abre sola en Inicio. Lo hace un hilo que duerme hasta la siguiente hora, sin sondeo.

## Restricciones
- El Excel no cambia salvo los cierres. La app no tiene "Exportar Excel".
- Sin IA, sin dependencias pesadas de interfaz y sin librerías de componentes.
- Tauri puede traer tokio internamente; nuestro código no lo usa.
- Nada de datos personales en el repo. `ejemplo.ts` usa empresas y puestos inventados.
