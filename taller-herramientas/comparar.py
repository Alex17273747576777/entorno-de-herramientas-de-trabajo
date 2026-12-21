#!/usr/bin/env python3
"""comparar.py · compara una carpeta local con su carpeta en el repositorio remoto, y sincroniza.

Qué hace:
  · Descarga el árbol remoto (API de git, solo lectura) y calcula el sha de blob de cada
    fichero local igual que git (sha1 de "blob <n>\\0" + datos): la comparación es exacta,
    no por tamaño.
  · Informa en detalle por fichero: = igual · M modificado · A solo local · D solo remoto.
  · --sincronizar subir : empuja los A/M con empujar_por_api.py (un solo commit).
  · --sincronizar bajar : trae los D (y los M solo con --forzar, porque pisarían trabajo local).
  · --todos : lo hace para cada repo de repos.txt que tenga carpeta local.

Qué no hace: no borra ficheros remotos jamás; no pisa cambios locales sin --forzar;
no imprime el token.
"""
import argparse
import hashlib
import json
import pathlib
import subprocess
import sys
import urllib.error
import urllib.request

EXCLUIR = {"__pycache__", ".git", ".pytest_cache", ".sync"}
SUFIJOS_FUERA = {".pyc", ".log"}


def token() -> str:
    return subprocess.run(["gh", "auth", "token"], capture_output=True, text=True, check=True).stdout.strip()


def api(repo: str, tok: str, ruta: str):
    req = urllib.request.Request(
        f"https://api.github.com/repos/{repo}/{ruta}",
        headers={"Authorization": f"Bearer {tok}", "Accept": "application/vnd.github+json",
                 "User-Agent": "Marea-AntiGem"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def api_crudo(url: str, tok: str) -> bytes:
    req = urllib.request.Request(url, headers={"Authorization": f"Bearer {tok}",
                                               "Accept": "application/vnd.github.raw",
                                               "User-Agent": "Marea-AntiGem"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def sha_blob(datos: bytes) -> str:
    return hashlib.sha1(b"blob %d\0" % len(datos) + datos, usedforsecurity=False).hexdigest()


def rama(repo: str, tok: str) -> str:
    for r in ("main", "master"):
        try:
            api(repo, tok, f"git/ref/heads/{r}")
            return r
        except urllib.error.HTTPError:
            continue
    raise SystemExit(f"{repo}: no tiene main ni master")


def arbol_remoto(repo: str, tok: str, rama_: str, destino: str) -> dict:
    cabeza = api(repo, tok, f"git/ref/heads/{rama_}")["object"]["sha"]
    arbol = api(repo, tok, f"git/trees/{cabeza}?recursive=1")
    pref = destino.strip("/")
    salida = {}
    for e in arbol["tree"]:
        if e["type"] != "blob":
            continue
        ruta = e["path"]
        if pref:
            if not ruta.startswith(pref + "/"):
                continue
            ruta = ruta[len(pref) + 1:]
        salida[ruta] = e["sha"]
    return salida


def ficheros_locales(carpeta: pathlib.Path) -> dict:
    salida = {}
    for f in sorted(carpeta.rglob("*")):
        if not f.is_file() or any(p in EXCLUIR for p in f.parts) or f.suffix in SUFIJOS_FUERA:
            continue
        salida[f.relative_to(carpeta).as_posix()] = sha_blob(f.read_bytes())
    return salida


def comparar(repo: str, carpeta: pathlib.Path, destino: str, tok: str) -> dict:
    rama_ = rama(repo, tok)
    remoto = arbol_remoto(repo, tok, rama_, destino)
    local = ficheros_locales(carpeta)
    iguales = sorted(k for k in local if remoto.get(k) == local[k])
    modificados = sorted(k for k in local if k in remoto and remoto[k] != local[k])
    añadidos = sorted(k for k in local if k not in remoto)
    borrados = sorted(k for k in remoto if k not in local)
    return {"repo": repo, "rama": rama_, "destino": destino, "carpeta": str(carpeta),
            "iguales": iguales, "modificados": modificados, "añadidos": añadidos, "borrados": borrados}


def imprime(d: dict, detalle: bool) -> None:
    estado = "EN LÍNEA" if not (d["modificados"] or d["añadidos"] or d["borrados"]) else "CON DIFERENCIAS"
    print(f"  {d['repo']:44s} = {len(d['iguales']):4d}  M {len(d['modificados']):3d}  A {len(d['añadidos']):3d}  D {len(d['borrados']):3d}  → {estado}")
    if detalle:
        for k in d["modificados"]:
            print("     M", k)
        for k in d["añadidos"]:
            print("     A", k)
        for k in d["borrados"]:
            print("     D", k)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo")
    ap.add_argument("--carpeta")
    ap.add_argument("--destino", default="")
    ap.add_argument("--todos", action="store_true")
    ap.add_argument("--detalle", action="store_true")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--sincronizar", choices=["subir", "bajar"])
    ap.add_argument("--forzar", action="store_true")
    a = ap.parse_args()
    tok = token()
    taller = pathlib.Path(__file__).resolve().parents[1]

    trabajos = []
    if a.todos:
        for linea in (taller / "repos.txt").read_text(encoding="utf-8").split():
            if (taller / linea).is_dir():
                trabajos.append((f"Alex17273747576777/{linea}", taller / linea, ""))
    elif a.repo and a.carpeta:
        trabajos.append((a.repo, pathlib.Path(a.carpeta).expanduser().resolve(), a.destino))
    else:
        ap.error("usa --todos o --repo + --carpeta")

    resultados = []
    for repo, carpeta, destino in trabajos:
        d = comparar(repo, carpeta, destino, tok)
        resultados.append(d)
        imprime(d, a.detalle)
        if a.sincronizar == "subir" and (d["modificados"] or d["añadidos"]):
            cmd = [sys.executable, str(pathlib.Path(__file__).parent / "empujar_por_api.py"),
                   "--repo", repo, "--raiz", str(carpeta), "--mensaje",
                   f"taller: subida automática de {len(d['modificados']) + len(d['añadidos'])} fichero(s) locales"]
            if destino:
                cmd += ["--rama", d["rama"]]
            cmd += d["modificados"] + d["añadidos"]
            if destino:
                print("     aviso: --destino no se usa al subir con empujar_por_api (rutas relativas a la raíz)")
            r = subprocess.run(cmd, capture_output=True, text=True, check=False)
            print("     ", (r.stdout or r.stderr).strip().splitlines()[-1] if (r.stdout or r.stderr) else "sin salida")
        elif a.sincronizar == "bajar":
            if d["modificados"] and not a.forzar:
                print(f"     {len(d['modificados'])} modificado(s) NO se bajan sin --forzar (pisarían trabajo local)")
            bajables = d["borrados"] + (d["modificados"] if a.forzar else [])
            for k in bajables:
                url = f"https://api.github.com/repos/{repo}/contents/{(d['destino'] + '/' if d['destino'] else '')}{k}?ref={d['rama']}"
                destino_local = carpeta / k
                destino_local.parent.mkdir(parents=True, exist_ok=True)
                destino_local.write_bytes(api_crudo(url, tok))
            if bajables:
                print(f"     bajados {len(bajables)} fichero(s)")

    if a.json:
        salida = taller / "_trabajo" / "comparacion.json"
        salida.write_text(json.dumps(resultados, ensure_ascii=False, indent=1), encoding="utf-8")
        print("  JSON:", salida)
    return 0


if __name__ == "__main__":
    sys.exit(main())
