#!/bin/bash
# auditoria-paso1.sh (v2.1 por lotes) — Paso 1 del Mega-Censo Unificado (2027-01-01)
# Audita los archivos versionados .md/.py/.json/.yml/.sh/.txt/.cfg/.ini/.toml
# de un repo git SIN Python: una pasada de git log, stat por lotes (xargs),
# banderas con git grep por repo y un unico merge con awk etiquetado.
# Uso: auditoria-paso1.sh <ruta_repo> <salida.tsv>
# Salida TSV: ruta, tipo, bytes, mtime_epoch, ultimo_commit, autor, fecha_commit, mensaje, banderas
# Banderas: censo | tipo | cobertura | project_nox (separadas por comas si hay varias)
set -u
REPO="${1:?falta ruta del repo}"; OUT="${2:?falta salida.tsv}"
cd "$REPO" || exit 1
TMP=$(mktemp -d "${TMPDIR:-.}/audit1.XXXXXX"); trap 'rm -rf "$TMP"' EXIT
EXTS="*.md *.py *.json *.yml *.sh *.txt *.cfg *.ini *.toml"

# 1) Ultimo commit por archivo en una sola pasada (la primera aparicion es la mas reciente)
git log --name-only --pretty=format:'C%x09%H%x09%an%x09%ad%x09%s' --date=iso > "$TMP/log" 2>/dev/null
awk -F'\t' '/^C\t/{h=$2;a=$3;d=$4;s=$5;next} NF && !($1 in seen){seen[$1]=1; print $1"\t"h"\t"a"\t"d"\t"s}' "$TMP/log" > "$TMP/last.tsv"

# 2) Lista filtrada (quotePath desactivado: rutas UTF-8 sin entrecomillar)
git -c core.quotePath=false ls-files | grep -E '\.(md|py|json|yml|sh|txt|cfg|ini|toml)$' > "$TMP/files.txt"

# 3) Tamanos y fechas por lotes (stat devuelve size|mtime|ruta; se pasa a TSV etiquetado S)
tr '\n' '\0' < "$TMP/files.txt" | xargs -0 stat -c '%s|%Y|%n' > "$TMP/stat.raw" 2>/dev/null
awk -F'|' '{n=NF; p=$n; for(i=3;i<n;i++) p=p"|"$i; print "S\t"p"\t"$1"\t"$2}' "$TMP/stat.raw" > "$TMP/in-stat.txt"

# 4) Banderas: un git grep por bandera sobre todo el repo, etiquetado F
set -f
git -c core.quotePath=false grep -l -I -i -F 'censo del proyecto nox' -- $EXTS > "$TMP/f1.txt" 2>/dev/null || true
git -c core.quotePath=false grep -l -I -i -F 'tipo de fuente'        -- $EXTS > "$TMP/f2.txt" 2>/dev/null || true
git -c core.quotePath=false grep -l -I -i -F 'cobertura de formatos' -- $EXTS > "$TMP/f3.txt" 2>/dev/null || true
git -c core.quotePath=false grep -l -I -i -E 'project ?nox'          -- $EXTS > "$TMP/f4.txt" 2>/dev/null || true
set +f
awk -v t=censo '{print "F\t"t"\t"$0}'       "$TMP/f1.txt" >  "$TMP/in-flags.txt"
awk -v t=tipo '{print "F\t"t"\t"$0}'        "$TMP/f2.txt" >> "$TMP/in-flags.txt"
awk -v t=cobertura '{print "F\t"t"\t"$0}'   "$TMP/f3.txt" >> "$TMP/in-flags.txt"
awk -v t=project_nox '{print "F\t"t"\t"$0}' "$TMP/f4.txt" >> "$TMP/in-flags.txt"
awk '{print "L\t"$0}' "$TMP/last.tsv" > "$TMP/in-last.txt"

# 5) Merge unico etiquetado, en el orden de la lista filtrada
awk -F'\t' 'BEGIN{print "ruta\ttipo\tbytes\tmtime_epoch\tultimo_commit\tautor\tfecha_commit\tmensaje\tbanderas"}
  $1=="S"{ord[++c]=$2; sz[$2]=$3; mt[$2]=$4; next}
  $1=="L"{last[$2]=$3"\t"$4"\t"$5"\t"$6; next}
  $1=="F"{flags[$3]=(($3 in flags)?flags[$3]","$2:$2); next}
  END{for(k=1;k<=c;k++){p=ord[k]; m=split(p,pp,"."); ext=pp[m];
    printf "%s\t%s\t%s\t%s\t%s\t%s\n", p, ext, sz[p], mt[p], last[p], flags[p]}}' \
  "$TMP/in-stat.txt" "$TMP/in-last.txt" "$TMP/in-flags.txt" > "$OUT"
echo "repo=$REPO salida=$OUT archivos=$(($(wc -l < "$OUT")-1)) filtrados=$(wc -l < "$TMP/files.txt")"
