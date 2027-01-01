#!/bin/bash
# auditoria-paso1.sh — Paso 1 del Mega-Censo Unificado (orden del dueno 2027-01-01)
# Audita los archivos versionados .md/.py/.json/.yml/.sh/.txt/.cfg/.ini/.toml
# de un repo git SIN Python: solo git + shell + awk + grep + stat.
# Uso: auditoria-paso1.sh <ruta_repo> <salida.tsv>
# Salida TSV: ruta, tipo, bytes, mtime_epoch, ultimo_commit, autor, fecha_commit, mensaje, banderas
# Banderas (presencia en el contenido): censo del proyecto nox | tipo de fuente | cobertura de formatos | project nox
set -u
REPO="${1:?falta ruta del repo}"; OUT="${2:?falta salida.tsv}"
cd "$REPO" || exit 1
TMPLOG=$(mktemp "${TMPDIR:-.}/auditlog.XXXXXX"); TMPLAST=$(mktemp "${TMPDIR:-.}/auditlast.XXXXXX")
TMPFILES=$(mktemp "${TMPDIR:-.}/auditfiles.XXXXXX"); TMPBASE=$(mktemp "${TMPDIR:-.}/auditbase.XXXXXX")
trap 'rm -f "$TMPLOG" "$TMPLAST" "$TMPFILES" "$TMPBASE"' EXIT

# Ultimo commit por archivo en una sola pasada (la primera aparicion es la mas reciente)
git log --name-only --pretty=format:'C%x09%H%x09%an%x09%ad%x09%s' --date=iso > "$TMPLOG" 2>/dev/null
awk -F'\t' '/^C\t/{h=$2;a=$3;d=$4;s=$5;next} NF && !($1 in seen){seen[$1]=1; print $1"\t"h"\t"a"\t"d"\t"s}' "$TMPLOG" > "$TMPLAST"

git ls-files | grep -E '\.(md|py|json|yml|sh|txt|cfg|ini|toml)$' > "$TMPFILES"
wc -l < "$TMPFILES" | tr -d ' ' > "${TMPFILES}.count"

while IFS= read -r f; do
  st=$(stat -c $'%s\t%Y' -- "$f" 2>/dev/null) || continue
  flags=""
  grep -I -qi 'censo del proyecto nox' -- "$f" 2>/dev/null && flags="${flags}censo,"
  grep -I -qi 'tipo de fuente' -- "$f" 2>/dev/null && flags="${flags}tipo,"
  grep -I -qi 'cobertura de formatos' -- "$f" 2>/dev/null && flags="${flags}cobertura,"
  grep -I -qi -E 'project ?nox' -- "$f" 2>/dev/null && flags="${flags}project_nox,"
  flags="${flags%,}"
  printf '%s\t%s\t%s\t%s\n' "$f" "${f##*.}" "$st" "$flags"
done < "$TMPFILES" > "$TMPBASE"

awk -F'\t' 'BEGIN{print "ruta\ttipo\tbytes\tmtime_epoch\tultimo_commit\tautor\tfecha_commit\tmensaje\tbanderas"}
  NR==FNR{last[$1]=$2"\t"$3"\t"$4"\t"$5; next}
  {printf "%s\t%s\t%s\t%s\t%s\t%s\n", $1, $2, $3, $4, last[$1], (NF>=5?$5:"")}' "$TMPLAST" "$TMPBASE" > "$OUT"
echo "repo=$REPO salida=$OUT archivos=$(wc -l < "$OUT")"
