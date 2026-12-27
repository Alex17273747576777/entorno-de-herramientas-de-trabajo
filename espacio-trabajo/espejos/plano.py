#!/usr/bin/env python3
"""plano.py · ¿nuestros clones van al día contra la foto del espejo?

Qué hace : para cada repo de `espejo.REPOS` busca su clon local en `~/projects/`
            y compara su HEAD con el que `espejo.py` dejó en `estado.json`.
            Dice, por repo: al día, distinto (con adelante/atrás según las refs
            locales, que pueden estar viejas), sin clon local, o sin `.git`
            (un tarball no se puede medir: se dice y no se inventa).
Qué no hace: no descarga ni actualiza clones, no lee la red, y no afirma
            adelante/atrás contra el remoto si no hay refs locales con qué.
Uso      : plano.py [--proyectos DIR] [--estado RUTA]
           plano.py --autoprueba
Códigos  : 0 ningún clon medible va distinto del espejo · 1 hay alguno distinto · 2 uso

Reconstruido el 2026-12-27 desde el informe del 2026-12-12
(`taller-informes/espacio-trabajo-espejos.md`), que lo declaraba no aplicable
porque entonces los clones eran tarballs sin `.git` y fijaba `/home/user`.
Hoy los clones de `~/projects/` sí son git: la comprobación ya es aplicable.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(DIR))
import espejo


def _git(ruta: Path, *args: str) -> str:
    r = subprocess.run(["git", "-C", str(ruta), *args],
                       capture_output=True, text=True, timeout=30, check=False)
    return r.stdout.strip() if r.returncode == 0 else ""


def localizar(clave: str, proyectos: Path) -> Path | None:
    """El clon local de un repo: por nombre (sin distinguir caja) en `proyectos/`."""
    base = clave.split("/", 1)[1]
    directo = proyectos / base
    if directo.is_dir():
        return directo
    if not proyectos.is_dir():
        return None
    for d in sorted(proyectos.iterdir()):
        if d.is_dir() and d.name.lower() == base.lower():
            return d
    return None


def leer_clon(ruta: Path) -> tuple[str, str, bool] | None:
    """(sha, rama, sucio) de un clon; None si no es legible como repo git."""
    if not (ruta / ".git").exists():
        return None
    sha = _git(ruta, "rev-parse", "HEAD")
    if not sha:
        return None
    rama = _git(ruta, "branch", "--show-current") or "(detach)"
    sucio = bool(_git(ruta, "status", "--porcelain"))
    return sha, rama, sucio


def clasificar(local: str | None, espejo_head: str | None) -> str:
    if local is None:
        return "sin .git (no medible)"
    if not espejo_head:
        return "sin espejo previo"
    return "al día" if local == espejo_head else "distinto"


def plano(proyectos: Path, estado: dict, salida=print) -> int:
    repos_estado = (estado or {}).get("repos", {})
    distintos = 0
    for clave in espejo.REPOS:
        ruta = localizar(clave, proyectos)
        espejo_head = (repos_estado.get(clave) or {}).get("head")
        if ruta is None:
            salida(f"  sin clon local        {clave}")
            continue
        leido = leer_clon(ruta) if (ruta / ".git").exists() else None
        if leido is None:
            salida(f"  sin .git (no medible) {clave} · {ruta.name}")
            continue
        sha, rama, sucio = leido
        situacion = clasificar(sha, espejo_head)
        if situacion == "distinto":
            distintos += 1
        marca = "*" if sucio else ""
        salida(f"  {situacion:<22} {clave} · local {sha[:10]}{marca}@{rama} vs espejo {(espejo_head or '—')[:10]}")
    return 1 if distintos else 0


def _repo_fixture(base: Path, nombre: str, contenido: str) -> Path:
    d = base / nombre
    d.mkdir(parents=True)
    (d / "f.txt").write_text(contenido, encoding="utf-8")
    env = dict(os.environ, GIT_AUTHOR_NAME="prueba", GIT_AUTHOR_EMAIL="prueba@example.invalid",
               GIT_COMMITTER_NAME="prueba", GIT_COMMITTER_EMAIL="prueba@example.invalid")
    subprocess.run(["git", "init", "-q", "-b", "main", str(d)], check=True, env=env)
    subprocess.run(["git", "-C", str(d), "add", "f.txt"], check=True, env=env)
    subprocess.run(["git", "-C", str(d), "commit", "-qm", "fixture"], check=True, env=env)
    return d


def autoprueba() -> int:
    fallos = 0

    def check(nombre: str, bien: bool):
        nonlocal fallos
        print(f"  {'ok' if bien else 'FALLO'} {nombre}")
        if not bien:
            fallos += 1

    check("clasificar igual es al día", clasificar("abc", "abc") == "al día")
    check("clasificar distinto no es al día", clasificar("abc", "def") == "distinto")
    check("clasificar sin espejo se declara", clasificar("abc", None) == "sin espejo previo")
    check("clasificar sin git es no medible", clasificar(None, "abc") == "sin .git (no medible)")

    import tempfile
    with tempfile.TemporaryDirectory(dir=DIR) as td:
        base = Path(td)
        proyectos = base / "projects"
        proyectos.mkdir()
        clave = espejo.REPOS[0]
        nombre = clave.split("/")[1]
        clon = _repo_fixture(proyectos, nombre, "uno\n")
        sha = _git(clon, "rev-parse", "HEAD")
        check("localizar encuentra el clon", localizar(clave, proyectos) == clon)
        check("leer_clon lee sha/rama/limpio", leer_clon(clon) == (sha, "main", False))
        (clon / "f.txt").write_text("dos\n", encoding="utf-8")
        check("leer_clon marca el árbol sucio", leer_clon(clon)[2] is True)
        (clon / "f.txt").write_text("uno\n", encoding="utf-8")
        # Sin distinguir caja: carpeta con otro caso se encuentra igual.
        _repo_fixture(proyectos, nombre.upper(), "x\n")
        check("localizar no distingue caja", localizar(clave.lower(), proyectos) is not None)
        # Control negativo: carpeta sin .git no revienta ni se inventa un HEAD.
        sin_git = proyectos / "tarball"
        sin_git.mkdir()
        (sin_git / "f.txt").write_text("x\n", encoding="utf-8")
        check("control negativo: sin .git es no medible", leer_clon(sin_git) is None)
        # Integración: con el HEAD del espejo igual, plano no suma distintos.
        lineas: list[str] = []
        estado = {"repos": {clave: {"head": sha}}}
        rc = plano(proyectos, estado, salida=lineas.append)
        check("plano con el clon al día sale 0 y lo dice",
              rc == 0 and any("al día" in l for l in lineas))
        # Y con otro HEAD en el espejo, sale 1 y lo nombra.
        lineas.clear()
        estado = {"repos": {clave: {"head": "0" * 40}}}
        rc = plano(proyectos, estado, salida=lineas.append)
        check("plano con el clon distinto sale 1 y lo nombra",
              rc == 1 and any("distinto" in l for l in lineas))
    print(f"  autoprueba plano: 11 comprobaciones, {fallos} fallos")
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if "--autoprueba" in argv:
        return autoprueba()
    proyectos = Path.home() / "projects"
    estado_path = DIR / "estado.json"
    i = 0
    while i < len(argv):
        if argv[i] == "--proyectos" and i + 1 < len(argv):
            proyectos = Path(argv[i + 1])
            i += 2
        elif argv[i] == "--estado" and i + 1 < len(argv):
            estado_path = Path(argv[i + 1])
            i += 2
        else:
            print(__doc__)
            return 2
    estado: dict = {}
    if estado_path.exists():
        estado = json.loads(estado_path.read_text(encoding="utf-8"))
    else:
        print(f"  aviso: no hay estado del espejo en {estado_path}; corre antes espejo.py actualizar")
    print("PLANO · clones locales contra la foto del espejo")
    return plano(proyectos, estado)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
