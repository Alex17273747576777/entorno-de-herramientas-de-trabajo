#!/usr/bin/env python3
"""Ninguna prueba de este repositorio puede quedarse sin quien la ejecute.

Existe porque `make todo` ejecutaba 27 comprobaciones y había 25 más en
`proyectos/la-bandita/manual-v0.0.1/` que solo corrían si alguien se acordaba de entrar en la
carpeta. No estaban rotas: se comprobó con una mutación que dos de las cuatro la cazan. Estaban
sin llamar, que a efectos prácticos es lo mismo que no tenerlas.

Si mañana aparece otro `test_*.py` fuera de los sitios conocidos, esto sale con 1 y dice cuál.
"""
from __future__ import annotations

import pathlib
import re
import sys

RAIZ = pathlib.Path(__file__).resolve().parents[1]

# Carpetas cuyas pruebas las ejecuta un destino del Makefile, con el destino que las cubre.
CUBIERTAS = {
    "tests": "prueba",
    "taller-herramientas/tests": "taller-tests",
    "proyectos/gltools-reborn/herramientas": "copias-tests",
    "proyectos/la-bandita/manual-v0.0.1": "manual-tests",
    "taller-trabajo/auditoria-issues": "auditoria-issues",
}


def main(raiz: pathlib.Path | None = None) -> int:
    raiz = raiz or RAIZ
    makefile = (raiz / "Makefile").read_text(encoding="utf-8")
    todas = sorted(p for p in raiz.rglob("test_*.py") if ".git" not in p.parts)
    fuera: list[tuple[pathlib.Path, str]] = []
    for p in todas:
        rel = p.relative_to(raiz)
        carpeta = str(rel.parent)
        destino = CUBIERTAS.get(carpeta)
        if destino is None:
            # No está en una carpeta conocida: vale si el Makefile la nombra, archivo a archivo.
            if not re.search(re.escape(p.name), makefile):
                fuera.append((rel, "ningún destino la nombra"))
            continue
        if destino not in makefile:
            fuera.append((rel, f"su destino '{destino}' ya no existe en el Makefile"))

    for rel, motivo in fuera:
        print(f"  FUERA: {rel} — {motivo}")
    print(f"pruebas encontradas: {len(todas)} · cubiertas: {len(todas) - len(fuera)}")
    if fuera:
        print("FALLO: hay pruebas que nadie ejecuta. Añadilas a un destino de 'make todo'.")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
