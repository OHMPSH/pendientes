# Pendientes: calendario con tus eventos reales

**Estado:** terminada el 24 de diciembre de 2026 (versión 0.2.0).

Etapa que sigue a "varias cuentas". Junta la Fase 4 (calendario) y la Fase 6 (Google Calendar). El motor lee los calendarios de cada cuenta de Gmail conectada y la app los muestra en Calendario y en Hoy. Solo lectura, sin IA.

## Por qué Google Calendar y no ICS
- El inicio de sesión ya pide `calendar.readonly`: no hay permisos nuevos, enlaces secretos que guardar ni otra configuración.
- Google entrega los eventos repetidos ya separados por día (`singleEvents=true`). Con ICS habría que calcular repeticiones, excepciones y zonas horarias.
- Un calendario de iCloud u Outlook se puede ver agregándolo a Google Calendar por su enlace. Google lo actualiza cuando quiere, a veces horas después. Si eso no basta, ICS directo sería una etapa aparte.

## Qué se lee
- En cada corrida, después del correo de cada cuenta: su lista de calendarios y los eventos desde **60 días antes** hasta **180 días después** de hoy.
- Lo leído reemplaza lo guardado de ese calendario en una sola transacción. Así desaparecen los eventos borrados o movidos. Si la lectura falla, se conserva lo anterior.
- Se omiten las invitaciones que rechazaste y los avisos de "lugar de trabajo". Un evento sin título se guarda como "Sin título".
- De cada evento se guarda: título, inicio, fin, si es de todo el día, lugar y su enlace a Google Calendar. No se guardan invitados ni descripción.
- Las horas se guardan en la hora local de la computadora, igual que el resto de la base.
- En los de todo el día, Google da como fin el día siguiente; se guarda el último día real.

## Grupos
Cada calendario de Google pertenece a un grupo de la app: **Personal**, **Trabajo** o **Postulaciones**.
- Al aparecer por primera vez: Trabajo si es de la cuenta de trabajo; Personal si es de otra.
- Visible al principio solo si lo tienes marcado en Google Calendar (`selected`). Festivos y cumpleaños siguen lo que ya elegiste ahí.
- En Ajustes, sección "Calendarios": cada uno con su nombre, su cuenta, el grupo y un interruptor para mostrarlo. Los cambios se ven al momento y ninguna corrida los pisa.
- Un evento cuyo título tenga una palabra de postulaciones va a Postulaciones, sin importar su calendario. Las palabras están en `reglas.toml`:
  ```toml
  [calendario]
  postulaciones = ["entrevista", "evaluacion", "psicometric", "reclutador", "reclutadora", "vacante"]
  ```
  Sin esa sección se usa esta misma lista.
- Un evento que está en dos calendarios visibles (misma invitación y mismo inicio) se muestra una vez; gana el de la cuenta de trabajo.

## Errores
- Si falla el calendario, el correo de esa cuenta ya quedó procesado y las demás cuentas siguen. La corrida queda "parcial".
- Mensajes, según la razón que da Google:
  - sin permiso de calendario (casilla sin marcar al conectar): "No diste permiso para ver el calendario de Personal. Conéctala de nuevo y marca esa casilla.";
  - API apagada: "Falta habilitar Google Calendar API en tu proyecto de Google Cloud."
- Una sesión caducada se maneja como hoy: aviso, "Sin sesión" y las demás siguen.
- Al quitar una cuenta, sus eventos dejan de mostrarse. Al reconectarla vuelven, con los grupos que habías elegido.
- `motor reprocesar` conserva los grupos y lo visible.

## App
- **Calendario:** eventos reales; los de varios días aparecen en cada día; los de todo el día dicen "Todo el día". Al abrir uno, el enlace lo muestra en Google Calendar.
- En ventanas angostas (menos de 1150 px) hoy desaparece el panel del día y elegir un día no muestra nada. El panel pasará abajo del mes.
- Sin eventos guardados: "Aún no hay eventos. Se leen de Google Calendar en cada revisión."
- **Hoy:** la agenda incluye los de todo el día y los de varios días en curso.
- **Mensaje de Hoy:** si no hay nada con fecha para hoy pero sí pendientes abiertos, dice "Nada con fecha para hoy. Tienes 11 pendientes abiertos." en vez de "Terminaste todo lo de hoy."

## Fuera de esta etapa
Crear o editar eventos, recordatorios de eventos (Google ya los manda), ICS directo y mostrar las fechas límite de los pendientes dentro del mes.
