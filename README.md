# Pendientes

Centro personal. El **motor** revisa cada media hora tus cuentas de Gmail (la de trabajo y las
personales que conectes), clasifica los correos con reglas (sin IA), guarda todo en SQLite
y marca en tu Excel las postulaciones que se cerraron. De los correos personales saca
pagos con fecha límite, paquetes, citas y avisos de seguridad. También lee el Google Calendar
de cada cuenta. La **app** (Tauri) muestra todo y vive en la bandeja.

## Puesta en marcha (Windows)

```powershell
cargo build --release -p motor
.\target\release\motor.exe init      # crea %APPDATA%\Pendientes\config.toml y reglas.toml
notepad $env:APPDATA\Pendientes\config.toml   # datos de Google y ruta del Excel
.\target\release\motor.exe login     # cuenta de trabajo; ver docs/google-cloud.md
.\target\release\motor.exe login     # otra vez para cada cuenta personal (o "Conectar" en Ajustes)
.\target\release\motor.exe cuentas   # cuentas conectadas y su última revisión
.\target\release\motor.exe logout tu.personal@gmail.com  # quita una cuenta (sus correos se quedan)
.\target\release\motor.exe sin-regla # remitentes frecuentes sin regla, para escribir reglas nuevas
.\target\release\motor.exe run       # primera corrida (revisa 90 días)
.\target\release\motor.exe estado
.\target\release\motor.exe excel     # abre el Excel
.\target\release\motor.exe probar-aviso  # prueba los avisos al celular (la app del teléfono)
.\target\release\motor.exe mcp       # servidor MCP de solo lectura para conectar Claude (stdin/stdout)
.\target\release\motor.exe revisar   # correos por revisar, con filas sugeridas del Excel
.\target\release\motor.exe asignar 12 45  # el correo #12 es de la fila 45 (si es cierre, se escribe en el Excel)
.\target\release\motor.exe descartar 12   # revisado, sin cambios
.\target\release\motor.exe reprocesar  # respalda la base y revisa de nuevo 90 días con las reglas actuales
powershell -ExecutionPolicy Bypass -File despliegue\windows\instalar-tarea.ps1
```

## Resumen del día

