#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Pruebas de validar_publicacion: el validador debe aprobar la pieza buena y cazar la mala.

Control negativo incluido: una pieza con la firma cambiada, una expresión prohibida y una
promesa de vigilancia debe devolver fallos (C5, C9, C10...). Si el validador no muerde,
estas pruebas fallan.
"""
import pathlib
import sys
import unittest

RAIZ = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RAIZ))

from herramientas.validar_publicacion import validar  # noqa: E402


def pieza(extra: str = "", firma=True, url="https://ejemplo.org/app") -> str:
    faq = "\n".join(f"**¿Pregunta {i}?** Respuesta honesta {i}." for i in range(1, 7))
    firm = "La Bandita informa a partir de fuentes fechadas." if firma else "Gracias por leer."
    return f"""Publicación 07 — Prueba del molde

La Bandita · 13 de diciembre de 2026

🗺️ Mapa de esta guía

├── ⚡ En una página
├── 🏪 Tiendas
├── 📊 Datos
├── ❓ Preguntas frecuentes
└── 🔗 Enlaces

# ⚡ En una página

Esta pieza prueba el molde. Define, da alcance y delimita lo que no cubre.

# 🏪 Tiendas

**App** ★12 · {url} · v1.2 (2026-12-01) · GPL-3.0 · "una descripción citada".

# 📊 Datos

Datos medidos para la prueba.

# 🧪 Lo que se probó

Esta prueba se ejecuta de verdad.

# ⚖️ Veredicto

Apto: el molde pasa.

# 🕳️ Huecos declarados

Ninguno en la prueba.

# 🔁 Actualización

Se mide al corte del 13-dic.

{extra}

# ❓ Preguntas frecuentes

{faq}

# 🔗 Enlaces

- {url}

—¿Y cuál vale?
—El que amaneció con release nueva.

{firm}

Remate propio: la prueba de hoy vale más que la promesa de mañana.
"""


class Molde(unittest.TestCase):
    def test_la_pieza_buena_pasa(self):
        self.assertEqual(validar(pieza()), [], "la pieza buena no debe tener fallos")

    def test_la_firma_cambiada_se_caza(self):
        fallos = validar(pieza(firma=False))
        self.assertTrue(any(f.startswith("C5") for f in fallos), fallos)

    def test_la_expresion_prohibida_se_caza(self):
        fallos = validar(pieza(extra="Es imprescindible y la mejor para todos."))
        self.assertTrue(any(f.startswith("C9") for f in fallos), fallos)

    def test_la_frase_normal_no_se_caza(self):
        # «la mejor ayuda posible» es español normal: no es un superlativo de marketing
        fallos = validar(pieza(extra="Escribe la mejor ayuda posible, con calma."))
        self.assertFalse(any(f.startswith("C9") for f in fallos), fallos)

    def test_la_promesa_de_vigilancia_se_caza(self):
        fallos = validar(pieza(extra="Te avisaré cuando salga la próxima versión."))
        self.assertTrue(any(f.startswith("C10") for f in fallos), fallos)

    def test_el_enlace_fuera_de_lista_se_caza(self):
        fallos = validar(pieza(extra="Mira también https://otro-sitio.org/x"))
        self.assertTrue(any(f.startswith("C11") for f in fallos), fallos)

    def test_el_numero_de_un_digito_se_caza(self):
        fallos = validar(pieza().replace("Publicación 07", "Publicación 7"))
        self.assertTrue(any(f.startswith("C1") for f in fallos), fallos)

    def test_el_rango_de_facebook_se_caza(self):
        # Facebook: 50.000–65.000. 70k se pasa; 55k entra.
        pasado = pieza() + ("relleno " * 9000)
        self.assertTrue(any(f.startswith("C16") for f in validar(pasado, "facebook")),
                        "en Facebook, pasar de 65.000 debe señalarse")
        vale = pieza() + ("x " * 27000)  # ~55.000 caracteres
        self.assertFalse(any(f.startswith("C16") for f in validar(vale, "facebook")),
                         "una pieza de ~55.000 no debe señalarse en Facebook")
        self.assertFalse(any(f.startswith("C16") for f in validar(pasado, "archivo")),
                         "sin plataforma no se aplica C16")

    def test_el_maximo_de_la_casa_se_caza(self):
        # nuevo máximo obligatorio: 84.000 caracteres
        enorme = pieza() + ("x" * 84000)
        self.assertTrue(any(f.startswith("C12") for f in validar(enorme)), "el máximo de la casa debe morder")

    def test_las_secciones_nuevas_son_obligatorias(self):
        # C17: Lo que se probó · Veredicto · Huecos declarados · Actualización
        sin_veredicto = pieza().replace("# ⚖️ Veredicto", "# Otra cosa")
        self.assertTrue(any(f.startswith("C17") for f in validar(sin_veredicto)), "falta Veredicto y debe fallar")

    def test_la_version_meta_no_puede_llevar_dominios(self):
        # C22: en Meta (lleva «Compartir sin enlaces»), ni Dispatchers.IO ni f-droid.org
        meta = "# T\n\n## 📤 Compartir sin enlaces\n\nSe cita Dispatchers.IO y f-droid.org.\n"
        self.assertTrue(any(f.startswith("C22") for f in validar(meta)), validar(meta))
        limpia = "# T\n\n## 📤 Compartir sin enlaces\n\nSe cita el hilo de entrada/salida y F-Droid.\n"
        self.assertFalse(any(f.startswith("C22") for f in validar(limpia)), "sin dominios no debe fallar")

    def test_el_mapa_que_promete_lo_que_no_hay_se_caza(self):
        # nueva comprobación C2b: el mapa no puede prometer secciones inexistentes
        rota = pieza().replace("├── 📊 Datos", "├── 🧪 Sección fantasma")
        fallos = validar(rota)
        self.assertTrue(any(f.startswith("C2b") for f in fallos), fallos)

    def test_la_nota_al_pie_sin_fecha_se_caza(self):
        # nueva comprobación C15: una nota sin fecha no existe
        fallos = validar(pieza() + "\n**Nota pendiente:** algo sin fecha.\n")
        self.assertTrue(any(f.startswith("C15") for f in fallos), fallos)

    def test_la_nota_al_pie_con_fecha_pasa(self):
        fallos = validar(pieza() + "\n**Nota del corte (14-dic):** algo con fecha.\n")
        self.assertFalse(any(f.startswith("C15") for f in fallos), fallos)


if __name__ == "__main__":
    unittest.main(verbosity=2)
