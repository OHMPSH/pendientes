#!/bin/sh
# Detiene y quita el motor. No borra los datos ni la configuración:  sudo ./quitar.sh
set -eu
systemctl disable --now pendientes-run.timer pendientes-resumen.timer 2>/dev/null || true
rm -f /etc/systemd/system/pendientes@.service /etc/systemd/system/pendientes-run.timer \
      /etc/systemd/system/pendientes-resumen.timer \
      /usr/local/bin/motor
systemctl daemon-reload
echo "Motor quitado. Siguen en su lugar /etc/pendientes, ~/.config/pendientes y ~/.local/share/pendientes."
