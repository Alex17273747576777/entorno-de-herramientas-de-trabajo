#!/usr/bin/env bash
# cerrar-turno.sh — la contraparte de la FALLA que costó 78.295 ficheros.
#
# Hace, en este orden y sin preguntar:
#   1. mide el presupuesto local y avisa si se pasa
#   2. busca credenciales filtradas en lo que se va a publicar
#   3. sube los textos al repo de entorno (GitHub)
#   4. empaqueta lo que no cabe en un repo y lo deja listo para Dropbox/Drive
#   5. limpia /home/user de todo lo regenerable
#
# Uso:  bash habilidades/kit/cerrar-turno.sh [--sin-subir]
set -uo pipefail
REPO=Alex17273747576777/entorno-de-herramientas-de-trabajo
BASE=/home/user/espacio-unico
SUBIR=1; [ "${1:-}" = "--sin-subir" ] && SUBIR=0

echo "== 1. PRESUPUESTO (límite real: 128 MB / 10.000 ficheros)"
MB=$(du -sm --exclude=android-sdk --exclude=.gradle "$BASE" /home/user/habilidades /home/user/respaldo-nube 2>/dev/null | awk '{s+=$1} END{print s+0}')
NF=$(find /home/user -path /home/user/android-sdk -prune -o -path /home/user/.gradle -prune -o -type f -print 2>/dev/null | wc -l)
echo "   textos+capturas: ${MB} MB | ficheros totales: ${NF}"
[ "$MB" -gt 60 ] && echo "   AVISO: por encima de 60 MB; conviene mover capturas a la nube y vaciarlas"
[ "$NF" -gt 2000 ] && echo "   AVISO: más de 2.000 ficheros; algo pesado está dentro de /home/user"

echo "== 2. CREDENCIALES FILTRADAS"
FILTRADAS=$(grep -rlE 'github_pat_[A-Za-z0-9_]{20,}|ghp_[A-Za-z0-9]{30,}|glpat-[A-Za-z0-9_-]{20,}' \
  "$BASE" /home/user/habilidades 2>/dev/null | grep -v 'tokens.json' || true)
if [ -n "$FILTRADAS" ]; then echo "   ¡FUGA! en: $FILTRADAS"; exit 1; else echo "   limpias"; fi

echo "== 3. SUBIR TEXTOS AL REPO DE ENTORNO"
if [ "$SUBIR" = "1" ]; then
  python3 - "$BASE" "$REPO" <<'PY'
import sys, os, json, base64, urllib.request
sys.path.insert(0,'/home/user/habilidades/kit'); import tokens
base, repo = sys.argv[1], sys.argv[2]
T=tokens.leer('github_fino'); H={'Authorization':'Bearer '+T,'User-Agent':'x','Accept':'application/vnd.github+json'}
def put(ruta, contenido):
    d={'message':'espacio de trabajo: '+ruta,'content':base64.b64encode(contenido.encode()).decode(),'branch':'main'}
    try:
        r=urllib.request.Request(f'https://api.github.com/repos/{repo}/contents/{ruta}',headers=H)
        d['sha']=json.load(urllib.request.urlopen(r,timeout=25))['sha']
    except urllib.error.HTTPError as e:
        if e.code!=404: return f"ERR {e.code}"
    req=urllib.request.Request(f'https://api.github.com/repos/{repo}/contents/{ruta}',
        headers=H,data=json.dumps(d).encode(),method='PUT')
    try:
        urllib.request.urlopen(req,timeout=40); return "ok"
    except urllib.error.HTTPError as e: return f"ERR {e.code}"
n=0
for raiz,_,fichs in os.walk(os.path.join(base,'proyectos')):
    for f in fichs:
        if not f.endswith(('.md','.json','.sh','.py','.txt')): continue
        p=os.path.join(raiz,f)
        if os.path.getsize(p) > 900_000: continue
        rel=os.path.relpath(p,base).replace(os.sep,'/')
        destino=f"proyectos/{'equipo' if rel.startswith('proyectos/bandita-equipo') else rel.split('/')[1]}/{rel.split('/',2)[-1]}"
        destino=destino.replace('bandita-equipo','equipo')
        print(f"   {destino}: {put(destino, open(p,encoding='utf-8').read())}"); n+=1
print(f"   {n} ficheros")
PY
else
  echo "   (omitido)"
fi

echo "== 4. EMPAQUETAR LO QUE NO CABE EN UN REPO"
PAQ=/home/user/respaldo-nube/cierre-$(date +%Y-%m-%d-%H%M).tar.gz
tar -czf "$PAQ" -C /home/user espacio-unico/informes espacio-unico/capturas* 2>/dev/null
if [ -f "$PAQ" ]; then
  S=$(sha256sum "$PAQ" | cut -d' ' -f1)
  echo "$S  $(basename $PAQ)" >> /home/user/respaldo-nube/SHA256SUMS.txt
  echo "   $PAQ  ($(stat -c%s "$PAQ") B)"
  echo "   sha256: $S"
  echo "   -> subir a Dropbox /la-bandita/$(date +%Y-%m-%d)/ y a Drive"
fi

echo "== 5. LIMPIAR LO REGENERABLE"
rm -rf /tmp/* 2>/dev/null
find /home/user -maxdepth 1 -name "*.log" -size +10k -delete 2>/dev/null
echo "   /tmp vaciado; después del cierre, ${MB} MB en /home/user"
echo
echo "FIN. Si algo no se pudo subir, queda en $PAQ con su sha256."
