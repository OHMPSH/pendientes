# Configurar Google (una sola vez, gratis)

No se necesita tarjeta. Las APIs de Gmail y Calendar son gratuitas con límites
muchísimo mayores de lo que usa Pendientes.

1. Entra a <https://console.cloud.google.com> con tu cuenta de Gmail.
2. Arriba, en el selector de proyectos, elige **Proyecto nuevo** → nombre `Pendientes` → **Crear**.
3. Menú ☰ → **APIs y servicios** → **Biblioteca**. Busca y **habilita**:
   - Gmail API
   - Google Calendar API
4. Menú ☰ → **Google Auth Platform** (o "Pantalla de consentimiento de OAuth") → **Comenzar**:
   - Nombre de la app: `Pendientes`; correo de asistencia: el tuyo.
   - Público: **Externo**.
   - Datos de contacto: tu correo. Acepta y **Crear**.
5. En **Público** presiona **Publicar app** → Confirmar. (Así el permiso no caduca cada 7 días.)
6. En **Clientes** → **Crear cliente** → Tipo **App de escritorio** → nombre `motor` → **Crear**.
   Copia el **ID de cliente** y el **Secreto del cliente**.
7. Pégalos en tu `config.toml` (`%APPDATA%\Pendientes\config.toml`):
   ```toml
   [google]
   client_id = "…apps.googleusercontent.com"
   client_secret = "GOCSPX-…"
   correo = "tu.correo@gmail.com"
   ```
8. En una terminal: `motor login`. Se abre el navegador:
   - Elige tu cuenta.
   - Aparece "Google no verificó esta app": **Avanzado** → **Ir a Pendientes (no seguro)**.
     Es tu propia app; el aviso solo indica que Google no la revisó porque nadie más la usa.
   - Acepta los permisos de **ver** correo y calendario (solo lectura).
   - Verás "Listo. Ya puedes cerrar esta pestaña".

El token queda en el Administrador de credenciales de Windows (nunca en archivos).
Para quitar el acceso: `motor logout` y, si quieres, <https://myaccount.google.com/permissions>.
