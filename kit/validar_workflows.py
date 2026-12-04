#!/usr/bin/env python3
"""VALIDAR_WORKFLOWS · el validador que caza lo que PyYAML no ve.

Existe por un fallo propio del 2026-12-04: puse `continue-on-error` en un job que hacía
`uses: ./.github/workflows/macos-build.yml`. PyYAML lo parsea sin quejarse, `yaml.safe_load` da por bueno el
fichero, y aun así GitHub rechaza el workflow entero:

    POST /actions/workflows/nightly.yml/dispatches  ->  422
    Invalid Argument - failed to parse workflow:
      (Line: 197, Col: 5): Unexpected value 'uses',
      (Line: 190, Col: 5): Required property is missing: 'runs-on'

Ese merge dejó el nightly roto 20 minutos. Este script lo habría dicho en un segundo.

Uso:
    python3 validar_workflows.py <ruta_al_repo>          # valida .github/workflows/*.yml
    python3 validar_workflows.py <ruta> --json

Devuelve exit 1 si hay cualquier hallazgo de severidad ALTA (el workflow no compilaría en GitHub).
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

try:
    import yaml
except ImportError:  # pragma: no cover
    print("  falta PyYAML: pip install pyyaml")
    raise SystemExit(2)


def cargar(ruta: Path):
    try:
        return yaml.safe_load(ruta.read_text(encoding="utf-8")), None
    except Exception as e:  # noqa: BLE001
        return None, f"{type(e).__name__}: {e}"


def validar(repo: Path) -> list[dict]:
    hallazgos: list[dict] = []
    workflows = repo / ".github" / "workflows"
    if not workflows.is_dir():
        return [{"severidad": "ALTA", "fichero": str(workflows), "detalle": "no existe .github/workflows"}]

    # 1ª pasada: qué workflows locales son llamados desde otros (para avisar del efecto colateral)
    llamadores: dict[str, list[str]] = {}
    for wf in sorted(workflows.glob("*.y*ml")):
        d, _ = cargar(wf)
        if not d:
            continue
        for nombre, job in (d.get("jobs") or {}).items():
            uses = job.get("uses") if isinstance(job, dict) else None
            if isinstance(uses, str) and uses.startswith("./"):
                llamadores.setdefault(Path(uses).name, []).append(f"{wf.name}:{nombre}")

    for wf in sorted(workflows.glob("*.y*ml")):
        d, error = cargar(wf)
        if error:
            hallazgos.append({"severidad": "ALTA", "fichero": wf.name, "detalle": f"YAML inválido: {error}"})
            continue
        texto = wf.read_text(encoding="utf-8")

        # patrón que tumbó el nightly dos veces (#9, #11): test -n sobre un secreto con set -e
        for n, linea in enumerate(texto.splitlines(), 1):
            if re.search(r'test -n\s+"\$[A-Z_]+"', linea):
                hallazgos.append({
                    "severidad": "MEDIA", "fichero": f"{wf.name}:{n}",
                    "detalle": "test -n sobre una variable (¿secreto?). Falla en duro si no existe; "
                               "usar `if [ -z ... ]; then ::warning; exit 0`.",
                })

        for nombre, job in (d.get("jobs") or {}).items():
            if not isinstance(job, dict):
                continue
            uses, runs_on, coe = job.get("uses"), job.get("runs-on"), "continue-on-error" in job
            if uses and runs_on:
                hallazgos.append({"severidad": "ALTA", "fichero": f"{wf.name}:{nombre}",
                                  "detalle": "job con `uses:` y `runs-on`: GitHub lo rechaza (422)"})
            if uses and coe:
                hallazgos.append({"severidad": "ALTA", "fichero": f"{wf.name}:{nombre}",
                                  "detalle": "`continue-on-error` junto a `uses:`: 422, «missing runs-on»"})
            if not uses and not runs_on:
                hallazgos.append({"severidad": "ALTA", "fichero": f"{wf.name}:{nombre}",
                                  "detalle": "job sin `runs-on` ni `uses`"})
            if uses and isinstance(uses, str) and uses.startswith("./"):
                destino = Path(uses).name
                otros = [x for x in llamadores.get(destino, []) if not x.startswith(f"{wf.name}:")]
                if otros and coe:
                    hallazgos.append({"severidad": "MEDIA", "fichero": f"{wf.name}:{nombre}",
                                     "detalle": f"{destino} también lo llama {', '.join(otros)}: "
                                                "poner continue-on-error en el hijo relaja también esos usos"})
    return hallazgos


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 2
    repo = Path(argv[0])
    hallazgos = validar(repo)
    if "--json" in argv:
        print(json.dumps(hallazgos, indent=2, ensure_ascii=False))
    else:
        if not hallazgos:
            print("  VEREDICTO: ningún hallazgo. Los workflows se pueden despachar.")
        for h in hallazgos:
            print(f"  [{h['severidad']:<5}] {h['fichero']}: {h['detalle']}")
    return 1 if any(h["severidad"] == "ALTA" for h in hallazgos) else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
