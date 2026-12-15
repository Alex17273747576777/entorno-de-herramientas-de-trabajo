#!/usr/bin/env python3
"""anotar_emojis.py · añade a una publicación su índice de emojis (adaptado a la pieza).

Qué hace : lee la pieza, cuenta los emojis que usa, y le añade (si no lo tiene) una
           sección «📇 Índice de emojis» con SOLO los usados, su significado del
           diccionario de la casa y la primera sección donde aparecen. No es una
           copia: dos piezas distintas producen índices distintos.
Qué no hace: no cambia el cuerpo, no inventa emojis y no toca las variantes
           (se regeneran después con generar_variantes.py).
Uso: anotar_emojis.py PIEZA.md [...]
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from revisar_contenido import emojis  # noqa: E402

MARCA = "## 📇 Índice de emojis"


def anotar(pieza: pathlib.Path) -> bool:
    t = pieza.read_text(encoding="utf-8")
    if MARCA in t:
        return False
    e = emojis(t)
    indice = e["indice"]
    if not indice:
        return False
    lineas = [MARCA, "", "Los emojis de esta pieza, en orden de aparición:", ""]
    for emoji, datos in indice.items():
        lineas.append(f"- {emoji} **{datos['significado']}** · {datos['veces']} vez/veces · primera vez en: {datos['primera_vez_en']}")
    lineas += ["", "Este índice se genera del texto de la pieza (`anotar_emojis.py`): no se copia de otra lista.", ""]
    texto = t.rstrip() + "\n\n---\n\n" + "\n".join(lineas)
    pieza.write_text(texto, encoding="utf-8")
    return True


def main() -> int:
    cambiadas = 0
    for ruta in sys.argv[1:]:
        p = pathlib.Path(ruta)
        if p.is_file() and anotar(p):
            cambiadas += 1
            print(f"  anotado: {p.name}")
    print(f"  {cambiadas} pieza(s) con índice nuevo")
    return 0


if __name__ == "__main__":
    sys.exit(main())
