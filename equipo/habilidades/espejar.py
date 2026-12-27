#!/usr/bin/env python3
"""ESPEJAR · publicar en las tres forjas y comprobarlo leyendo de vuelta.

Existe porque durante varios turnos escribí un script nuevo cada vez para lo mismo, y porque
cada espejo falló por un motivo distinto que nadie recordaba:

  · GitLab devolvía 404 porque la ruta del fichero hay que codificarla ENTERA (%2F, barras incluidas).
  · Codeberg devolvía 404 porque su usuario NO es el de GitLab:
        Codeberg  Alex1727374757677   (13 dígitos)
        GitLab    Alex17273747576777  (14 dígitos)
    El mismo patrón para las dos parece un token roto y no lo es.
  · GitHub necesita el `sha` para actualizar un fichero que ya existe.

Y aplica H-N02/H-N05: **no se declara subido hasta leer el tamaño de vuelta en las tres**.

Uso:
    python3 espejar.py <ruta_en_repo> <fichero_local> "<mensaje>"
    python3 espejar.py --solo-verificar <ruta_en_repo>
    python3 espejar.py --autoprueba
"""
from __future__ import annotations

import base64
import json
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'proyectos/equipo/herramientas'))

REPO = 'entorno-de-herramientas-de-trabajo'
USUARIO = {
    'github': 'Alex17273747576777',
    'gitlab': 'Alex17273747576777',
    'codeberg': 'Alex1727374757677',   # 13 dígitos: NO es el mismo usuario
}
RAMA = 'main'


def token(nombre: str) -> str:
    import tokens  # noqa: PLC0415
    return tokens.leer('github_fino' if nombre == 'github' else nombre)


# --- URL de cada forja ---------------------------------------------------------------------------
def url_github(ruta: str) -> str:
    return f'https://api.github.com/repos/{USUARIO["github"]}/{REPO}/contents/{urllib.parse.quote(ruta, safe="/")}'


def url_gitlab(ruta: str) -> str:
    proyecto = urllib.parse.quote(f'{USUARIO["gitlab"]}/{REPO}', safe='')      # barras -> %2F
    fichero = urllib.parse.quote(ruta, safe='')                                 # barras -> %2F
    return f'https://gitlab.com/api/v4/projects/{proyecto}/repository/files/{fichero}'


def url_codeberg(ruta: str) -> str:
    return f'https://codeberg.org/api/v1/repos/{USUARIO["codeberg"]}/{REPO}/contents/{urllib.parse.quote(ruta, safe="/")}'


def cabeceras(nombre: str) -> dict[str, str]:
    if nombre == 'github':
        return {'Authorization': 'Bearer ' + token(nombre), 'User-Agent': 'espejar',
                'Accept': 'application/vnd.github+json'}
    if nombre == 'gitlab':
        return {'PRIVATE-TOKEN': token(nombre)}
    return {'Authorization': 'token ' + token(nombre)}


# --- operaciones ---------------------------------------------------------------------------------
def subir(nombre: str, ruta: str, contenido: str, mensaje: str) -> str:
    cab = dict(cabeceras(nombre))
    cab['Content-Type'] = 'application/json'
    if nombre == 'github':
        u = url_github(ruta)
        sha = None
        try:
            d = json.load(urllib.request.urlopen(urllib.request.Request(u, headers=cab), timeout=25))
            sha = d['sha']
        except urllib.error.HTTPError:
            pass
        cuerpo = {'message': mensaje, 'content': base64.b64encode(contenido.encode()).decode(),
                  'branch': RAMA}
        if sha:
            cuerpo['sha'] = sha
        metodo = 'PUT'
    elif nombre == 'gitlab':
        u = url_gitlab(ruta)
        existe = False
        try:
            urllib.request.urlopen(urllib.request.Request(f'{u}?ref={RAMA}', headers=cab), timeout=25)
            existe = True
        except urllib.error.HTTPError:
            pass
        cuerpo = {'branch': RAMA, 'content': contenido, 'commit_message': mensaje, 'encoding': 'text'}
        metodo = 'PUT' if existe else 'POST'
    else:
        u = url_codeberg(ruta)
        sha = None
        try:
            d = json.load(urllib.request.urlopen(urllib.request.Request(u, headers=cab), timeout=25))
            sha = d.get('sha')
        except urllib.error.HTTPError:
            pass
        cuerpo = {'branch': RAMA, 'message': mensaje,
                  'content': base64.b64encode(contenido.encode()).decode()}
        if sha:
            cuerpo['sha'] = sha
        metodo = 'PUT' if sha else 'POST'
    req = urllib.request.Request(u, headers=cab, data=json.dumps(cuerpo).encode(), method=metodo)
    try:
        urllib.request.urlopen(req, timeout=45)
        return 'subido'
    except urllib.error.HTTPError as e:
        return f'ERR {e.code} {e.read().decode()[:100]}'


