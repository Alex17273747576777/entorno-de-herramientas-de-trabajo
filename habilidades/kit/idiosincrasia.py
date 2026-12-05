#!/usr/bin/env python3
"""idiosincrasia.py — en qué idioma está un repositorio, medido y no supuesto.

Motivo de existir (G31): el idioma de los issues, de los parches y de los mensajes de commit es el
**del repositorio**, no el mío ni el del usuario. Y «el del repositorio» no es una impresión: se mide
por artefactos, porque un repo puede tener el escaparate en un idioma y el trabajo en otro.

Contradecir esto cuesta credibilidad en el primer comentario, y no se arregla después.

Uso:
    python3 idiosincrasia.py <ruta_del_repo> [--json]
    python3 idiosincrasia.py --remoto owner/repo [--json]

Mide, por separado:
    escaparate  -> README.md
    trabajo     -> CONTRIBUTING.md, mensajes de commit (últimos 30), plantillas de issue
    docs        -> CHANGELOG.md, PRIVACY.md, SECURITY.md, docs/
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
import urllib.request
from collections import Counter
from pathlib import Path

# Marcadores por idioma: palabras funcionales, no vocabulario técnico (que es igual en los tres).
MARCADORES = {
    "ES": r"\b(el|los|las|que|para|con|una|del|más|también|aplicación|puedes|desde|esto)\b",
    "EN": r"\b(the|and|with|your|from|this|you|that|for|not|are|was)\b",
    "PT": r"\b(não|você|com|como|para|também|são|aplicativo|isso|uma|dos|das)\b",
    "ZH": r"[\u4e00-\u9fff]",
}


def contar(texto: str) -> dict[str, int]:
    t = texto.lower()
    out = {}
    for idioma, patron in MARCADORES.items():
        n = len(re.findall(patron, t, re.IGNORECASE))
        out[idioma] = n // 3 if idioma == "ZH" else n  # el chino no usa espacios
    return out


def dominante(c: dict[str, int]) -> str:
    if sum(c.values()) == 0:
        return "?"
    return max(c, key=lambda k: c[k])


def leer(p: Path) -> str:
    try:
        return p.read_text(errors="ignore")
    except OSError:
        return ""


def commits(repo: Path, n: int = 30) -> tuple[str, Counter]:
    try:
        out = subprocess.run(
            ["git", "-C", str(repo), "log", f"-{n}", "--format=%s"],
            capture_output=True, text=True, timeout=60, check=False,
        ).stdout
    except (OSError, subprocess.SubprocessError):
        return "", Counter()
    # Un mensaje convencional (feat|fix|chore|ci|docs|refactor|test|perf|build)(scope): asunto
    # no dice nada del idioma: se cuentan sólo los que no siguen la convención.
    libre = [l for l in out.splitlines() if l.strip() and not re.match(r"^[a-z]+(\([^)]*\))?!?:", l)]
    c: Counter = Counter()
    for linea in libre:
        c[dominante(contar(linea))] += 1
    return f"{len(libre)}/{len([l for l in out.splitlines() if l.strip()])} mensajes fuera de convención", c


def medir_local(repo: Path) -> dict:
    res: dict = {"repo": str(repo)}
    for etiqueta, ficheros in {
        "escaparate": ["README.md"],
        "trabajo": ["CONTRIBUTING.md"],
        "docs": ["CHANGELOG.md", "PRIVACY.md", "SECURITY.md", "docs/README.md"],
    }.items():
        total: Counter = Counter()
        detalle = []
        for f in ficheros:
            t = leer(repo / f)
            if not t:
                continue
            c = contar(t)
            detalle.append({"fichero": f, "marcas": c, "idioma": dominante(c)})
            total.update(c)
        res[etiqueta] = {"idioma": dominante(total), "detalle": detalle}
    res["plantillas"] = [
        {"fichero": str(p.relative_to(repo)), "idioma": dominante(contar(p.read_text(errors="ignore")))}
        for p in sorted((repo / ".github" / "ISSUE_TEMPLATE").glob("*")) if p.is_file()
    ]
    n, c = commits(repo)
    res["commits"] = {"muestra": n, "idiomas": dict(c)}
    return res


def medir_remoto(repo: str) -> dict:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import tokens  # noqa: PLC0415
    tok = tokens.leer("github_fino")

    def raw(path: str) -> str:
        import base64
        u = f"https://api.github.com/repos/{repo}/contents/{path}"
        r = urllib.request.Request(u, headers={"Authorization": "Bearer " + tok, "User-Agent": "kit"})
        try:
            d = json.load(urllib.request.urlopen(r, timeout=45))
        except Exception:  # noqa: BLE001 — 404 por fichero ausente es normal
            return ""
        return base64.b64decode(d.get("content", "")).decode(errors="ignore")

    res: dict = {"repo": repo}
    for etiqueta, ficheros in {
        "escaparate": ["README.md"],
        "trabajo": ["CONTRIBUTING.md"],
        "docs": ["CHANGELOG.md", "PRIVACY.md", "SECURITY.md"],
    }.items():
        total: Counter = Counter()
        detalle = []
        for f in ficheros:
            t = raw(f)
            if not t:
                continue
            c = contar(t)
            detalle.append({"fichero": f, "marcas": c, "idioma": dominante(c)})
            total.update(c)
        res[etiqueta] = {"idioma": dominante(total), "detalle": detalle}
    return res


def imprimir(res: dict) -> int:
    print(f"repo: {res['repo']}")
    for clave in ("escaparate", "trabajo", "docs"):
        d = res.get(clave)
        if not d:
            continue
        print(f"  {clave:<11} → {d['idioma']}")
        for x in d["detalle"]:
            m = " ".join(f"{k}={v}" for k, v in x["marcas"].items() if v)
            print(f"      {x['fichero']:<16} {x['idioma']:<3} ({m})")
    for x in res.get("plantillas", []):
        print(f"  plantilla   → {x['fichero']}: {x['idioma']}")
    c = res.get("commits")
    if c and c.get("idiomas"):
        print(f"  commits     → {c['muestra']}: {c['idiomas']}")
    elif c:
        print(f"  commits     → {c['muestra']}: todos convencionales, sin marcas de idioma")
    if c and "0/" in c.get("muestra", "") and "0/0" not in c.get("muestra", "") is False:
        pass
    if c and c.get("muestra", "").split("/")[0] == c.get("muestra", "").split("/")[-1]:
        print("      (muestra insuficiente: el clon es --depth 1; usar --remoto o un clon completo)")
    # Veredicto: manda el trabajo, no el escaparate.
    veredicto = (res.get("trabajo") or {}).get("idioma") or (res.get("escaparate") or {}).get("idioma", "?")
    print()
    print(f"  VEREDICTO   → se escribe en {veredicto} (manda el idioma de trabajo, no el del escaparate)")
    return 0


def main() -> int:
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 2
    como_json = "--json" in args
    args = [a for a in args if a != "--json"]
    if args[0] == "--remoto":
        res = medir_remoto(args[1])
    else:
        res = medir_local(Path(args[0]))
    if como_json:
        print(json.dumps(res, ensure_ascii=False, indent=2))
        return 0
    return imprimir(res)


if __name__ == "__main__":
    raise SystemExit(main())
