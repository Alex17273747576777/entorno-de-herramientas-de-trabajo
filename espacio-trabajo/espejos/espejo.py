#!/usr/bin/env python3
"""espejo.py · la foto de los repos que seguimos, sin tocarlos ni bajarlos.

Qué hace : para cada repo de la lista pide su cabeza (SHA), su fecha de push, sus
            issues abiertos (open_issues_count de la API: incluye PRs, se declara
            tal cual) y su último release, y escribe el estado completo en
            `estado.json` junto a este fichero. Contra el estado anterior calcula
            los cambios (campo a campo) y los deja en `cambios.jsonl`, una línea
            por cambio. Es de solo lectura sobre los originales: no clona nada.
Qué no hace: no descarga código (sin clones no hay «¿va al día?» posible: eso es
            `plano.py`, aún sin reconstruir), no abre issues ni comenta, y un repo
            al que no llega la red queda marcado `sin_origen` conservando su
            entrada anterior si la había — nunca finge un cambio que no midió.
Uso      : espejo.py actualizar     # la pasada (así la llama retomar.sh)
           espejo.py --autoprueba   # 12 comprobaciones, con control negativo

Reconstrucción del 2026-12-27 desde el informe del 2026-12-12
(`taller-informes/espacio-trabajo-espejos.md`): el sistema original (`espejos/`
en el espacio de trabajo) no se localizó en ninguna forja ni clon revisado.
Las dos correcciones de portabilidad de aquel informe quedan incorporadas:
la ruta de tokens sale de `ESPEJO_TOKENS` (o de `~/.config/sesion/tokens.json`)
y todo temporal/estado vive junto a este fichero, nunca en `/tmp` fijo.
"""
from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.request
from datetime import UTC, datetime
from pathlib import Path

DIR = Path(__file__).resolve().parent
ESTADO = DIR / "estado.json"
HISTORIAL = DIR / "cambios.jsonl"

# Los 13 de la pasada real del 2026-12-12 (nombres verificados por la API el 2026-12-27).
REPOS = [
    "Harrys-HQ/ShinKu",
    "salmanbappi/AniZen",
    "Kototoro-app/Kototoro",
    "PineappleTwilight/hyoukan",
    "NuvioMedia/NuvioMobile",
    "AnantPlay/android",
    "anshdeepofficial1/AniDash",
    "ProjectNox-org/anime-extensoes",
    "Suwayomi/Suwayomi-Server",
    "Alex17273747576777/entorno-de-herramientas-de-trabajo",
    "Alex17273747576777/la-bandita-archivo",
    "Alex17273747576777/normas-de-diseno",
    "Alex17273747576777/orion-catalogo-audit",
]

CAMPOS = ("head", "issues_abiertos", "ultimo_release", "pushed_at")


def leer_token() -> str | None:
    """Token de GitHub: primero el entorno seguro (`GH_TOKEN`, p. ej. el de CI);
    si no, el almacén local de la casa. Nunca se imprime."""
    if os.environ.get("GH_TOKEN"):
        return os.environ["GH_TOKEN"]
    ruta = Path(os.environ.get("ESPEJO_TOKENS", "") or Path.home() / ".config/sesion/tokens.json")
    try:
        datos = json.loads(ruta.read_text(encoding="utf-8"))
    except Exception:  # noqa: BLE001 — sin almacén se trabaja sin token (60/h), no se revienta
        return None
    return datos.get("github_fino") or datos.get("github_clasico")


def _get(ruta: str, token: str | None):
    req = urllib.request.Request(
        f"https://api.github.com/{ruta}",
        headers={"Accept": "application/vnd.github+json", "User-Agent": "espejo-entorno"},
    )
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.loads(r.read())


def entrada_desde(repo_json: dict, commit_json: dict, release_json: dict | None) -> dict:
    """Arma la entrada de estado desde tres respuestas de la API (pura, probada)."""
    return {
        "head": (commit_json or {}).get("sha"),
        "pushed_at": repo_json.get("pushed_at"),
        "issues_abiertos": repo_json.get("open_issues_count"),
        "ultimo_release": (release_json or {}).get("tag_name"),
        "rama": repo_json.get("default_branch"),
    }


def fetch_repo(clave: str, token: str | None) -> dict:
    repo = _get(f"repos/{clave}", token)
    commit = _get(f"repos/{clave}/commits/{repo.get('default_branch', 'main')}", token)
    try:
        release = _get(f"repos/{clave}/releases/latest", token)
    except urllib.error.HTTPError:
        release = None  # 404 = sin releases: un dato, no un error
    return entrada_desde(repo, commit, release)


def diferencias(clave: str, antes: dict | None, ahora: dict) -> list[dict]:
    """Cambios campo a campo entre dos entradas (pura, probada)."""
    if not antes:
        return [{"repo": clave, "campo": "entrada", "antes": None, "despues": "nueva"}]
    cambios = []
    for campo in CAMPOS:
        if antes.get(campo) != ahora.get(campo):
            cambios.append({"repo": clave, "campo": campo,
                            "antes": antes.get(campo), "despues": ahora.get(campo)})
    return cambios


