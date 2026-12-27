#!/bin/sh
# Detiene y quita el motor. No borra los datos ni la configuración:  sudo ./quitar.sh
set -eu
# Primero se cierra la entrada desde internet.
if command -v tailscale >/dev/null; then tailscale funnel --https=443 off 2>/dev/null || true; fi
systemctl disable --now pendientes-pedido.path entrada-telefono.socket pendientes-telefono.socket pendientes-run.timer 2>/dev/null || true
rm -f /etc/systemd/system/pendientes@.service /etc/systemd/system/pendientes-run.timer \
      /etc/systemd/system/pendientes-telefono.socket /etc/systemd/system/pendientes-telefono@.service \
      /etc/systemd/system/entrada-telefono.socket /etc/systemd/system/entrada-telefono.service \
      /etc/systemd/system/pendientes-pedido.path \
      /usr/local/bin/motor /usr/local/bin/motor-anterior
systemctl daemon-reload
echo "Motor quitado. Siguen en su lugar /etc/pendientes, ~/.config/pendientes y ~/.local/share/pendientes."
