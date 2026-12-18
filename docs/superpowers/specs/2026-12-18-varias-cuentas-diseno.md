# Pendientes: varias cuentas de Gmail y correo personal

Etapa que sigue a la Fase 3b. **Estado (2026-12-18):** código terminado y revisado; falta conectar una cuenta personal real y afinar las reglas con `motor sin-regla`. El motor deja de leer una sola cuenta: lee la de trabajo (postulaciones y Excel, sin cambios) y las cuentas personales que conectes. De los correos personales saca lo que importa con reglas, sin IA: pagos con fecha límite, paquetes, citas y avisos de seguridad.

## Cuentas
- Cada cuenta se conecta con su propio inicio de sesión de Google, **solo lectura** (los mismos permisos de hoy: `gmail.readonly` y `calendar.readonly`). Se usa el mismo cliente OAuth de `config.toml`.
- El token de cada cuenta va al Credential Manager con el correo como nombre, igual que hoy. Nada en disco ni en el repo.
- El correo de la cuenta lo dice Google al terminar el inicio de sesión (`users/me/profile`); no hay que escribirlo.
- La cuenta de `[google].correo` en `config.toml` es la de **trabajo**. Las demás son **personales**. No hay más tipos.
- Las cuentas viven en la tabla `cuentas` (existe desde la migración 003). Se agrega `activa`: quitar una cuenta borra su token y la marca inactiva; sus correos ya guardados se quedan.
- Comandos:
  - `motor login [--nombre TEXTO]`: conecta o reconecta la cuenta que elijas en el navegador. Nombre por defecto: "Trabajo" para la de trabajo, "Personal" para la primera personal, "Personal 2", "Personal 3"… para las siguientes.
  - `motor cuentas`: lista las cuentas, si tienen sesión y su última revisión.
  - `motor logout [correo]`: quita esa cuenta (sin argumento, la de trabajo, como hoy).
  - `motor sin-regla [días]`: los remitentes más frecuentes sin regla en los últimos días (30 por defecto), para escribir reglas nuevas.
- En la app, Ajustes:
  - "Conectar" corre `motor login`.
  - Cada cuenta muestra si tiene sesión y tiene un botón "Quitar".

## Corrida
- Una corrida revisa todas las cuentas activas, una tras otra. Si una falla (sesión caducada, red), se registra, se avisa en Windows ("La sesión de Personal caducó. Conéctala de nuevo en Ajustes.") y las demás siguen. La corrida queda "parcial".
- Cada cuenta lleva su propio punto de partida (`ultima_corrida_ok:<correo>` en `meta`). La de trabajo usa la clave vieja `ultima_corrida_ok` la primera vez, para no releer 90 días.
- Si Google rechaza la sesión de una cuenta, queda marcada y Ajustes la muestra "Sin sesión" hasta que se conecte de nuevo.
- `motor login` se rinde a los 5 minutos si no terminas en el navegador.
- `motor reprocesar` conserva las cuentas conectadas.
- Primera corrida de una cuenta personal: últimos **30 días**, por el volumen. La de trabajo sigue con `dias_iniciales` (90).
- Las cuentas personales no leen Promociones, Social ni Foros de Gmail (`-category:promotions -category:social -category:forums`). La de trabajo lee todo, como hoy.
- Todas las reglas se aplican a todas las cuentas. El Excel se sincroniza y se escribe una vez por corrida, como hoy.
- Ids de Gmail: siguen siendo únicos en toda la base. Dos cuentas no comparten ids de mensaje en la práctica; si llegara a pasar, el segundo correo se salta.

## Reglas nuevas en reglas.toml
Campos nuevos, todos opcionales:
- `categoria = "pago" | "paquete" | "cita" | "seguridad"`. Sin categoría, la regla es de postulaciones (`postulacion`).
- `importante = true`: aparece en Correo › Importante y en Hoy.
- `[[regla.extraer]]` con `etiqueta`, `campo` (asunto o cuerpo) y `patron` con un grupo `(?P<valor>…)`. Guarda datos como "Monto: $1,150.00" o "Guía: 7H2K9". El patrón se escribe en minúsculas y sin acentos, pero el valor se toma del texto original, con sus mayúsculas.
- `limite = { campo, patron }` con un grupo `(?P<fecha>…)`. De lo capturado se lee la primera fecha en estos formatos:
  - "15 de enero de 2027" y "15 de enero";
  - meses abreviados ("15 ene 2027");
  - "15/01/2027" y "15/01/27";
  - "2027-01-15".
  - Sin año se toma el año del correo; si así queda más de 30 días antes del correo, el año siguiente.
- `pendiente` ya existe. En un correo personal crea el pendiente en la lista **Personal** con la fecha límite extraída.
- `aviso` ya existe. Un aviso urgente de seguridad llega a Windows y al celular como los de postulaciones.

Reglas iniciales (español de México, genéricas; se afinan con `motor sin-regla` sobre tu correo real):
- **Pagos**: "estado de cuenta", "fecha limite de pago", "pago minimo", "tu recibo", "factura". Importante, con monto y fecha límite; pendiente "Pagar {asunto}".
- **Paquetes**: Mercado Libre, Amazon, DHL, Estafeta, FedEx, Paquetexpress; "tu paquete", "en camino", "fue entregado", "numero de guia". Con guía.
- **Citas**: "confirmacion de cita", "recordatorio de cita", "invitacion:" de Google Calendar. Con fecha.
- **Seguridad**: "codigo de verificacion" (se ignora: caduca en minutos; "código de acceso" no se ignora porque puede ser de una evaluación), "nuevo inicio de sesion", "alerta de seguridad", "se cambio tu contrasena". Importante, aviso urgente.

## Sin cambios
- Postulaciones, Excel, revisar/asignar/descartar: igual.
- Nada de IA. Nada de escribir en Gmail.
- Si el proyecto de Google Cloud está en modo de prueba, cada cuenta nueva debe estar en la lista de usuarios de prueba de la pantalla de consentimiento. Lo hace el usuario en la consola de Google; el motor da ese consejo si Google responde `access_denied`.
