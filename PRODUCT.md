# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Una sola persona: el dueño del proyecto. Lo usa en su PC con Windows, en la mañana (resumen del día a las 7:30) y en ratos durante el día para revisar qué hay pendiente.

## Product Purpose
Centro personal que junta en un solo lugar lo pendiente de todos sus correos (pagos, paquetes, citas, seguridad y postulaciones), sus tareas, deseos, rutina y calendario. Éxito: abrirlo y saber en segundos qué toca hoy, sin revisar cada bandeja.

## Positioning
Todo se decide con reglas propias y configurables (`reglas.toml`), sin IA ni servicios de terceros, en local y gratis. Las postulaciones actualizan su Excel de seguimiento sin alterarlo.

## Operating Context
Un motor en Rust revisa Gmail cada media hora (tarea programada) y guarda en SQLite; la app de escritorio (Tauri + Svelte) solo lee y escribe esa base. Avisos urgentes a la app del teléfono. El Excel de vacantes es la fuente de las postulaciones.

## Capabilities and Constraints
- Módulos: Hoy, Correo, Pendientes, Postulaciones, Deseos, Rutina, Calendario, Ajustes.
- Varias cuentas de Gmail, solo lectura. Categorías: pagos, paquetes, citas, seguridad, postulaciones.
- Prioridad: consumo mínimo de RAM y CPU. Solo Windows por ahora.
- El Excel solo cambia en cierres (Datos!A, I, J). Nunca se agregan filas.
- Estados de postulación: Postulado, Postulado (antes), Solicitado, CV Visto, En proceso, Test pendiente, Finalista, Finalizado, Rechazado.

## Brand Commitments
- Solo tema oscuro.
- Referencias visuales del usuario (2026-12-18): tablero oscuro carbón con un acento naranja, tarjetas con esquina recortada para botones, textura de puntos sutil, iconos de línea monocromos. Rechazó degradados difusos, vidrio y cuadros de icono de colores chillantes.
- Textos en español, frases simples.

## Evidence on Hand
Sin datos reales en la interfaz todavía: la etapa 3a usa datos de ejemplo inventados (`app/src/lib/ejemplo*.ts`).

## Product Principles
- Lo de hoy primero: lo urgente se ve antes que lo completo.
- Nada se decide sin reglas que el usuario pueda leer y cambiar.
- Ligero: cerrar la ventana libera la memoria.
- Postulaciones es un apartado más, no el centro.
