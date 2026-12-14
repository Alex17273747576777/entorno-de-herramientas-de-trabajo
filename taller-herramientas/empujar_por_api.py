#!/usr/bin/env python3
"""empujar_por_api.py · sube ficheros concretos a cualquier repositorio por la API de git.

Qué hace : crea UN commit con los ficheros indicados (conservando el árbol remoto) y
           actualiza la rama. Después LEE DE VUELTA y compara tamaños (regla B1).
           Reintenta una vez si la rama cambió mientras se preparaba el commit (422),
           sin forzar nunca el ref.
Qué no hace: no borra nada del remoto, no imprime el token, no toca ficheros que no
           se le indican.
Uso:
  empujar_por_api.py --repo OWNER/REPO --raiz CLON --mensaje "..." RUTA1 [RUTA2 ...]
  (las rutas son relativas a --raiz y se suben a la misma ruta del repositorio)
"""
import argparse
import json
import pathlib
import subprocess
import sys
import urllib.error
import urllib.request


def token() -> str:
    return subprocess.run(["gh", "auth", "token"], capture_output=True, text=True, check=True).stdout.strip()


def api(repo, tok, metodo, ruta, datos=None):
    url = f"https://api.github.com/repos/{repo}/{ruta}"
    req = urllib.request.Request(url, data=json.dumps(datos).encode() if datos is not None else None,
                                 method=metodo, headers={
                                     "Authorization": f"Bearer {tok}",
                                     "Accept": "application/vnd.github+json",
                                     "User-Agent": "Marea-AntiGem",
                                     "Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=180) as r:
        return json.load(r)


def empujar(repo: str, raiz: pathlib.Path, ficheros: list[str], mensaje: str, rama: str | None = None) -> str:
    tok = token()

    def una_vez():
        ref = api(repo, tok, "GET", f"git/ref/heads/{rama}") if rama else _rama(repo, tok)
        base = ref["object"]["sha"]
        base_tree = api(repo, tok, "GET", f"git/commits/{base}")["tree"]["sha"]
        entradas = []
        for f in ficheros:
            local = raiz / f
            if not local.is_file():
                raise SystemExit(f"no existe: {local}")
            texto = local.read_text(encoding="utf-8")
            blob = api(repo, tok, "POST", "git/blobs", {"content": texto, "encoding": "utf-8"})
            entradas.append({"path": f, "mode": "100755" if f.endswith((".sh", ".py")) else "100644",
                             "type": "blob", "sha": blob["sha"]})
            print("  blob", f)
        arbol = api(repo, tok, "POST", "git/trees", {"base_tree": base_tree, "tree": entradas})
        commit = api(repo, tok, "POST", "git/commits", {"message": mensaje, "tree": arbol["sha"], "parents": [base]})
        api(repo, tok, "PATCH", f"git/refs/heads/{ref['ref'].split('heads/')[-1]}", {"sha": commit["sha"], "force": False})
        return commit["sha"]

    try:
        sha = una_vez()
    except urllib.error.HTTPError as ex:
        if ex.code != 422:
            raise
        print("  aviso: 422 (la rama cambió); se reintenta una vez, sin forzar")
        sha = una_vez()

    # lectura de vuelta (B1)
    for f in ficheros:
        remoto = api(repo, tok, "GET", f"contents/{f}")
        local = (raiz / f).read_bytes()
        if remoto.get("size") != len(local):
            raise SystemExit(f"FALLO: {f} remoto {remoto.get('size')} B != local {len(local)} B")
    print(f"LEÍDO DE VUELTA: {len(ficheros)} ficheros OK · commit {sha}")
    return sha


_CACHE: dict = {}


def _rama(repo, tok):
    if "r" not in _CACHE:
        try:
            _CACHE["r"] = api(repo, tok, "GET", "git/ref/heads/main")
        except Exception:  # noqa: BLE001
            _CACHE["r"] = api(repo, tok, "GET", "git/ref/heads/master")
    return _CACHE["r"]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--raiz", required=True)
    ap.add_argument("--rama", default=None)
    ap.add_argument("--mensaje", default="taller: actualización verificada")
    ap.add_argument("ficheros", nargs="+")
    a = ap.parse_args()
    empujar(a.repo, pathlib.Path(a.raiz).resolve(), a.ficheros, a.mensaje, a.rama)
    return 0


if __name__ == "__main__":
    sys.exit(main())
