#!/usr/bin/env bash
# ARRANQUE DE TURNO · un solo comando al empezar, siempre el mismo.
#
# Reemplaza el repaso mental que hacía a mano: si hay taller, si hay JDK, si el SDK volvió a
# /home/user, qué habilidades están rotas. Ese repaso se olvidaba un renglón por turno, y el
# renglón olvidado era siempre el caro.
#
# Uso:  bash equipo/habilidades/arranque.sh   (desde la raíz del repo)
set -uo pipefail
KIT="$(cd "$(dirname "$0")" && pwd)"

echo "############ ARRANQUE DE TURNO · $(date '+%Y-%m-%d %H:%M:%S') ############"
echo

# 1 · El portón: escanea, prueba las habilidades y monta solo lo que falta.
# Prefiere el binario del taller si está compilado; si no, el portón Python (oráculo).
PORTON_BIN="$KIT/../../taller-rust/bin/porton"
if [ -x "$PORTON_BIN" ]; then
  "$PORTON_BIN" --montar
else
  python3 "$KIT/porton.py" --montar
fi
PORTON=$?

echo
echo "############ SONDAS RÁPIDAS ############"
printf '  caja de entrega : %s MB / %s ficheros\n' \
  "$(du -sm "$HOME" | cut -f1)" "$(find "$HOME" -type f | wc -l)"
printf '  taller          : %s\n' "$([ -d /var/tmp/taller ] && echo presente || echo AUSENTE)"
printf '  swap            : %s\n' "$(/sbin/swapon --show 2>/dev/null | awk '/swapfile/{print $3}' || echo AUSENTE)"
printf '  RAM             : %s MB\n' "$(awk '/MemTotal/{print int($2/1024)}' /proc/meminfo)"
printf '  espacio en /var : %s\n' "$(df -h /var/tmp | awk 'NR==2{print $4" libres"}')"

echo
case $PORTON in
  0) echo "  => LISTO. Se puede trabajar y medir." ;;
  1) echo "  => LISTO CON AVISOS. Se puede medir; los avisos no bloquean." ;;
  2) echo "  => BLOQUEADO. Repasar el paso 3 antes de compilar nada." ;;
esac
echo
echo "  Recordatorio: ningún resultado cuenta sin su comando de reproducción."
exit $PORTON
