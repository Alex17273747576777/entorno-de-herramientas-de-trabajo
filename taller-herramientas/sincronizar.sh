#!/usr/bin/env bash
# sincronizar.sh · espejo de solo lectura GitHub -> clon local
#
# Qué hace: por cada repositorio, compara la cabeza remota (API, SOLO lectura)
# con la última sincronización y, si cambió, vuelve a extraer el árbol completo
# en el directorio local. Reanudable, con registro fechado de cada pasada.
#
# Uso:
#   ./sincronizar.sh normas-de-diseno                 # dueno por defecto del config
#   ./sincronizar.sh antigem antigem                  # dueno y repo explícitos
#   ./sincronizar.sh normas-de-diseno --verificar     # no escribe: sale 1 si hay cambios
#
# Reglas que respeta: nunca escribe en el original, nunca toca credenciales,
# y si algo falla no deja el espejo a medias (se extrae aparte y luego se cambia).
set -euo pipefail

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ESTADO_DIR="$RAIZ/.sync"
LOG="$ESTADO_DIR/sync.log"
DUENO_POR_DEFECTO="${SYNC_DUENO:-Alex17273747576777}"
mkdir -p "$ESTADO_DIR"

log() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG" >&2; }
fallar() { log "FALLO: $*"; exit 1; }

# --- argumentos ---
if [ "${1:-}" = "todos" ]; then
  # Sincroniza cada repo ya presente en el taller, leyendo repos.txt.
  shift || true
  while read -r r; do
    [ -d "$RAIZ/$r" ] && bash "$0" "$r" "$@" || true
  done < "$RAIZ/repos.txt"
  exit 0
fi
A="${1:?uso: sincronizar.sh <repo | dueno/repo | todos> [--verificar]}"
MODO="${2:-}"
if [ "$MODO" = "--verificar" ] || [ "$MODO" = "" ]; then :; else fallar "opción desconocida: $MODO"; fi
case "$A" in
  */*) DUENO="${A%%/*}"; REPO="${A##*/}" ;;
  *)   DUENO="$DUENO_POR_DEFECTO"; REPO="$A" ;;
esac
[[ "$REPO" =~ ^[A-Za-z0-9._-]+$ ]] || fallar "nombre de repositorio inválido: $REPO"

DEST="$RAIZ/$REPO"
ESTADO="$ESTADO_DIR/$REPO.json"
log "== $DUENO/$REPO · modo ${MODO:-sincronizar} =="

# --- candado: dos sincronizaciones a la vez sobre el mismo taller no pueden ---
LOCK="$ESTADO_DIR/.lock"
if ! mkdir "$LOCK" 2>/dev/null; then
  fallar "ya hay otra sincronización en curso ($LOCK); espere o bórrelo si es un candado huérfano"
fi
trap 'rmdir "$LOCK" 2>/dev/null' EXIT

# --- cabeza remota (solo lectura) ---
CABEZA="$(gh api "repos/$DUENO/$REPO/commits?per_page=1" --jq '.[0].sha' 2>/dev/null)" \
  || fallar "no se pudo leer la cabeza remota (¿existe el repo? ¿red?)"
CABEZA_ANTERIOR="$(jq -r '.cabeza // ""' "$ESTADO" 2>/dev/null || echo "")"
log "cabeza remota: $CABEZA · anterior: ${CABEZA_ANTERIOR:-ninguna}"

if [ -d "$DEST" ] && [ "$CABEZA" = "$CABEZA_ANTERIOR" ]; then
  log "sin cambios: el espejo ya está en la cabeza remota"
  exit 0
fi

if [ "$MODO" = "--verificar" ]; then
  log "HAY CAMBIOS pendientes de sincronizar"
  exit 1
fi

# --- descarga y extracción aparte; solo se cambia el espejo si todo va bien ---
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
log "descargando tarbol de la cabeza…"
timeout 1500 gh api "repos/$DUENO/$REPO/tarball/$CABEZA" > "$TMP/repo.tgz" \
  || fallar "descarga incompleta"
mkdir -p "$TMP/nuevo"
tar xzf "$TMP/repo.tgz" -C "$TMP/nuevo" --strip-components=1 \
  || fallar "el tarbol llegó corrupto (no se toca el espejo anterior)"

# El tarbol no lleva .git: si el espejo tenía uno, se conserva aparte
if [ -d "$DEST/.git" ]; then cp -a "$DEST/.git" "$TMP/nuevo/.git"; fi

ARCHIVOS="$(find "$TMP/nuevo" -type f | wc -l)"
if [ "$ARCHIVOS" -lt 1 ]; then fallar "árbol vacío: se conserva el espejo anterior"; fi

rm -rf "$DEST"
mv "$TMP/nuevo" "$DEST"

jq -n --arg cabeza "$CABEZA" --arg fecha "$(date -u +%FT%TZ)" --arg dueno "$DUENO" \
      --arg repo "$REPO" --argjson archivos "$ARCHIVOS" \
  '{cabeza:$cabeza, fecha:$fecha, dueno:$dueno, repo:$repo, archivos:$archivos}' > "$ESTADO"
log "sincronizado: $ARCHIVOS archivos · $CABEZA"
