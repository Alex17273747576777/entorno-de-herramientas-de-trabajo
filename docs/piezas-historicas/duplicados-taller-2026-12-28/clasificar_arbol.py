#!/usr/bin/env python3
"""Clasifica los índices descubiertos en el árbol de tres ramas.

1 · ACTUALES      : vivo hoy y útil ya (índice/listado abierto, o repo de la casa).
2 · ANTERIORES    : muerto o retirado hoy (se conserva como historia, no se borra).
3 · BETA/POTENCIA : vivo pero en fase temprana (preview/beta/alpha en su URL o nombre).

Entrada : _informes/ojo-indices.jsonl
Salida  : _trabajo/arbol-clasificado.json  (+ resumen por pantalla)
No hace: no descarga contenido ni decide calidad; solo estado y fase, medidos.
"""
import json
import pathlib

RAIZ = pathlib.Path(__file__).resolve().parents[1]
ENTRADA = RAIZ / "_informes" / "ojo-indices.jsonl"
SALIDA = RAIZ / "_trabajo" / "arbol-clasificado.json"
MARCAS_BETA = ("preview", "beta", "alpha", "dev", "nightly", "canary")


def rama(r: dict) -> str:
    url = r["url"].lower()
    if r["codigo"] != 200:
        return "anteriores"
    if any(m in url for m in MARCAS_BETA):
        return "beta-potencial"
    return "actuales"


def main():
    regs = [json.loads(l) for l in ENTRADA.read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
    arbol = {"actuales": [], "anteriores": [], "beta-potencial": []}
    for r in regs:
        arbol[rama(r)].append({"url": r["url"], "fuente": r["fuente"], "codigo": r["codigo"]})
    SALIDA.write_text(json.dumps(arbol, ensure_ascii=False, indent=1), encoding="utf-8")
    for k, v in arbol.items():
        print(f"{k:14s} {len(v):4d}")
    print("muertos (rama anteriores):")
    for e in arbol["anteriores"][:20]:
        print("   ✗", e["url"][:90], e["codigo"])


if __name__ == "__main__":
    main()
