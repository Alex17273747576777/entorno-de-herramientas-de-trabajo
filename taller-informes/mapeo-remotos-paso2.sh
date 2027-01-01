#!/bin/bash
# mapeo-remotos-paso2.sh — Paso 2 del Mega-Censo Unificado (2027-01-01)
# Mapea los remotos del dueno en GitHub (via gh api autenticado) y GitLab
# (API publica) y genera mapeo-remotos-paso2.json con las claves pedidas:
# reposGitHub, reposGitLab, total, reposConDocPub25, origenAnnotaciones.
# Sin Python: gh + curl + jq + git local. Los conteos de pulls/releases/
# branches vienen de la API (per_page=100; si un repo superara 100 se
# truncaria: ninguno de los propios llega, consta como limite del metodo).
set -u
OUT="${1:?falta salida.json}"
HOME_PROJ="/data/user/0/ai.antialp/files/home/projects"
TMP=$(mktemp -d "${TMPDIR:-.}/mapeo.XXXXXX"); trap 'rm -rf "$TMP"' EXIT
USER_GH="Alex17273747576777"

gh api --paginate "users/$USER_GH/repos?per_page=100&type=owner" > "$TMP/gh-raw.json" 2>/dev/null
jq -s 'if length==1 then .[0] else add end' "$TMP/gh-raw.json" > "$TMP/gh.json"

local_info() { # $1 = repo local path (o vacio) -> imprime "submodulos|refsREADME"
  if [ -n "${1:-}" ] && [ -d "$1/.git" ]; then
    sm="no"; [ -f "$1/.gitmodules" ] && sm="si"
    refs=$(git -C "$1" grep -i -l -E 'bitbucket|azure' -- 'README*' 'readme*' 2>/dev/null | tr '\n' ',' | sed 's/,$//')
    printf '%s|%s' "$sm" "${refs:-ninguna}"
  else printf 'no-local|no-verificado'; fi
}

jq -r '.[].full_name' "$TMP/gh.json" | while IFS= read -r r; do
  br=$(gh api "repos/$r/branches?per_page=100" 2>/dev/null | jq 'length' 2>/dev/null); br=${br:-0}
  po=$(gh api "repos/$r/pulls?state=open&per_page=100" 2>/dev/null | jq 'length' 2>/dev/null); po=${po:-0}
  pc=$(gh api "repos/$r/pulls?state=closed&per_page=100" 2>/dev/null | jq 'length' 2>/dev/null); pc=${pc:-0}
  rel=$(gh api "repos/$r/releases?per_page=100" 2>/dev/null | jq 'length' 2>/dev/null); rel=${rel:-0}
  short="${r#*/}"; lp=""; [ -d "$HOME_PROJ/$short" ] && lp="$HOME_PROJ/$short"
  [ "$short" = "edit" ] && lp="$HOME_PROJ/fmhy-edit"
  li=$(local_info "$lp"); sm="${li%%|*}"; refs="${li##*|}"
  jq --arg r "$r" --argjson br "$br" --argjson po "$po" --argjson pc "$pc" --argjson rel "$rel" --arg sm "$sm" --arg refs "$refs" \
    '.[] | select(.full_name==$r) | {
       full_name, url: .html_url, description, stars: .stargazers_count, forks: .forks_count,
       created_at, updated_at, pushed_at, license: (.license.spdx_id // "none"),
       default_branch, fork, open_issues_count,
       branches: $br, pulls_open: $po, pulls_closed: $pc, releases: $rel,
       submodules_local: $sm, bitbucket_azure_en_readme_local: $refs }' "$TMP/gh.json" >> "$TMP/gh-frag.json"
done
jq -s '.' "$TMP/gh-frag.json" > "$TMP/gh-array.json"

