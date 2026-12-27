#!/usr/bin/env python3
"""vigia_issues.py · lo que se movió en los issues abiertos entre pasada y pasada.

Qué hace : lee el historial `cambios.jsonl` del espejo y enseña, en orden, los
            cambios del campo `issues_abiertos` de cada repo: cuántos subieron,
            cuántos bajaron y en qué repo. Es el resumen para ojos humanos de lo
            que `espejo.py actualizar` ya dejó registrado.
Qué no hace: no abre la API ni cuenta issues a mano: si no hay historial, lo
            dice y sigue. No distingue PR de issue: la API cuenta ambos en
            `open_issues_count` y aquí se declara tal cual.
Uso      : vigia_issues.py [--historial RUTA] [--estado RUTA] [--ultimos N]
           vigia_issues.py --autoprueba
Códigos  : 0 siempre que pudo leer (con o sin movimientos) · 2 uso

Reconstruido el 2026-12-27 desde el informe del 2026-12-12, que nombraba
`vigia_issues.py` como pieza del sistema de espejos sin conservar su código.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

DIR = Path(__file__).resolve().parent


def movimientos(historial: Path) -> list[dict]:
    """Las entradas del historial que tocan `issues_abiertos`, en orden."""
    if not historial.exists():
        return []
    out = []
    for linea in historial.read_text(encoding="utf-8").splitlines():
        if not linea.strip():
            continue
        try:
            reg = json.loads(linea)
        except json.JSONDecodeError:
            continue
        if reg.get("campo") == "issues_abiertos":
            out.append(reg)
    return out


def resumen(movs: list[dict]) -> tuple[int, int]:
    """(subidas, bajadas) entre los movimientos dados."""
    subidas = bajadas = 0
    for m in movs:
        antes, despues = m.get("antes"), m.get("despues")
        if isinstance(antes, int) and isinstance(despues, int):
            if despues > antes:
                subidas += 1
            elif despues < antes:
                bajadas += 1
    return subidas, bajadas


def autoprueba() -> int:
    fallos = 0

    def check(nombre: str, bien: bool):
        nonlocal fallos
        print(f"  {'ok' if bien else 'FALLO'} {nombre}")
        if not bien:
            fallos += 1

    import tempfile
    with tempfile.TemporaryDirectory(dir=DIR) as td:
        his = Path(td) / "cambios.jsonl"
        check("sin historial no hay movimientos ni revienta", movimientos(his) == [])
        filas = [
            {"repo": "o/r", "campo": "head", "antes": "a", "despues": "b"},
            {"repo": "o/r", "campo": "issues_abiertos", "antes": 3, "despues": 9},
            {"repo": "p/q", "campo": "issues_abiertos", "antes": 5, "despues": 2},
            {"repo": "p/q", "campo": "issues_abiertos", "antes": None, "despues": 4},
        ]
        his.write_text("\n".join(json.dumps(f) for f in filas) + "\nno-json\n", encoding="utf-8")
        movs = movimientos(his)
        check("filtra solo issues_abiertos y tolera lineas rotas", len(movs) == 3)
        check("resumen cuenta subidas y bajadas", resumen(movs) == (1, 1))
        check("resumen sin movimientos es 0/0", resumen([]) == (0, 0))
    print(f"  autoprueba vigia: 4 comprobaciones, {fallos} fallos")
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if "--autoprueba" in argv:
        return autoprueba()
    historial = DIR / "cambios.jsonl"
    ultimos = None
    i = 0
    while i < len(argv):
        if argv[i] == "--historial" and i + 1 < len(argv):
            historial = Path(argv[i + 1])
            i += 2
        elif argv[i] == "--ultimos" and i + 1 < len(argv):
            try:
                ultimos = int(argv[i + 1])
            except ValueError:
                print(__doc__)
                return 2
            i += 2
        else:
            print(__doc__)
            return 2
    movs = movimientos(historial)
    if ultimos is not None:
        movs = movs[-ultimos:] if ultimos else []
    if not movs:
        print("vigia: sin movimientos de issues en el historial")
        return 0
    subidas, bajadas = resumen(movs)
    for m in movs:
        print(f"  {m.get('repo')}: issues {m.get('antes')} -> {m.get('despues')}")
    print(f"vigia: {len(movs)} movimiento(s) · {subidas} subida(s) · {bajadas} bajada(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
