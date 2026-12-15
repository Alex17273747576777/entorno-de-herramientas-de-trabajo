#!/usr/bin/env python3
"""escanear_linaje.py · la misma vara de ShinKu aplicada a varios clones del linaje.

Qué hace, por cada repo clonado en una carpeta:
  · cuenta ficheros totales y ficheros .kt
  · cuenta los anti-patrones por ficheros con al menos un uso
    (runBlocking · readBytes() · Bitmap.createBitmap · synchronized)
  · calcula la matriz de ficheros .kt idénticos byte a byte entre pares
    (herencia literal entre forks, por contenido y no por ruta)
Qué no hace: no compila, no descarga, no modifica los clones.
Uso: escanear_linaje.py CARPETA [--json]
"""
import argparse
import hashlib
import itertools
import json
import pathlib
import re
import sys

PATRONES = {
    "runBlocking": r"runBlocking",
    "readBytes()": r"readBytes\(\)",
    "Bitmap.createBitmap": r"Bitmap\.createBitmap",
    "synchronized": r"synchronized",
}


def kt_hashes(repo: pathlib.Path) -> dict[str, list[str]]:
    d: dict[str, list[str]] = {}
    for p in repo.rglob("*.kt"):
        if ".git" in p.parts:
            continue
        d.setdefault(hashlib.sha256(p.read_bytes()).hexdigest(), []).append(p.relative_to(repo).as_posix())
    return d


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("carpeta")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()
    base = pathlib.Path(a.carpeta)
    repos = sorted(p for p in base.iterdir() if p.is_dir() and any(p.rglob("*.kt")))
    if not repos:
        print(f"no hay clones con .kt en {base}")
        return 2
    informe = {"fecha": "medido al ejecutar", "repos": {}, "pares": {}}
    H = {}
    for r in repos:
        H[r.name] = kt_hashes(r)
        total = sum(1 for _ in r.rglob("*") if _.is_file())
        antip = {
            nombre: sum(1 for p in r.rglob("*.kt")
                        if ".git" not in p.parts and re.search(pat, p.read_text(errors="ignore")))
            for nombre, pat in PATRONES.items()
        }
        kt = sum(len(v) for v in H[r.name].values())
        informe["repos"][r.name] = {"ficheros": total, "kt_unicos": kt, "anti_patrones": antip}
        print(f"  {r.name:14s} {total:6d} ficheros · {kt:5d} .kt únicos · " +
              " · ".join(f"{k} {v}" for k, v in antip.items()))
    print()
    print("  idénticos byte a byte entre pares (.kt):")
    for x, y in itertools.combinations(sorted(H), 2):
        comunes = len(set(H[x]) & set(H[y]))
        if comunes:
            informe["pares"][f"{x}∩{y}"] = comunes
            print(f"    {x:14s} ∩ {y:14s} = {comunes:5d}")
    if a.json:
        salida = pathlib.Path(__file__).resolve().parent.parent / "_informes" / "linaje-escaneo.json"
        salida.write_text(json.dumps(informe, ensure_ascii=False, indent=1), encoding="utf-8")
        print("  JSON:", salida)
    return 0


if __name__ == "__main__":
    sys.exit(main())
