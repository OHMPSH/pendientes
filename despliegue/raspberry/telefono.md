# Pendientes en el teléfono, desde cualquier red

Página que se agrega a la pantalla de inicio; no es otra app ni necesita Tailscale en el teléfono.

    teléfono ──HTTPS──> Tailscale Funnel ──> tailscaled (Raspberry, aquí termina el HTTPS)
      ──> 127.0.0.1:8444 ──> Nginx ──> motor telefono   (/)
                                  └──> dashboard        (/raspberry/, solo vinculados)

- No se abre ningún puerto del módem. Sin visitas solo queda encendido `tailscaled`.
- Cualquiera con la dirección ve la página vacía que pide un código; los datos y el dashboard, solo un
  teléfono vinculado. El código dura 10 minutos, sirve una vez y admite 5 intentos.
- «Actualizar» deja escrito `pedir-resumen` y `pendientes-pedido.path` corre `motor redactar`. Es lo único del teléfono que usa Claude.
- Notificaciones: se activan en el teléfono (Hoy, o Más → Notificaciones). `motor probar-aviso` manda una de prueba.
- Si se pierde un teléfono: `motor telefonos` y `motor desvincular-telefono <#>`.

## Instalar

1. `sudo ./instalar.sh`
2. Pegar `nginx-telefono.conf` dentro de `http { }` en `/home/pi/dashboard/nginx.conf`, antes del `server` de la casa.
3. `sudo systemctl enable --now pendientes-telefono.socket entrada-telefono.socket pendientes-pedido.path` y
   `sudo systemctl stop entrada-nginx.service` (la siguiente visita ya usa el cambio).
4. Tailscale, solo para esto: sin cambiar el DNS, sin rutas, sin nodo de salida y sin su SSH:
   `sudo tailscale up --hostname=casa --accept-dns=false --accept-routes=false --advertise-exit-node=false --ssh=false`
5. `sudo tailscale funnel --bg --https=443 http://127.0.0.1:8444`. Nunca apuntarlo al 443 de la casa: ahí el dashboard no pide permiso.
6. En la consola de Tailscale, quitar el vencimiento de la clave de la Raspberry; si vence, el teléfono deja de entrar.
7. `motor vincular-telefono` muestra el código.

Cerrar la entrada: `sudo tailscale funnel --https=443 off`.
