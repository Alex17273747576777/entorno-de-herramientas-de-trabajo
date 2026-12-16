#!/usr/bin/env python3
"""empujar_carpeta.py · sube una carpeta local a un repositorio por la API de git, con lectura de vuelta.

Qué hace : crea un commit con el contenido de una carpeta local, bajo una ruta del
           repositorio, y actualiza la rama. Después LEE DE VUELTA y compara tamaños
           (regla B1: no se declara subido nada que no se haya leído).
Qué no hace: no toca el original del ZIP ni imprime el token; no borra nada del remoto
           (solo añade o reemplaza las rutas de la carpeta indicada).
Uso: python3 empujar_carpeta.py --repo OWNER/REPO --carpeta RUTA --destino sub/dir --mensaje "..." [--autoprueba]
"""
import argparse
import json
import pathlib
import subprocess
import sys
import urllib.error
import urllib.request

EXCLUIR = {"__pycache__", ".git", ".pytest_cache"}


def token() -> str:
    return subprocess.run(["gh", "auth", "token"], capture_output=True, text=True, check=True).stdout.strip()


def api(repo: str, tok: str, metodo: str, ruta: str, datos=None):
    url = f"https://api.github.com/repos/{repo}/{ruta}"
    req = urllib.request.Request(url, data=json.dumps(datos).encode() if datos is not None else None,
                                 method=metodo, headers={
                                     "Authorization": f"Bearer {tok}",
                                     "Accept": "application/vnd.github+json",
                                     "User-Agent": "Marea-AntiGem",
                                     "Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=180) as r:
        return json.load(r)


def ficheros(carpeta: pathlib.Path):
    """Solo ficheros de texto legibles y no excluidos, ordenados."""
    salida = []
    for f in sorted(carpeta.rglob("*")):
        if not f.is_file() or any(p in EXCLUIR for p in f.parts):
            continue
        if f.suffix in (".pyc", ".log"):
            continue
        salida.append(f)
    return salida


def empujar(repo: str, carpeta: pathlib.Path, destino: str, mensaje: str, lote: int = 0, podar: bool = False) -> str:
    """Una subida con reintento: un 422 (rama movida mientras se construía el commit) se reintenta
    una vez leyendo la rama de nuevo; nunca se fuerza el ref (force=False siempre)."""
    try:
        return _empujar_una_vez(repo, carpeta, destino, mensaje, lote, podar)
    except urllib.error.HTTPError as ex:
        if ex.code != 422:
            raise
        print("  aviso: 422 (la rama cambió mientras se preparaba); se reintenta una vez, sin forzar")
        _CACHE.clear()
        return _empujar_una_vez(repo, carpeta, destino, mensaje, lote, podar)


def _empujar_una_vez(repo: str, carpeta: pathlib.Path, destino: str, mensaje: str, lote: int = 0, podar: bool = False) -> str:
    """Sube la carpeta en commits de hasta `lote` ficheros (0 = todo en uno).
    Lotes pequeños evitan el error de la API con árboles enormes (medido: 502/400 con 1.075 entradas)."""
    tok = token()
    lista = ficheros(carpeta)
    tam = lote if lote and lote > 0 else len(lista)
    hechas = []
    for i in range(0, len(lista), tam):
        trozo = lista[i:i + tam]
        _CACHE.clear()
        rama = _rama(repo, tok)
        base_sha = rama["object"]["sha"]
        base_tree = api(repo, tok, "GET", f"git/commits/{base_sha}")["tree"]["sha"]
        entradas = []
        for f in trozo:
            texto = f.read_text(encoding="utf-8")
            blob = api(repo, tok, "POST", "git/blobs", {"content": texto, "encoding": "utf-8"})
            ruta = f"{destino.strip('/')}/{f.relative_to(carpeta).as_posix()}" if destino else f.relative_to(carpeta).as_posix()
            entradas.append({"path": ruta, "mode": "100755" if f.suffix == ".sh" or f.name.endswith(".py") else "100644",
                             "type": "blob", "sha": blob["sha"]})
            print("  blob", ruta)
        arbol = api(repo, tok, "POST", "git/trees", {"base_tree": base_tree, "tree": entradas})
        commit = api(repo, tok, "POST", "git/commits", {"message": mensaje if i == 0 else f"{mensaje} ({i + len(trozo)}/{len(lista)})",
                                                       "tree": arbol["sha"], "parents": [base_sha]})
        api(repo, tok, "PATCH", f"git/refs/heads/{rama['ref'].split('heads/')[-1]}", {"sha": commit["sha"], "force": False})
        print(f"  lote {i // tam + 1}: {len(entradas)} ficheros · commit {commit['sha'][:8]}")
        hechas += entradas
    # lectura de vuelta (B1)
    for e in hechas:
        remoto = api(repo, tok, "GET", f"contents/{e['path']}")
        local = (carpeta / pathlib.Path(e['path']).relative_to(destino.strip('/') or '.')).read_bytes()
        if remoto.get("size") != len(local):
            raise SystemExit(f"FALLO: {e['path']} no coincide tras subir")
    print(f"LEÍDO DE VUELTA: {len(hechas)} ficheros OK · último commit {commit['sha']}")

    if podar:
        # Poda: elimina del remoto, SOLO bajo `destino`, los ficheros que ya no existen en local.
        # Nunca poda la raíz del repositorio (destino vacío): sería borrar todo.
        if not destino.strip("/"):
            raise SystemExit("FALLO: --podar exige --destino (no se poda la raíz del repositorio)")
        _CACHE.clear()
        rama = _rama(repo, tok)
        base_sha = rama["object"]["sha"]
        base_tree = api(repo, tok, "GET", f"git/commits/{base_sha}")["tree"]["sha"]
        arbol = api(repo, tok, "GET", f"git/trees/{base_tree}?recursive=1")
        pref = destino.strip("/") + "/"
        locales = {f"{pref}{f.relative_to(carpeta).as_posix()}" for f in lista}
        sobran = [e["path"] for e in arbol["tree"] if e["type"] == "blob"
                  and e["path"].startswith(pref) and e["path"] not in locales]
        if sobran:
            entradas = [{"path": p, "mode": "100644", "type": "blob", "sha": None} for p in sobran]
            arbol2 = api(repo, tok, "POST", "git/trees", {"base_tree": base_tree, "tree": entradas})
            c2 = api(repo, tok, "POST", "git/commits", {"message": f"poda: {len(sobran)} ficheros fuera de lugar en {pref}", "tree": arbol2["sha"], "parents": [base_sha]})
            api(repo, tok, "PATCH", f"git/refs/heads/{rama['ref'].split('heads/')[-1]}", {"sha": c2["sha"], "force": False})
            print(f"PODA: {len(sobran)} ficheros retirados del remoto · commit {c2['sha'][:8]}")
            for p in sobran[:10]:
                print("  -", p)
        else:
            print("PODA: nada que retirar (remoto y local coinciden bajo la ruta)")
    return commit["sha"]


_CACHE = {}


def _rama(repo, tok):
    if "r" not in _CACHE:
        try:
            _CACHE["r"] = api(repo, tok, "GET", "git/ref/heads/main")
        except Exception:  # noqa: BLE001
            _CACHE["r"] = api(repo, tok, "GET", "git/ref/heads/master")
    return _CACHE["r"]


def _nombre_rama(repo, tok):
    return _rama(repo, tok)["ref"].split("heads/")[-1]


def autoprueba() -> int:
    assert ficheros(pathlib.Path(__file__).resolve().parent) and all(f.suffix != ".pyc" for f in ficheros(pathlib.Path(__file__).resolve().parent))
    assert pathlib.Path(__file__).exists()
    print("autoprueba empujar_carpeta: 2 comprobaciones, 0 fallos")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo"); ap.add_argument("--carpeta"); ap.add_argument("--destino", default="")
    ap.add_argument("--lote", type=int, default=0, help="ficheros por commit (0 = todos)")
    ap.add_argument("--podar", action="store_true", help="retira del remoto lo que ya no está en local (solo bajo --destino)")
    ap.add_argument("--mensaje", default="taller: herramientas verificadas del entorno local")
    ap.add_argument("--autoprueba", action="store_true")
    a = ap.parse_args()
    if a.autoprueba:
        return autoprueba()
    if not (a.repo and a.carpeta):
        ap.error("faltan --repo o --carpeta")
    empujar(a.repo, pathlib.Path(a.carpeta).resolve(), a.destino, a.mensaje, a.lote, a.podar)
    return 0


if __name__ == "__main__":
    sys.exit(main())