- A las 7:00, 13:00 y 21:00 (se cambia en Ajustes) el motor lo hace solo y avisa en la laptop y en el teléfono.
- La primera vez que abres la app en el día, Hoy muestra tu resumen; «Actualizar resumen» lo rehace.
- Sin nada más, se arma con reglas en tu computadora. En Ajustes puedes conectar Claude para que lo redacte
  con tu propio plan (necesita [Claude Code](https://claude.com/claude-code)); ahí se explica qué datos recibe.

## Calendario

- En cada revisión se leen los eventos de 60 días atrás a 180 adelante, solo lectura.
- En Ajustes eliges el grupo de cada calendario (Personal, Trabajo o Postulaciones) y si se muestra.
- También salen, cada uno con su color, tus pagos (presupuesto y correos con fecha límite) y tus pendientes.
- Un evento pasa a Postulaciones si su título tiene una palabra de `[calendario]` en `reglas.toml`.
- Si falta habilitar Google Calendar API, la revisión lo dice; ver `docs/google-cloud.md`.

## Instalar la app

```powershell
powershell -ExecutionPolicy Bypass -File despliegue\windows\crear-instalador.ps1   # app + motor
.\target\release\bundle\nsis\Pendientes_0.13.0_x64-setup.exe
# Después de instalar, la revisión de cada media hora debe usar el motor instalado:
powershell -ExecutionPolicy Bypass -File despliegue\windows\instalar-tarea.ps1 -Motor "$env:LOCALAPPDATA\Programs\Pendientes\motor.exe"
```

- El programa queda en `%LOCALAPPDATA%\Programs\Pendientes`; tus datos siguen en
  `%LOCALAPPDATA%\Pendientes` y desinstalar no los toca.
- No tiene firma digital: Windows puede avisar que el editor es desconocido.
- Antes de desinstalar, quita la revisión de cada media hora con `instalar-tarea.ps1 -Quitar`.

## Raspberry

El motor también corre en Linux ARM (`despliegue/raspberry/`): systemd lo llama cada media hora.

- `[excel] remoto = true` en config.toml: el Excel se queda en la laptop y los cierres esperan.
- Los accesos de Google se leen de `/etc/pendientes/google.cred`, cifrado con `systemd-creds`. Se
  conectan en la laptop; `motor exportar-sesiones` los entrega solo a otro programa, nunca a la pantalla.
- La laptop se conecta por SSH (`[raspberry]` en su config.toml) y guarda una copia de la base. Cada cambio se
  aplica allá primero. Con la app abierta se actualiza cada 5 minutos.
- La sección «Raspberry» muestra su temperatura, uso y el reporte de la noche, si ella los registra en `~/monitoreo`.
- Si algo falla allá (un servicio, un apagón), su monitoreo lo anota en `~/monitoreo/fallas.json` y llama a
  `motor aviso-falla <id>`: llega un solo aviso al teléfono y queda marcado en la app.
- Si no la encuentra, la laptop trabaja sola con su propio motor. Al volver la conexión, la Raspberry se
  pone al día con el correo y recibe lo que hiciste. Se apaga en Ajustes.
- Los avisos llevan un identificador: si la laptop y la Raspberry mandan el mismo, en el teléfono queda uno. La laptop solo avisa si la Raspberry no contesta.

### En el teléfono

Una página ligera que se agrega a la pantalla de inicio: resumen, pendientes, hábitos, agenda y correos. Abre al
instante y, sin conexión, enseña lo último que llegó. `motor telefono` contesta una visita y termina, así que no usa
memoria mientras nadie entra. Se vincula en Ajustes > Teléfono con un código de un solo uso.
Instalación y seguridad: `despliegue/raspberry/telefono.md`.

Pasar los datos (una vez), con el motor instalado en la Raspberry y la sección `[raspberry]` escrita:

1. `motor estrenar-raspberry` copia la base, las reglas y los accesos. No pisa una base que ya exista.
2. En la Raspberry: `sudo systemctl enable --now pendientes-run.timer`.

Para volver atrás: `motor sincronizar`, quitar `[raspberry]` de config.toml y correr `quitar.sh` allá. La base
que había antes queda en `pendientes-antes-raspberry.db`.

- `instalar.sh` copia el motor y las unidades sin activarlas; `quitar.sh` lo deshace sin borrar datos.

## Varias cuentas

- La cuenta de `[google].correo` en `config.toml` es la de trabajo: postulaciones y Excel.
- Las demás son personales: en su primera revisión se leen 30 días, y nunca se leen
  Promociones, Social ni Foros.
- Si tu proyecto de Google Cloud está en modo de prueba, agrega cada cuenta como usuario de
  prueba en la pantalla de consentimiento antes de conectarla.

## Qué hace con tu Excel

- La hoja **Datos** manda. Cada corrida la lee para saber qué vacantes tienes.
- Solo cambia filas de postulaciones **perdidas** (correo de "proceso finalizado",
  "terminó", rechazo): `¿Sigue activa?` = No, `Estado` = Finalizado/Rechazado y agrega
  una nota `[18 dic] Plataforma: asunto` sin borrar las tuyas.
- Todo lo demás queda idéntico byte por byte. Nunca agrega filas.
- Antes de cada cambio guarda un respaldo (últimos 5) en `%LOCALAPPDATA%\Pendientes\respaldos`.
- Si el Excel está abierto, el cambio espera a la siguiente corrida.
- Si un correo podría ser de dos vacantes, no toca nada y lo marca "revisar".

## Archivos

| Qué | Dónde |
|---|---|
| Configuración | `%APPDATA%\Pendientes\config.toml` (no va al repo) |
| Reglas | `%APPDATA%\Pendientes\reglas.toml` (copia de `reglas.toml`) |
| Base de datos | `%LOCALAPPDATA%\Pendientes\pendientes.db` |
| Bitácora | `%LOCALAPPDATA%\Pendientes\motor.log` |
| Tokens de Google (uno por cuenta) | Administrador de credenciales de Windows |

## Desarrollo

```powershell
cargo test                       # pruebas
cargo clippy --all-targets
```

Estructura: `crates/core` (librería: config, db, reglas, emparejar, excel, correo, corrida)
y `crates/motor` (binario). Diseño y plan en `docs/superpowers/`.

## Licencia

El código tiene licencia [MIT](LICENSE). La letra Onest (`app/public/fuentes/`) tiene la suya:
[SIL Open Font License 1.1](app/public/fuentes/OFL.txt).
