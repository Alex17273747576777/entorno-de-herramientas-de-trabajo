"""La comprobación que impide que una prueba se quede sin quien la ejecute.

Prueba de la prueba: si `bin/pruebas-descubiertas.py` no puede fallar, no protege nada. Aquí se le
mete una prueba huérfana en un árbol temporal y se exige que la encuentre.
"""

import importlib.util
import pathlib
import shutil
import tempfile
import unittest

RAIZ = pathlib.Path(__file__).resolve().parents[1]


def cargar():
    spec = importlib.util.spec_from_file_location("descubiertas", RAIZ / "bin" / "pruebas-descubiertas.py")
    modulo = importlib.util.module_from_spec(spec)
    assert spec.loader is not None
    spec.loader.exec_module(modulo)
    return modulo


class PruebasDescubiertasTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.arbol = pathlib.Path(self._tmp.name)
        (self.arbol / "bin").mkdir()
        shutil.copy2(RAIZ / "bin" / "pruebas-descubiertas.py", self.arbol / "bin")
        shutil.copy2(RAIZ / "Makefile", self.arbol / "Makefile")
        for carpeta in ("tests", "proyectos/gltools-reborn/herramientas", "proyectos/la-bandita/manual-v0.0.1"):
            (self.arbol / carpeta).mkdir(parents=True, exist_ok=True)
        self.modulo = cargar()

    def tearDown(self):
        self._tmp.cleanup()

    def test_el_arbol_real_no_tiene_pruebas_huerfanas(self):
        self.assertEqual(self.modulo.main(), 0, "alguna prueba del repositorio no la ejecuta 'make todo'")

    def test_una_prueba_en_carpeta_desconocida_sale_con_uno(self):
        mod = cargar()
        (self.arbol / "pruebas-sueltas").mkdir()
        (self.arbol / "pruebas-sueltas" / "test_huerfana.py").write_text("print('x')\n")
        self.assertEqual(mod.main(self.arbol), 1, "una prueba que nadie llama tiene que cortar")

    def test_si_el_destino_desaparece_del_makefile_tambien(self):
        mod = cargar()
        (self.arbol / "proyectos/la-bandita/manual-v0.0.1/test_algo.py").write_text("print('x')\n")
        makefile = (self.arbol / "Makefile").read_text()
        (self.arbol / "Makefile").write_text(makefile.replace("manual-tests", "otro-nombre"))
        self.assertEqual(
            mod.main(self.arbol), 1, "si el destino se renombra, la carpeta se queda sin quien la lance"
        )


if __name__ == "__main__":
    unittest.main()