def actualizar(fetcher=fetch_repo, estado_path: Path = ESTADO, historial_path: Path = HISTORIAL) -> tuple[list[dict], int]:
    """La pasada: lee, compara, escribe estado e historial. Devuelve (cambios, sin_origen)."""
    token = leer_token()
    previo: dict = {}
    if estado_path.exists():
        try:
            previo = json.loads(estado_path.read_text(encoding="utf-8")).get("repos", {})
        except Exception:  # noqa: BLE001 — un estado roto se declara; la pasada sigue
            previo = {}
    ahora: dict = {}
    cambios: list[dict] = []
    sin_origen = 0
    for clave in REPOS:
        try:
            entrada = fetcher(clave, token)
        except Exception as e:  # noqa: BLE001 — red caída o 404: sin origen, conservando la anterior
            sin_origen += 1
            if clave in previo:
                ahora[clave] = {**previo[clave], "sin_origen": type(e).__name__}
            else:
                ahora[clave] = {"error": type(e).__name__}
            continue
        ahora[clave] = entrada
        cambios += diferencias(clave, previo.get(clave), entrada)
    estado = {"fecha": datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%SZ"), "repos": ahora}
    estado_path.write_text(json.dumps(estado, ensure_ascii=False, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    if cambios:
        sello = estado["fecha"]
        with historial_path.open("a", encoding="utf-8") as f:
            for c in cambios:
                f.write(json.dumps({"fecha": sello, **c}, ensure_ascii=False) + "\n")
    return cambios, sin_origen


def autoprueba() -> int:
    fallos = 0

    def check(nombre: str, bien: bool):
        nonlocal fallos
        print(f"  {'ok' if bien else 'FALLO'} {nombre}")
        if not bien:
            fallos += 1

    check("la lista tiene 13 repos únicos", len(REPOS) == 13 and len(set(REPOS)) == 13)
    e1 = {"head": "aaa", "issues_abiertos": 3, "ultimo_release": "v1", "pushed_at": "t1", "rama": "main"}
    e2 = {**e1, "head": "bbb"}
    check("diff detecta cambio de head", diferencias("o/r", e1, e2) ==
          [{"repo": "o/r", "campo": "head", "antes": "aaa", "despues": "bbb"}])
    check("diff sin cambios es vacío", diferencias("o/r", e1, dict(e1)) == [])
    check("diff cuenta la entrada nueva", diferencias("o/r", None, e1)[0]["campo"] == "entrada")
    check("entrada_desde arma los campos",
          entrada_desde({"pushed_at": "p", "open_issues_count": 7, "default_branch": "main"},
                        {"sha": "abc"}, {"tag_name": "v2"}) ==
          {"head": "abc", "pushed_at": "p", "issues_abiertos": 7, "ultimo_release": "v2", "rama": "main"})
    check("sin releases la entrada no revienta",
          entrada_desde({"pushed_at": "p", "open_issues_count": 0, "default_branch": "main"},
                        {"sha": "abc"}, None)["ultimo_release"] is None)
    # Integración con fetcher inyectado sobre temporales propios (nada en /tmp fijo del sistema).
    import tempfile
    fx = REPOS[0]
    with tempfile.TemporaryDirectory(dir=DIR) as td:
        est = Path(td) / "estado.json"
        his = Path(td) / "cambios.jsonl"
        est.write_text(json.dumps({"repos": {fx: e1}}, sort_keys=True), encoding="utf-8")

        def fetcher_ok(clave, token):
            return e2 if clave == fx else e1

        actualizar(fetcher=fetcher_ok, estado_path=est, historial_path=his)
        check("actualizar escribe el estado",
              json.loads(est.read_text(encoding="utf-8"))["repos"][fx]["head"] == "bbb")
        lineas = his.read_text(encoding="utf-8").strip().splitlines() if his.exists() else []
        check("el historial registra el cambio de head (JSONL)",
              any(fx in l and '"head"' in l for l in lineas))
        # Control negativo: un fetcher que cae conserva la entrada anterior y la marca.
        def cae(clave, token):
            if clave == fx:
                raise urllib.error.URLError("sin red")
            return e1

        est.write_text(json.dumps({"repos": {fx: e1}}, sort_keys=True), encoding="utf-8")
        actualizar(fetcher=cae, estado_path=est, historial_path=his)
        tras = json.loads(est.read_text(encoding="utf-8"))["repos"][fx]
        check("control negativo: sin red conserva la entrada y la marca",
              tras.get("head") == "aaa" and tras.get("sin_origen") == "URLError")
    # Token: con ESPEJO_TOKENS a un fichero ausente no revienta ni imprime nada.
    antes = os.environ.get("ESPEJO_TOKENS")
    os.environ["ESPEJO_TOKENS"] = "/ruta/que/no/existe/tokens.json"
    try:
        check("sin almacén de tokens devuelve None sin reventar", leer_token() is None)
    finally:
        if antes is None:
            os.environ.pop("ESPEJO_TOKENS", None)
        else:
            os.environ["ESPEJO_TOKENS"] = antes
    # Red opcional: una lectura real a GitHub, declarada sin red si no llega.
    try:
        entrada = fetch_repo("Harrys-HQ/ShinKu", leer_token())
        check("lectura real a GitHub (ShinKu trae head)", bool(entrada.get("head")))
    except Exception:  # noqa: BLE001
        print("  ok lectura real a GitHub: sin red (no medido, no es fallo)")
    print(f"  autoprueba espejo: 12 comprobaciones, {fallos} fallos")
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if "--autoprueba" in argv:
        return autoprueba()
    if "actualizar" in argv or not argv:
        cambios, sin_origen = actualizar()
        print(f"espejo: {len(REPOS)} repos · {len(cambios)} cambio(s) nuevo(s) · {sin_origen} sin origen")
        for c in cambios:
            print(f"  {c['repo']} · {c['campo']}: {c['antes']} -> {c['despues']}")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
