#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Pruebas de revisar_contenido: el comprobante debe cazar los fallos y dejar pasar lo bueno."""
import pathlib
import sys
import unittest

RAIZ = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RAIZ))

from herramientas.revisar_contenido import (  # noqa: E402
    densidad, emojis, ortografia, puntos_enlaces, tonos)

BUENA = """# Pieza de prueba

## ⚡ En una página

Hola, amigo. Este es un ejemplo: se explica con un porqué y se mide con un criterio.

## 🧪 Prueba

Evidencia medido: el informe se declara con su fuente. Prueba esto y revisa el resultado.

## 🛠️ Herramienta

El commit del repo y el build de Gradle se leen con su hash en el log.
"""

MALA = """# Mala

la la repetida.

Mira mirahttps://ejemplo.org/x y también texto.https://otro.org/y

Un emoji raro: 🦄 y otro: ⚡
"""


class Comprobante(unittest.TestCase):
    def test_la_buena_no_tiene_errores_deterministas(self):
        self.assertEqual(ortografia(BUENA)["deterministas"], [])

    def test_caza_palabra_repetida(self):
        self.assertTrue(any("repetida" in x for x in ortografia("esto es hola hola repetida")["deterministas"]))

    def test_caza_url_pegada_a_palabra(self):
        self.assertTrue(any("pegada" in x for x in puntos_enlaces(MALA)))

    def test_caza_punto_antes_de_enlace(self):
        self.assertTrue(any("punto precede" in x for x in puntos_enlaces(MALA)))

    def test_caza_emoji_no_declarado(self):
        self.assertIn("🦄", emojis(MALA)["no_declarados"])

    def test_emoji_declarado_entra_con_su_indice(self):
        e = emojis(BUENA)
        self.assertIn("⚡", e["indice"])
        self.assertEqual(e["indice"]["⚡"]["significado"], "resumen rápido")

    def test_el_indice_se_adapta_a_la_pieza(self):
        # solo los emojis que ESA pieza usa, no el diccionario entero
        self.assertLess(len(emojis(BUENA)["indice"]), 5)

    def test_una_sola_voz_se_avisa(self):
        solo_tecnico = "# X\n\nrepo commit build api json hash log gradle sdk apk\n\nrepo commit build api\n"
        self.assertTrue(tonos(solo_tecnico)["una_sola_voz"])

    def test_varios_tonos_no_se_avisa(self):
        self.assertFalse(tonos(BUENA)["una_sola_voz"])

    def test_densidad_cuenta_parrafos(self):
        self.assertGreaterEqual(densidad(BUENA, "breve")["parrafos"], 3)


if __name__ == "__main__":
    unittest.main(verbosity=2)
