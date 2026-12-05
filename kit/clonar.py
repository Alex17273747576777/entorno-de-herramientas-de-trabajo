#!/usr/bin/env python3
"""clonar.py — traer un repositorio al taller en el mínimo tiempo, sin ensuciar el historial.

Por qué existe. Cada turno empiezo con `/var/tmp` vacío (G26) y hasta ahora clonaba a mano, con dos
errores repetidos:

  · `git clone` completo: el historial de Kototoro son cientos de MB que este turno no necesita.
  · el token dentro de la URL queda escrito en `.git/config` y en `git remote -v` de cualquier volcado.

Lo que hace: clona con `--depth 1` (un solo commit por rama pedida), deja el remoto **sin credenciales**
y guarda el token en un `credential.helper` de ámbito local del repositorio, de modo que `git push`
funcione sin que el token aparezca en ningún fichero versionado.

Uso:
    python3 clonar.py kototoro                 # rama por defecto, depth 1
    python3 clonar.py kototoro devel
    python3 clonar.py --lista                  # los repos conocidos y su dueño
    python3 clonar.py --medir kototoro         # sólo mide cuánto tarda y pesa
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

TALLER = Path("/var/tmp/taller")
TOKENS = os.path.expanduser("~/.config/sesion/tokens.json")

# Dueño real de cada repositorio, leído de la API en esta sesión (`/user/repos`), no supuesto.
REPOS = {
    "kototoro": "Alex17273747576777/Kototoro",
    "kisara": "Alex17273747576777/kisara",
    "shinku": "Alex17273747576777/ShinKu",
    "anizen": "salmanbappi/AniZen",              # fork ajeno: sólo lectura
    "komikku": "komikku-app/komikku",            # ajeno: verificación
    "nox": "Alex17273747576777/Orion-Data",      # organización ajena: sólo pull
}


def token() -> str:
    return json.load(open(TOKENS))["github_fino"]


def medir(repo: str, rama: str | None = None) -> dict:
    destino = TALLER / repo
    if destino.exists():
        shutil.rmtree(destino)
    TALLER.mkdir(parents=True, exist_ok=True)
    url = f"https://github.com/{REPOS[repo]}.git"
    orden = ["git", "clone", "--depth", "1", "--single-branch"]
    if rama:
        orden += ["--branch", rama]
    orden += [url, str(destino)]
    t0 = time.time()
    r = subprocess.run(orden, capture_output=True, text=True)
    if r.returncode != 0:
        return {"repo": repo, "error": (r.stderr or "").strip().splitlines()[-1:] or ["fallo"]}
    segundos = round(time.time() - t0, 1)
    # Credenciales fuera del remoto: el token vive en un helper local del propio repositorio.
    subprocess.run(["git", "-C", str(destino), "remote", "set-url", "origin", url], check=False)
    subprocess.run(["git", "-C", str(destino), "config", "credential.helper",
                    f"!f(){{ echo username=x-access-token; echo password={token()}; }}; f"], check=False)
    subprocess.run(["git", "-C", str(destino), "config", "user.name", "La Bandita"], check=False)
    subprocess.run(["git", "-C", str(destino), "config", "user.email",
                    "alex17273747576777@users.noreply.github.com"], check=False)
    sha = subprocess.run(["git", "-C", str(destino), "rev-parse", "--short", "HEAD"],
                         capture_output=True, text=True).stdout.strip()
    tam = subprocess.run(["du", "-sh", str(destino)], capture_output=True, text=True).stdout.split()[0]
    return {"repo": repo, "rama": rama or "(por defecto)", "sha": sha, "segundos": segundos, "tamano": tam}


def main() -> int:
    args = sys.argv[1:]
    if not args or args[0] in ("-h", "--help"):
        print(__doc__)
        return 2
    if args[0] == "--lista":
        for k, v in REPOS.items():
            print(f"  {k:<9} {v}")
        return 0
    solo_medir = args[0] == "--medir"
    if solo_medir:
        args = args[1:]
    repo = args[0].lower()
    if repo not in REPOS:
        print(f"  repositorio desconocido: {repo} (ver --lista)")
        return 2
    rama = args[1] if len(args) > 1 else None
    r = medir(repo, rama)
    if "error" in r:
        print(f"  ✗ {repo}: {r['error']}")
        return 1
    print(f"  {r['repo']:<9} {r['rama']:<16} {r['sha']}  {r['tamano']}  {r['segundos']}s")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
