#!/bin/sh
# Instala el motor en la Raspberry. Se corre en ella, desde la carpeta con el binario `motor` y
# las unidades de systemd:  sudo ./instalar.sh
# No activa los relojes: eso se hace al pasar los datos, para no recibir avisos dobles.
set -eu
[ "$(id -u)" = 0 ] || { echo "Falta sudo." >&2; exit 1; }
[ "$(uname -m)" = aarch64 ] || { echo "Esto no es una Raspberry de 64 bits." >&2; exit 1; }
cd "$(dirname "$0")"
# La versión que estaba se queda como motor-anterior: con ella avisa el monitoreo si la nueva falla.
if [ -x /usr/local/bin/motor ] && ! cmp -s motor /usr/local/bin/motor; then
  cp -p /usr/local/bin/motor /usr/local/bin/motor-anterior
fi
install -m 755 motor /usr/local/bin/motor
install -d -m 700 /etc/pendientes
install -m 644 pendientes@.service pendientes-run.timer /etc/systemd/system/
install -m 644 pendientes-telefono.socket pendientes-telefono@.service \
               entrada-telefono.socket entrada-telefono.service pendientes-pedido.path /etc/systemd/system/
# El resumen ya no tiene su propio reloj: lo hace pendientes-run.
systemctl disable --now pendientes-resumen.timer 2>/dev/null || true
rm -f /etc/systemd/system/pendientes-resumen.timer
systemctl daemon-reload
echo "Instalado, sin activar. Para activarlo:"
echo "  sudo systemctl enable --now pendientes-run.timer"
echo "Para usarlo desde el teléfono, sigue los pasos de telefono.md."
