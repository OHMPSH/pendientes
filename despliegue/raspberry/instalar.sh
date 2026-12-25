#!/bin/sh
# Instala el motor en la Raspberry. Se corre en ella, desde la carpeta con el binario `motor` y
# las unidades de systemd:  sudo ./instalar.sh
# No activa los relojes: eso se hace al pasar los datos, para no recibir avisos dobles.
set -eu
[ "$(id -u)" = 0 ] || { echo "Falta sudo." >&2; exit 1; }
[ "$(uname -m)" = aarch64 ] || { echo "Esto no es una Raspberry de 64 bits." >&2; exit 1; }
cd "$(dirname "$0")"
install -m 755 motor /usr/local/bin/motor
install -d -m 700 /etc/pendientes
install -m 644 pendientes@.service pendientes-run.timer pendientes-resumen.timer /etc/systemd/system/
systemctl daemon-reload
echo "Instalado, sin activar. Para activarlo:"
echo "  sudo systemctl enable --now pendientes-run.timer pendientes-resumen.timer"
