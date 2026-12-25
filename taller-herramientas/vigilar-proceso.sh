#!/usr/bin/env bash
# vigilar-proceso.sh · vigila un proceso: si su registro deja de crecer o pasa del tiempo máximo,
# lo cancela con SIGTERM y, si sigue vivo tras la gracia, con SIGKILL.
#
# Qué hace : comprueba cada segundo que el PID vive (kill -0), que su fichero de registro sigue
#            creciendo y que no se pasa del tiempo total. Deja cada decisión en el registro, con
#            fecha ISO 8601 UTC. Evita los procesos «zombis» silenciosos.
# Qué no hace: no relanza el proceso ni restaura su estado (para eso está el checkpoint del censo);
#            no puede matar a los hijos que se hayan ido a otro grupo de procesos.
# Uso: vigilar-proceso.sh --pid N --log FICHERO [--max-inactividad SEG] [--max-total SEG] [--gracia SEG]
# Salida: 0 si el proceso terminó solo · 1 si lo canceló el vigilante · 2 error de uso.
set -uo pipefail

PID=""
LOG=""
MAX_INACTIVIDAD=300
MAX_TOTAL=1800
GRACIA=10

uso() {
  echo "uso: $0 --pid N --log FICHERO [--max-inactividad SEG] [--max-total SEG] [--gracia SEG]"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --pid) PID="${2:-}"; shift 2 ;;
    --log) LOG="${2:-}"; shift 2 ;;
    --max-inactividad) MAX_INACTIVIDAD="${2:-}"; shift 2 ;;
    --max-total) MAX_TOTAL="${2:-}"; shift 2 ;;
    --gracia) GRACIA="${2:-}"; shift 2 ;;
    -h|--help) uso; exit 0 ;;
    *) echo "argumento no reconocido: $1" >&2; uso >&2; exit 2 ;;
  esac
done

if [[ -z "$PID" || -z "$LOG" ]]; then
  uso >&2
  exit 2
fi
case "$PID$MAX_INACTIVIDAD$MAX_TOTAL$GRACIA" in
  *[!0-9]*) echo "pid y tiempos deben ser números" >&2; exit 2 ;;
esac

marca() { date -u +%Y-%m-%dT%H:%M:%SZ; }
log() { echo "$(marca) [vigilante pid=$$ sobre=$PID] $*"; }

inicio=$(date +%s)
ultimo_cambio=$inicio
ultimo_tam=$(stat -c %s "$LOG" 2>/dev/null || echo 0)
log "vigilando (inactividad ${MAX_INACTIVIDAD}s · total ${MAX_TOTAL}s · gracia ${GRACIA}s · log $LOG)"

cancelar=""
while kill -0 "$PID" 2>/dev/null; do
  sleep 1
  ahora=$(date +%s)
  tam=$(stat -c %s "$LOG" 2>/dev/null || echo 0)
  if [[ "$tam" != "$ultimo_tam" ]]; then
    ultimo_tam=$tam
    ultimo_cambio=$ahora
  fi
  if (( ahora - inicio > MAX_TOTAL )); then
    log "CANCELA por tiempo total (${MAX_TOTAL}s)"
    cancelar=1
    break
  fi
  if (( ahora - ultimo_cambio > MAX_INACTIVIDAD )); then
    log "CANCELA por inactividad (${MAX_INACTIVIDAD}s sin escribir en el registro)"
    cancelar=1
    break
  fi
done

if [[ "$cancelar" == "1" ]]; then
  log "SIGTERM"
  kill -TERM "$PID" 2>/dev/null || true
  for _ in $(seq "$GRACIA"); do
    kill -0 "$PID" 2>/dev/null || break
    sleep 1
  done
  if kill -0 "$PID" 2>/dev/null; then
    log "SIGKILL (no murió con SIGTERM en ${GRACIA}s)"
    kill -KILL "$PID" 2>/dev/null || true
  fi
  exit 1
fi

log "el proceso terminó por sí mismo"
exit 0
