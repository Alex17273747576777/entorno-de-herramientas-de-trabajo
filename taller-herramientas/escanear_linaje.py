#!/usr/bin/env python3
"""escanear_linaje.py · la misma vara para varios clones de CUALQUIER tipo de proyecto.

Qué hace, por cada repo clonado en una carpeta:
  · cuenta ficheros totales y los agrupa por extensión (su "tipo" dominante);
  · si hay Kotlin, cuenta los anti-patrones conocidos (runBlocking · readBytes() ·
    Bitmap.createBitmap · synchronized) como en ShinKu;
  · calcula la matriz de ficheros idénticos byte a byte entre pares,
    extensión por extensión: sirve para comparar linajes distintos entre sí
    (Kotlin con Kotlin, Dart con Dart, TS con TS...) y no solo un linaje.
Qué no hace: no compila, no descarga, no modifica los clones.
Uso: escanear_linaje.py CARPETA [--json] [--ext kt,dart,ts] [--top 5]
"""
import argparse
import collections
import hashlib
import itertools
import json
import pathlib
import re
import sys

PATRONES_KT = {
    "runBlocking": r"runBlocking",
    "readBytes()": r"readBytes\(\)",
    "Bitmap.createBitmap": r"Bitmap\.createBitmap",
    "synchronized": r"synchronized",
}
TEXTO = {".kt", ".kts", ".java", ".dart", ".ts", ".tsx", ".js", ".jsx", ".py", ".go", ".rs", ".swift", ".md", ".json", ".yml", ".yaml", ".toml", ".gradle", ".sq", ".sqm", ".xml", ".css", ".html", ".sh"}


def h(p: pathlib.Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def por_extension(repo: pathlib.Path) -> dict[str, dict[str, list[str]]]:
    """extensión → {hash: [rutas]} (solo extensiones de texto conocidas)."""
    d: dict[str, dict[str, list[str]]] = collections.defaultdict(dict)
    for p in repo.rglob("*"):
        if not p.is_file() or ".git" in p.parts:
            continue
        ext = p.suffix.lower()
        if ext not in TEXTO:
            continue
        d[ext].setdefault(h(p), []).append(p.relative_to(repo).as_posix())
    return d


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("carpeta")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--ext", default="", help="limita la matriz a estas extensiones (coma)")
    ap.add_argument("--top", type=int, default=5)
    a = ap.parse_args()
    base = pathlib.Path(a.carpeta)
    repos = sorted(p for p in base.iterdir() if p.is_dir() and not p.name.startswith("."))
    filtro = {e.strip().lstrip(".") for e in a.ext.split(",") if e.strip()}
    informe = {"repos": {}, "pares": {}}
    H = {}
    for r in repos:
        d = por_extension(r)
        if not d:
            continue
        H[r.name] = d
        total = sum(len(v) for e in d.values() for v in e.values())
        tipos = collections.Counter({e: sum(len(v) for v in d[e].values()) for e in d})
        ant = {}
        if ".kt" in d:
            ant = {nombre: sum(1 for p in r.rglob("*.kt")
                              if ".git" not in p.parts and re.search(pat, p.read_text(errors="ignore")))
                   for nombre, pat in PATRONES_KT.items()}
        informe["repos"][r.name] = {"ficheros_texto": total,
                                    "tipos": dict(tipos.most_common(a.top)),
                                    "anti_patrones_kt": ant}
        print(f"  {r.name:22s} {total:6d} ficheros de texto · " +
              " ".join(f"{e}:{n}" for e, n in tipos.most_common(a.top)) +
              ((" · " + " · ".join(f"{k} {v}" for k, v in ant.items())) if ant else ""))
    print()
    print("  idénticos byte a byte entre pares (por extensión):")
    for x, y in itertools.combinations(sorted(H), 2):
        comunes = {}
        for e in set(H[x]) & set(H[y]):
            if filtro and e.lstrip(".") not in filtro:
                continue
            n = len(set(H[x][e]) & set(H[y][e]))
            if n:
                comunes[e] = n
        if comunes:
            informe["pares"][f"{x}∩{y}"] = comunes
            print(f"    {x:20s} ∩ {y:20s} " + " ".join(f"{e}={n}" for e, n in sorted(comunes.items(), key=lambda kv: -kv[1])))
    if a.json:
        salida = pathlib.Path(__file__).resolve().parent.parent / "_informes" / "linaje-escaneo.json"
        salida.write_text(json.dumps(informe, ensure_ascii=False, indent=1), encoding="utf-8")
        print("  JSON:", salida)
    return 0


if __name__ == "__main__":
    sys.exit(main())