def tamano(nombre: str, ruta: str) -> int | None:
    cab = cabeceras(nombre)
    try:
        if nombre == 'github':
            d = json.load(urllib.request.urlopen(urllib.request.Request(url_github(ruta), headers=cab), timeout=25))
            return d.get('size')
        if nombre == 'gitlab':
            d = json.load(urllib.request.urlopen(urllib.request.Request(f'{url_gitlab(ruta)}?ref={RAMA}', headers=cab), timeout=25))
            return d.get('size')
        d = json.load(urllib.request.urlopen(urllib.request.Request(url_codeberg(ruta), headers=cab), timeout=25))
        return d.get('size')
    except urllib.error.HTTPError:
        return None


def verificar(ruta: str, esperado: int | None) -> tuple[bool, dict]:
    """H-N02: tres lecturas. Si una falla, se dice «sin medir», no «sincronizado»."""
    tamanos = {n: tamano(n, ruta) for n in USUARIO}
    if esperado is None:
        ok = all(v is not None and v > 0 for v in tamanos.values())
        return ok, tamanos
    ok = all(v == esperado for v in tamanos.values())
    return ok, tamanos


def publicar(ruta: str, local: str, mensaje: str) -> int:
    contenido = Path(local).read_text(encoding='utf-8')
    esperado = len(contenido.encode())     # el tamaño que las tres deben devolver
    for nombre in USUARIO:
        print(f'  {nombre:<9} {subir(nombre, ruta, contenido, mensaje)}')
    ok, tamanos = verificar(ruta, esperado)
    print(f'  verificación (esperado {esperado} B): ' +
          ' · '.join(f'{n} {v}' for n, v in tamanos.items()))
    print(f'  VEREDICTO: {"SINCRONIZADO en las tres" if ok else "DESACUADRE"}')
    return 0 if ok else 1


def autoprueba() -> int:
    fallos = 0
    # 1. Codeberg y GitLab NO son el mismo usuario (el fallo que costó dos 404 y un turno entero)
    if USUARIO['codeberg'] == USUARIO['gitlab']:
        print('  FALLO: el usuario de Codeberg vuelve a ser el de GitLab'); fallos += 1
    if len(USUARIO['codeberg'].lstrip('Alex')) != 13 or len(USUARIO['gitlab'].lstrip('Alex')) != 14:
        print('  FALLO: los dígitos de usuario no son 13 y 14'); fallos += 1
    # 2. GitLab codifica las barras de la ruta
    u = url_gitlab('proyectos/nox/informe.md')
    if '%2F' not in u or '/' in u.split('/files/')[1]:
        print(f'  FALLO: GitLab no codifica las barras -> {u}'); fallos += 1
    # 3. GitHub y Codeberg NO las codifican (serían 404)
    if urllib.parse.quote('a/b.md', safe='/') != 'a/b.md':
        print('  FALLO: GitHub/Codeberg codificarían las barras'); fallos += 1
    # 4. los tokens necesarios existen
    for nombre in USUARIO:
        try:
            if not token(nombre):
                print(f'  FALLO: token vacío para {nombre}'); fallos += 1
        except Exception as e:  # noqa: BLE001
            print(f'  FALLO: no se pudo leer el token de {nombre}: {e}'); fallos += 1
    print(f'  autoprueba espejar: 6 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if not argv or '--help' in argv or '-h' in argv:
        print(__doc__)
        return 0
    if argv[0] == '--autoprueba':
        return autoprueba()
    if argv[0] == '--solo-verificar' and len(argv) >= 2:
        ok, tamanos = verificar(argv[1], None)
        print(' · '.join(f'{n} {v}' for n, v in tamanos.items()))
        return 0 if ok else 1
    if len(argv) >= 3:
        return publicar(argv[0], argv[1], argv[2])
    print(__doc__)
    return 2


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1:]))
