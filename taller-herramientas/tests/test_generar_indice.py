#!/usr/bin/env python3
"""Pruebas de generar-indice-publicaciones.py.

Regresión del punto ciego de M86 (2026-12-31): dos tríos con el mismo número
(p. ej. 14-la-brujula-tranquila* y 14-lista-literaria*) se pisaban en piezas[n][tipo],
dejando invisible el primer trío y contando 48 ficheros en vez de 51.
"""
import importlib.util
import pathlib
import tempfile
import unittest
from unittest import mock

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "generar-indice-publicaciones.py"
SPEC = importlib.util.spec_from_file_location("generar_indice_publicaciones", SCRIPT)
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


def _escribir_trio(carpeta: pathlib.Path, prefijo: str, titulo: str):
    (carpeta / f"{prefijo}.md").write_text(f"# {titulo}\n\nCuerpo público.\n", encoding="utf-8")
    (carpeta / f"{prefijo}-PRIVADA.md").write_text(f"# {titulo}\n\nCuerpo privado.\n", encoding="utf-8")
    (carpeta / f"{prefijo}-META.md").write_text(f"# {titulo}\n\nCuerpo meta.\n", encoding="utf-8")


class TestGenerarIndice(unittest.TestCase):
    def test_parsear_nombre(self):
        self.assertEqual(MOD.parsear_nombre("14-la-brujula-tranquila.md"), (14, "la-brujula-tranquila", "PUBLICA"))
        self.assertEqual(MOD.parsear_nombre("14-la-brujula-tranquila-PRIVADA.md"), (14, "la-brujula-tranquila", "PRIVADA"))
        self.assertEqual(MOD.parsear_nombre("14-la-brujula-tranquila-META.md"), (14, "la-brujula-tranquila", "META"))
        self.assertEqual(MOD.parsear_nombre("01-empezar-aqui.md"), (1, "empezar-aqui", "PUBLICA"))
        self.assertIsNone(MOD.parsear_nombre("README.md"))

    def test_dos_trios_mismo_numero_no_se_pisan(self):
        with tempfile.TemporaryDirectory() as tmp:
            carpeta = pathlib.Path(tmp)
            _escribir_trio(carpeta, "01-empezar-aqui", "Publicación 01 · Empieza aquí")
            _escribir_trio(carpeta, "14-la-brujula-tranquila", "Publicación 14 · La brújula tranquila")
            _escribir_trio(carpeta, "14-lista-literaria", "Publicación 14 · Una lista literaria")
            (carpeta / "01-comentario-fijado.md").write_text("# Comentario\n", encoding="utf-8")

            def falso_run(cmd, capture_output=True, text=True, check=False):
                nombre = pathlib.Path(cmd[1]).name
                if nombre == "14-la-brujula-tranquila-META.md":
                    return mock.Mock(returncode=1, stdout="ROJO C22: dominio en Meta\n")
                return mock.Mock(returncode=0, stdout="VERDE\n")

            with mock.patch.object(MOD.subprocess, "run", side_effect=falso_run):
                md, resumen = MOD.generar_indice(carpeta=carpeta, validador=pathlib.Path("/bin/true"), hoy="2026-12-31")

        self.assertEqual(resumen["piezas"], 3)
        self.assertEqual(resumen["ficheros"], 9)
        self.assertEqual(resumen["comentarios"], 1)
        self.assertEqual(resumen["duplicados"], [14])
        self.assertEqual(resumen["verde"], 8)
        self.assertEqual(resumen["rojo"], 1)
        self.assertEqual(resumen["piezas_verde"], 2)
        self.assertEqual(resumen["piezas_rojo"], 1)

        self.assertIn("**3 piezas** · 9 ficheros de publicación · 1 comentarios fijados", md)
        self.assertIn("Aviso de numeración duplicada:** 14 (2 tríos).", md)
        self.assertIn("| 01 | Empieza aquí |", md)
        self.assertIn("| 14 (la-brujula-tranquila) | La brújula tranquila |", md)
        self.assertIn("| 14 (lista-literaria) | Una lista literaria |", md)
        self.assertIn("`14-la-brujula-tranquila-META.md`", md)
        self.assertIn("C22: dominio en Meta", md)


if __name__ == "__main__":
    unittest.main()
