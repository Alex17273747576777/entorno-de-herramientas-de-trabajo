"""Recoger credenciales pegadas en el chat sin volver a escribirlas.

Motivo de existir: cada turno se te pegaba un token en el texto y eso obliga a repetirlo en el
comando, en el push y otra vez en la comprobación. Aquí se guardan una sola vez en un fichero con
permiso 600, fuera del árbol del repositorio, y los scripts leen de ahí. Nunca se imprimen.
"""
from __future__ import annotations

import os
import re
import stat

RUTA_POR_DEFECTO = os.path.expanduser("~/.config/sesion/tokens.json")

# Patrones por prefijo. El orden importa: github_pat antes que ghp.
PATRONES = {
    "github_fino": re.compile(r"github_pat_[A-Za-z0-9_]{20,}"),
    "github_clasico": re.compile(r"ghp_[A-Za-z0-9]{30,}"),
    "gitlab": re.compile(r"glpat-[A-Za-z0-9_\-]{20,}"),
    "sha40": re.compile(r"\b[0-9a-f]{40}\b"),
}


def recoger(texto: str) -> dict[str, str]:
    """Devuelve {tipo: valor} con lo que aparezca en el texto. No imprime nada."""
    hallados: dict[str, str] = {}
    for tipo, patron in PATRONES.items():
        m = patron.search(texto)
        if m:
            hallados[tipo] = m.group(0)
    # El sha40 solo es interesante si no lo hemos confundido con otra cosa.
    return hallados


def guardar(hallados: dict[str, str], ruta: str = RUTA_POR_DEFECTO) -> str:
    import json

    os.makedirs(os.path.dirname(ruta), exist_ok=True)
    previo = {}
    if os.path.exists(ruta):
        with open(ruta, encoding="utf-8") as f:
            try:
                previo = json.load(f)
            except json.JSONDecodeError:
                previo = {}
    previo.update(hallados)
    fd = os.open(ruta, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, stat.S_IRUSR | stat.S_IWUSR)
    with os.fdopen(fd, "w", encoding="utf-8") as f:
        json.dump(previo, f, indent=2)
        f.write("\n")
    os.chmod(ruta, stat.S_IRUSR | stat.S_IWUSR)
    return ruta


def leer(tipo: str, ruta: str = RUTA_POR_DEFECTO) -> str | None:
    """Lee un token por tipo. Solo lo devuelve; quien lo use decide dónde va (cabecera, nunca fichero)."""
    import json

    if not os.path.exists(ruta):
        return None
    with open(ruta, encoding="utf-8") as f:
        return json.load(f).get(tipo)


def estado(ruta: str = RUTA_POR_DEFECTO) -> dict[str, str]:
    """Qué hay guardado, enmascarado, para poder informar sin filtrar."""
    import json

    if not os.path.exists(ruta):
        return {}
    with open(ruta, encoding="utf-8") as f:
        datos = json.load(f)
    return {k: (v[:11] + "…" + v[-4:] if len(v) > 20 else "…") for k, v in datos.items()}


if __name__ == "__main__":
    import sys

    if len(sys.argv) > 1 and sys.argv[1] == "--recoger":
        texto = sys.stdin.read()
        h = recoger(texto)
        if not h:
            print("No se ha encontrado ninguna credencial con prefijo conocido.")
            raise SystemExit(1)
        ruta = guardar(h)
        print(f"Guardadas {len(h)} credenciales en {ruta} (modo 600). Tipos: {', '.join(sorted(h))}")
    else:
        e = estado()
        print("Guardadas:", ", ".join(sorted(e)) if e else "ninguna")
