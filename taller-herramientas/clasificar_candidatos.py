#!/usr/bin/env python3
# Procedencia (versionado 2026-12-29): copia de $TMPDIR/clasificar_candidatos.py
# (4.354 B, sha256 bd93f1874d0b9693c7399fbe70a092ad5508167a10dadb61f25294a5113493b7, leido y escaneado: 0 secretos).
# Genero taller-informes/mega-censo-2026-12-22/clasificacion-candidatos-2026-12-23.json en el commit 14c175c
# y su re-corrida 1dfcc51 (2026-12-29) dejo 416 clasificados y 0 pendientes.
# Verificacion 2026-12-29: corrida sandbox del original verbatim (HOME/TMPDIR redirigidos a una copia
# en $TMPDIR/versionar-20261229/sandbox) reproduce 416/0 sin tocar el repo.
# Adaptacion de rutas SOLO al inicio/resolucion (logica de clasificacion intacta):
# - Raiz del repo desde __file__ (taller-herramientas/..); fallback al path historico
#   ~/projects/entorno-de-herramientas-de-trabajo si el censo relativo no existe ahi.
# - $TMPDIR sigue siendo el origen de sync22/; si no esta fijado, fallback a tempfile.gettempdir().
# - Override opcional sin cambiar logica: env CLASIFICAR_SYNC22 = carpeta con miyomi-apps/extensions.json.
"""Clasifica los forks del censo que no están en el catálogo por README y actividad real.
No imprime los README completos: un resumen corto por repositorio."""
import base64
import datetime
import json
import os
import pathlib
import subprocess
import tempfile

def _raiz_repo():
    aqui = pathlib.Path(__file__).resolve().parent.parent
    if (aqui / 'taller-informes/mega-censo-2026-12-22/censo-completo.json').exists():
        return aqui
    return pathlib.Path.home() / 'projects/entorno-de-herramientas-de-trabajo'


RAIZ = _raiz_repo()
T = pathlib.Path(os.environ['TMPDIR']) if os.environ.get('TMPDIR') else pathlib.Path(tempfile.gettempdir())
SYNC22 = pathlib.Path(os.environ['CLASIFICAR_SYNC22']) if os.environ.get('CLASIFICAR_SYNC22') else (T / 'sync22')
HOY = datetime.date.today()
TOPE = 40


def gh(*args):
    r = subprocess.run(['gh', *args], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def norm(u):
    return (u or '').lower().replace('https://', '').replace('http://', '').replace('www.', '').rstrip('/').replace('.git', '')


cat = []
for f in ('miyomi-apps.json', 'miyomi-extensions.json'):
    d = json.load(open(SYNC22 / f))
    cat += d.get('data') if isinstance(d, dict) else d
presentes = {norm(a.get('repoUrl')) for a in cat} | {norm(a.get('upstreamUrl')) for a in cat}

vistos = {}
for r in json.load(open(RAIZ / 'taller-informes/mega-censo-2026-12-22/censo-completo.json'))['repositorios']:
    for f in r.get('forks_listados', []):
        n = f.get('recurso') or ''
        if (f.get('estrellas') or 0) >= 2 and norm(f.get('url')) not in presentes:
            vistos[n] = f.get('estrellas') or 0

salida_previa = RAIZ / 'taller-informes/mega-censo-2026-12-22/clasificacion-candidatos-2026-12-23.json'
previas = json.loads(salida_previa.read_text(encoding='utf-8'))['clasificados'] if salida_previa.exists() else []
ya = {f['repo'] for f in previas}
pendientes = {k: v for k, v in vistos.items() if k not in ya}
print(f'  ya clasificados: {len(ya)} · pendientes: {len(pendientes)}')
filas = []
for repo, estrellas in sorted(pendientes.items(), key=lambda kv: -kv[1])[:TOPE]:
    meta = gh('api', f'repos/{repo}', '--jq', '{pushed: .pushed_at[:10], archived: .archived, desc: .description, fork: .fork, parent: .parent.full_name, lic: .license.spdx_id, stars: .stargazers_count}')
    if not meta:
        filas.append({'repo': repo, 'clase': 'sin acceso', 'evidencia': '404 o límite de API'})
        continue
    m = json.loads(meta)
    rel = gh('api', f'repos/{repo}/releases/latest', '--jq', '.tag_name')
    readme = gh('api', f'repos/{repo}/readme', '--jq', '.content')
    texto = base64.b64decode(readme).decode('utf-8', 'replace') if readme else ''
    lineas_utiles = [l.strip().lstrip('#').strip() for l in texto.splitlines() if l.strip() and not l.strip().startswith(('<', '!', '[![', '|', '```'))]
    titulo = (lineas_utiles[0] if lineas_utiles else '')[:80]
    resumen = ' '.join(lineas_utiles[1:3])[:180]
    señales = [s for s in ('fork', 'based on', 'features', 'changes', 'upstream', 'unstable', 'personal', 'experimental') if s in texto.lower()]
    dias = (HOY - datetime.date.fromisoformat(m['pushed'])).days
    bajo = texto.lower()
    if any(x in bajo for x in ('personal fork', 'personal app', 'personal build', 'my own fork', 'will break', 'not for public use', 'unstable fork')):
        clase = 'personal'
    elif m['archived'] or dias > 180:
        clase = 'inactivo'
    elif not rel and not m['desc'] and len(texto) < 3000:
        clase = 'espejo/personal'
    elif rel and (m['desc'] or señales):
        clase = 'proyecto propio'
    else:
        clase = 'revisar'
    filas.append({'repo': repo, 'clase': clase, 'estrellas': m['stars'], 'push': m['pushed'], 'dias': dias,
                  'release': rel or '-', 'licencia': m['lic'], 'fork_de': m['parent'] or '-',
                  'titulo': titulo, 'resumen': resumen, 'senales': señales, 'readme_bytes': len(texto)})
    print(f"  {repo:42} {clase:16} ★{m['stars']:<5} push {m['pushed']} ({dias:3}d) rel {rel or '-':16} · {titulo[:50]}")

salida = salida_previa
previas = []
if salida_previa.exists():
    previas = json.loads(salida_previa.read_text(encoding='utf-8'))['clasificados']
unidas = list({x['repo']: x for x in previas + filas}.values())
salida.write_text(json.dumps({'fecha': HOY.isoformat(), 'candidatos_totales': len(vistos), 'clasificados': unidas}, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
import collections
c = collections.Counter(f['clase'] for f in filas)
print(f"\ncandidatos totales: {len(vistos)} · clasificados ahora: {len(filas)} · {dict(c)}")
print('escrito', salida)
