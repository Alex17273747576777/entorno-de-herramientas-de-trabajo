#!/bin/bash
# retomar.sh · lo primero que se ejecuta al volver de una pausa o un apagón.
#
# Qué hace (en orden, siempre):
#   1. Verifica el entorno con el portero (java, gradle, SDK 37.1, binarios, disco, residuos).
#   2. Verifica EN PARALELO todas las publicaciones con el validador del molde.
#   3. Con --tareas: relanza desacoplado lo que falte (toolchain si no hay java; espejo si el
#      estado tiene más de 24 h), porque en este entorno los procesos no sobreviven.
#   4. Deja un checkpoint fechado en ~/.taller-checkpoint.json.
#
# Qué no hace: no inventa resultados; lo que falta se dice y se queda como pendiente.
set -u
H="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TALLER="$(cd "$H/.." && pwd)"
GUIA="${GUIA_DIR:-$HOME/projects/guia-bandita}"
CKPT="$HOME/.taller-checkpoint.json"
AHORA=$(date -u +%FT%TZ)
mkdir -p "$TALLER/_trabajo"

echo "== 1 · entorno ($AHORA) =="
# Fase 5 (integración Rust): binario del taller si está compilado; si no, el Python equivalente.
PORTERO_RS="$TALLER/taller-rust/bin/portero-taller"
if [ -x "$PORTERO_RS" ]; then PORTERO=("$PORTERO_RS"); else PORTERO=(python3 "$H/portero-taller.py"); fi
if "${PORTERO[@]}" > "$TALLER/_trabajo/portero-ultimo.log" 2>&1; then
  ENTORNO="LISTO"
else
  ENTORNO="CON FALLOS"
fi
tail -1 "$TALLER/_trabajo/portero-ultimo.log"
echo "  → $ENTORNO"

echo "== 2 · publicaciones, en paralelo =="
if [ -d "$GUIA/publicaciones" ]; then
  if [ -x "$TALLER/taller-rust/bin/validar_publicacion" ]; then
    VALBIN="$TALLER/taller-rust/bin/validar_publicacion"
  else
    VALBIN="python3 $H/validar_publicacion.py"
  fi
  find "$GUIA/publicaciones" -maxdepth 1 -name '*.md' ! -name '*comentario*' -print0 | \
    xargs -0 -P 6 -n 1 sh -c 'f="$1"; case "$f" in *META*) A="--minimo 0 --maximo 48000";; *PRIVADA*) A="--minimo 50000 --maximo 84000";; *) A="--minimo 50000 --maximo 84000";; esac; r=$($0 "$f" $A 2>&1 | grep -E "VERDE|ROJO" | head -1); echo "$(basename "$f"): $r"' "$VALBIN" | sort > "$TALLER/_trabajo/publicaciones-ultimo.txt"
  sed 's/^/  /' "$TALLER/_trabajo/publicaciones-ultimo.txt"
else
  echo "  (no hay carpeta de publicaciones)"
fi

echo "== 3 · tareas de fondo =="
if [ "${1:-}" = "--tareas" ]; then
  if ! command -v java > /dev/null 2>&1; then
    echo "  java no está: relanzo la toolchain desacoplada"
    cd "$HOME" && setsid nohup bash -c 'pkg install -y zig ripgrep 2>/dev/null' > /dev/null 2>&1 &
  else
    echo "  java presente: nada que relanzar de la toolchain"
  fi
  EST="$HOME/projects/audit/espacio-trabajo/espejos/estado.json"
  if [ -f "$EST" ]; then
    EDAD=$(( ( $(date +%s) - $(stat -c %Y "$EST") ) / 3600 ))
    echo "  espejo: última lectura hace ${EDAD} h"
    if [ "$EDAD" -ge 24 ]; then
      echo "  → más de 24 h: relanzo el espejo desacoplado"
      cd "$HOME/projects/audit/espacio-trabajo" && ESPEJO_TOKENS="$HOME/.config/llave-archivo/.config/sesion/tokens.json" \
        setsid nohup python3 espejos/espejo.py actualizar > "$HOME/espejo-reanudado.log" 2>&1 &
    fi
  fi
else
  echo "  (omitido: usa --tareas para relanzar lo que falte)"
fi

python3 - "$CKPT" "$AHORA" "$ENTORNO" << 'PY'
import json, sys
ruta, ahora, entorno = sys.argv[1], sys.argv[2], sys.argv[3]
pub = []
try:
    for l in open(sys.argv[1].replace('.taller-checkpoint.json','projects/audit/_trabajo/publicaciones-ultimo.txt'), encoding='utf-8'):
        if ':' in l: pub.append(l.strip())
except Exception:
    pass
json.dump({'fecha': ahora, 'entorno': entorno, 'publicaciones': pub}, open(ruta, 'w'), ensure_ascii=False, indent=1)
print(f"== 4 · checkpoint escrito en {ruta} ==")
PY