UID_GL=$(curl -s -m 20 "https://gitlab.com/api/v4/users?username=$USER_GH" | jq -r '.[0].id // empty')
curl -s -m 30 "https://gitlab.com/api/v4/users/$UID_GL/projects?owned=true&per_page=100" > "$TMP/gl.json"
jq -r '.[] | "\(.id) \(.path_with_namespace)"' "$TMP/gl.json" | while IFS= read -r line; do
  id="${line%% *}"; pwn="${line#* }"
  br=$(curl -s -m 20 "https://gitlab.com/api/v4/projects/$id/repository/branches?per_page=100" | jq 'length' 2>/dev/null); br=${br:-0}
  short="${pwn#*/}"; lp=""; [ -d "$HOME_PROJ/$short" ] && lp="$HOME_PROJ/$short"
  li=$(local_info "$lp"); sm="${li%%|*}"; refs="${li##*|}"
  jq --argjson id "$id" --argjson br "$br" --arg sm "$sm" --arg refs "$refs" \
    '.[] | select(.id==$id) | {
       full_name: .path_with_namespace, url: .web_url, description, stars: .star_count,
       forks: .forks_count, created_at, updated_at: .last_activity_at, license: "no expuesto por la API publica de lista",
       default_branch, fork: .fork, open_issues_count: .open_issues_count,
       branches: $br, pulls_open: "MR: ver API autenticada", pulls_closed: "MR: ver API autenticada",
       releases: "ver API autenticada", submodules_local: $sm, bitbucket_azure_en_readme_local: $refs }' "$TMP/gl.json" >> "$TMP/gl-frag.json"
done
[ -f "$TMP/gl-frag.json" ] && jq -s '.' "$TMP/gl-frag.json" > "$TMP/gl-array.json" || echo '[]' > "$TMP/gl-array.json"

PUB25='[]'
for lp in "$HOME_PROJ/la-bandita-archivo" "$HOME_PROJ/entorno-de-herramientas-de-trabajo"; do
  if git -C "$lp" ls-files 2>/dev/null | grep -q '25-extensiones-en-espanol'; then
    PUB25=$(printf '%s' "$PUB25" | jq --arg n "$(basename "$lp")" '. + [$n]')
  fi
done

jq -n --slurpfile gh "$TMP/gh-array.json" --slurpfile gl "$TMP/gl-array.json" --argjson pub25 "$PUB25" '{
  reposGitHub: $gh[0], reposGitLab: $gl[0],
  total: {github: ($gh[0]|length), gitlab: ($gl[0]|length), suma_listados: (($gh[0]|length)+($gl[0]|length))},
  reposConDocPub25: $pub25,
  origenAnnotaciones: "Memoria Jarvis (truncada en la regla de issues) + reglas/ en entorno-de-herramientas-de-trabajo (fuente autoritativa) + informe de verificacion 2027-01-01 (taller-informes/verificacion-chat-anterior-20270101.md, ambiguedades A1-A8) + esquema docs/esquema-mega-censo-unificado.md en la-bandita-archivo (borrador ac36f927d)",
  generado: "2027-01-01", metodo: "gh api --paginate users/Alex17273747576777/repos + conteos por repo (branches/pulls/releases per_page=100); GitLab API publica por usuario (id 33408968); submodulos y refs Bitbucket/Azure solo en clones locales",
  limites: ["GitLab sin autenticacion: pueden faltar proyectos privados y conteos de MR/releases; se completa con token del dueno si lo autoriza via glab/gh", "per_page=100 trunca conteos >100 (ningun repo propio llega)", "stars=1 uniforme en GitHub = estrella del propietario, tal como devuelve la API", "Bitbucket/Azure DevOps no existen como remotos del dueno (Codeberg abandonado): solo se registran menciones en textos historicos"]
}' > "$OUT"
echo "salida=$OUT github=$(jq '.reposGitHub|length' "$OUT") gitlab=$(jq '.reposGitLab|length' "$OUT") pub25=$(jq -c '.reposConDocPub25' "$OUT")"
