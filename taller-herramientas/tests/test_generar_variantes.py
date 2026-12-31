#!/usr/bin/env python3
"""Pruebas del ajuste META de generar_variantes (_ajustar_meta).

Regresión del defecto destapado en guia-bandita §M23 (2026-12-31):
- la nota de recorte no se contaba en el tope y el bucle la duplicaba
  (03/08: 2 notas; 01: 5 notas perdiendo una sección por nota);
- el mapa se rehacía después de medir y empujaba la META sobre 48.000;
- al re-recortar se borraba la última parte ENTERA (la 10 perdía la
  «La Bandita 164» recién ganada) para arreglar un exceso mínimo.
"""
import pathlib
import sys
import unittest

RAIZ = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RAIZ))

from generar_variantes import _ajustar_meta, generar


def _paras(letra: str, n: int, largo: int = 400) -> str:
    return "\n\n".join(letra * largo for _ in range(n))


def _cierre() -> str:
    return ("## ❓ Preguntas frecuentes\n\n" + _paras("c", 2, 200) +
            "\n\n## 📤 Compartir sin enlaces\n\nTexto de cierre.\n")


MAPA = ("# Publicación 99 · Prueba\n\n🗺️ Mapa de esta guía\n\n"
        "├── ⚡ En una página\n└── 🔗 Enlaces\n\n")


def pieza_164() -> str:
    """Tres partes: la 3ª se recorta entera y la 2ª (recién ganada) debe sobrevivir.

    Tras quitar la 3ª, cuerpo+cierre queda justo bajo el tope, pero la nota
    (≈260 car.) y el mapa rehecho empujan el total sobre 48.000: el exceso
    se pela del párrafo final, no borrando la parte 2 entera."""
    cierre = _cierre()
    p2 = ("# La Bandita 2 · Segunda parte que debe sobrevivir\n\n## 1 · La forma\n\n" +
          _paras("b", 3) + "\n\n## 2 · Ejercicio\n\n" + _paras("e", 2))
    p3 = "# La Bandita 3 · Tercera parte que sí se recorta\n\n" + _paras("d", 9)
    p1 = "# La Bandita 1 · Primera parte rellenable\n\n"
    # rellena la 1ª (párrafos cortos) hasta dejar cuerpo+cierre en ~47.850 sin la 3ª
    objetivo = 47850
    while len(MAPA + p1 + p2 + "\n\n" + cierre) < objetivo:
        p1 += "r" * 100 + "\n\n"
    return MAPA + p1 + p2 + "\n\n" + p3 + "\n\n" + cierre


def pieza_01() -> str:
    """Una sola parte «# La Bandita» con secciones ## numeradas (respaldo de recortar)."""
    cabecera = "# Publicación 99 · Prueba\n\n## 1 · Cabecera que debe sobrevivir\n\n"
    while len(cabecera) < 43000:
        cabecera += "r" * 100 + "\n\n"
    banda = "# La Bandita 14 · Parte única con secciones\n\n"
    for i in range(1, 9):
        banda += f"\n\n## {i} · Sección {i}\n\n" + _paras(str(i), 2, 600)
    return cabecera + banda + "\n\n" + _cierre()


class TestAjustarMeta(unittest.TestCase):
    def test_pieza_ganada_sobrevive_y_una_sola_nota(self):
        meta, quitadas = _ajustar_meta(pieza_164())
        self.assertLessEqual(len(meta), 48000)
        self.assertEqual(meta.count("**Nota de recorte para Meta"), 1)
        # la parte 2 queda (titular y primera sección), la 3ª no como titular
        self.assertIn("# La Bandita 2 · Segunda parte que debe sobrevivir", meta)
        self.assertIn("## 1 · La forma", meta)
        self.assertNotIn("\n# La Bandita 3 ·", meta)
        self.assertTrue(any("La Bandita 3" in q for q in quitadas))

    def test_sin_falso_titular_dentro_de_la_nota(self):
        meta, _ = _ajustar_meta(pieza_01())
        self.assertLessEqual(len(meta), 48000)
        self.assertEqual(meta.count("**Nota de recorte para Meta"), 1)
        self.assertIn("## 1 · Cabecera que debe sobrevivir", meta)
        nota = meta[meta.index("**Nota de recorte para Meta"):]
        self.assertNotIn("\n# ", nota)  # la nota es un solo párrafo, sin titulares falsos

    def test_generar_escribe_meta_verde(self):
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            pieza = pathlib.Path(tmp) / "99-prueba.md"
            pieza.write_text(pieza_164(), encoding="utf-8")
            self.assertEqual(generar(pieza, forzar=True), 0)
            meta = (pathlib.Path(tmp) / "99-prueba-META.md").read_text(encoding="utf-8")
            self.assertLessEqual(len(meta), 48000)
            self.assertEqual(meta.count("**Nota de recorte para Meta"), 1)
            self.assertIn("# La Bandita 2 · Segunda parte que debe sobrevivir", meta)


if __name__ == "__main__":
    unittest.main()
