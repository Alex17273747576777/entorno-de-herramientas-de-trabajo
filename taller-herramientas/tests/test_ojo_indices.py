#!/usr/bin/env python3
"""Pruebas de CLI y límites de ojo_indices.py."""
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

RAIZ = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RAIZ))

import ojo_indices as oi

SCRIPT = RAIZ / "ojo_indices.py"
WIKI_FIXTURE = """# ► Intro
- [Fuera](https://fuera.example/no-semilla)

# ► Indexes
- [Uno](https://github.com/org/uno)
- [Dos](https://otro.example/dos)

# ► Otro bloque
- [Tarde](https://otro.example/no-semilla)
"""


class TestOjoIndices(unittest.TestCase):
    def test_help_muestra_solo_flags_pedido_y_no_rastrea(self):
        r = subprocess.run([sys.executable, str(SCRIPT), "--help"], capture_output=True, text=True, check=False)
        self.assertEqual(r.returncode, 0)
        self.assertIn("--wiki", r.stdout)
        self.assertIn("--profundidad", r.stdout)
        self.assertIn("--tope", r.stdout)
        self.assertNotIn("--estado", r.stdout)
        self.assertNotIn("--informe", r.stdout)
        self.assertNotIn("INFORME:", r.stdout)

    def test_parsear_args_valores_y_validaciones(self):
        args = oi.parsear_args(["--wiki", "/tmp/misc.md", "--profundidad", "0", "--tope", "42"])
        self.assertEqual(args.wiki, pathlib.Path("/tmp/misc.md"))
        self.assertEqual(args.profundidad, 0)
        self.assertEqual(args.tope, 42)

        with self.assertRaises(SystemExit) as cm:
            oi.parsear_args(["--desconocido", "1"])
        self.assertEqual(cm.exception.code, 2)

        with self.assertRaises(SystemExit) as cm:
            oi.parsear_args(["--profundidad", "-1"])
        self.assertEqual(cm.exception.code, 2)

        with self.assertRaises(SystemExit) as cm:
            oi.parsear_args(["--tope", "-5"])
        self.assertEqual(cm.exception.code, 2)

    def test_semillas_desde_wiki_parametro(self):
        with tempfile.TemporaryDirectory() as tmp:
            wiki = pathlib.Path(tmp) / "misc.md"
            wiki.write_text(WIKI_FIXTURE, encoding="utf-8")
            self.assertEqual(
                oi.semillas(wiki),
                ["https://github.com/org/uno", "https://otro.example/dos"],
            )

    def test_profundidad_cero_no_expande_y_tope_limita(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = pathlib.Path(tmp)
            wiki = base / "misc.md"
            estado = base / "_informes" / "ojo-indices.jsonl"
            informe = base / "_informes" / "indices.json"
            wiki.write_text(WIKI_FIXTURE, encoding="utf-8")

            html_con_hijo = b'<a href="https://hijo.example/prof1">hijo</a>'
            with (
                mock.patch.object(oi, "ESTADO", estado),
                mock.patch.object(oi, "INFORME", informe),
                mock.patch.object(oi, "medir", return_value=(200, "text/html", html_con_hijo)),
                mock.patch.object(oi.time, "sleep", return_value=None),
            ):
                oi.main(["--wiki", str(wiki), "--profundidad", "0", "--tope", "10"])

            registros = [json.loads(l) for l in estado.read_text(encoding="utf-8").splitlines()]
            self.assertEqual(len(registros), 2)
            self.assertTrue(all(r["prof"] == 0 for r in registros))
            self.assertEqual([r["url"] for r in registros], [
                "https://github.com/org/uno",
                "https://otro.example/dos",
            ])
            resumen = json.loads(informe.read_text(encoding="utf-8"))
            self.assertEqual(resumen["total"], 2)

            estado_tope = base / "_informes" / "tope.jsonl"
            informe_tope = base / "_informes" / "tope.json"
            with (
                mock.patch.object(oi, "ESTADO", estado_tope),
                mock.patch.object(oi, "INFORME", informe_tope),
                mock.patch.object(oi, "medir", return_value=(200, "text/html", html_con_hijo)),
                mock.patch.object(oi.time, "sleep", return_value=None),
            ):
                oi.main(["--wiki", str(wiki), "--profundidad", "2", "--tope", "1"])
            registros_tope = [json.loads(l) for l in estado_tope.read_text(encoding="utf-8").splitlines()]
            self.assertEqual(len(registros_tope), 1)


if __name__ == "__main__":
    unittest.main()
