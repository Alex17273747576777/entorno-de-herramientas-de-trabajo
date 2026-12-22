"""Pruebas del motor del censo robusto: backoff, registro, ejecución, checkpoints y hashes."""
import hashlib
import json
import os
import pathlib
import sys
import tempfile
import unittest
import uuid

RAIZ = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(RAIZ))

import censo_robusto as cr


class Backoff(unittest.TestCase):
    def test_es_exponencial(self):
        for intento in range(4):
            for _ in range(50):
                v = cr.backoff_segundos(intento, jitter=False)
                self.assertAlmostEqual(v, 2 ** intento, places=3)

    def test_el_jitter_es_mas_menos_diez(self):
        for intento in range(4):
            esperado = 2 ** intento
            valores = [cr.backoff_segundos(intento) for _ in range(200)]
            self.assertGreaterEqual(min(valores), esperado * 0.9 - 1e-9)
            self.assertLessEqual(max(valores), esperado * 1.1 + 1e-9)


class RegistroLog(unittest.TestCase):
    def test_lineas_jsonl_con_ts_y_run_id(self):
        with tempfile.TemporaryDirectory() as d:
            ruta = pathlib.Path(d) / "x.log.jsonl"
            r = cr.Registro(ruta, "DEBUG")
            r.info("inicio", pid=1)
            r.warn("algo", detalle="x")
            r.error("malo")
            lineas = [json.loads(l) for l in ruta.read_text(encoding="utf-8").splitlines()]
        self.assertEqual([x["evento"] for x in lineas], ["inicio", "algo", "malo"])
        for x in lineas:
            uuid.UUID(x["run_id"])  # es un UUID válido
            self.assertIn("T", x["ts"])
            self.assertTrue(x["ts"].endswith(("Z", "+00:00")) or "+" in x["ts"][-6:] or "-" in x["ts"][-6:])
            self.assertEqual(x["run_id"], lineas[0]["run_id"])

    def test_el_nivel_filtra(self):
        with tempfile.TemporaryDirectory() as d:
            ruta = pathlib.Path(d) / "x.log"
            r = cr.Registro(ruta, "WARN")
            r.info("no debe verse")
            r.warn("sí")
            texto = ruta.read_text(encoding="utf-8")
        self.assertNotIn("no debe verse", texto)
        self.assertIn("sí", texto)

    def test_un_nivel_invalido_se_rechaza(self):
        with self.assertRaises(ValueError):
            cr.Registro(pathlib.Path("/tmp/x"), "FATAL")


class Ejecucion(unittest.TestCase):
    def test_ok_devuelve_salida(self):
        with tempfile.TemporaryDirectory() as d:
            r = cr.Registro(pathlib.Path(d) / "l", "DEBUG")
            codigo, salida = cr.ejecuta(["sh", "-c", "echo hola"], r, espera=lambda s: None)
        self.assertEqual(codigo, 0)
        self.assertEqual(salida.strip(), "hola")

    def test_reintenta_y_falla(self):
        with tempfile.TemporaryDirectory() as d:
            log = pathlib.Path(d) / "l"
            r = cr.Registro(log, "DEBUG")
            codigo, _ = cr.ejecuta(["sh", "-c", "exit 3"], r, max_reintentos=3, espera=lambda s: None)
            lineas = [json.loads(l) for l in log.read_text(encoding="utf-8").splitlines()]
        self.assertEqual(codigo, -1)
        self.assertEqual(sum(1 for x in lineas if x["evento"] == "comando"), 3)
        self.assertEqual(sum(1 for x in lineas if x["evento"] == "reintento"), 2)
        self.assertEqual(sum(1 for x in lineas if x["evento"] == "comando_fallido"), 1)

    def test_el_timeout_se_registra(self):
        with tempfile.TemporaryDirectory() as d:
            log = pathlib.Path(d) / "l"
            r = cr.Registro(log, "DEBUG")
            codigo, _ = cr.ejecuta(["sh", "-c", "sleep 2"], r, max_reintentos=1, timeout=0.2, espera=lambda s: None)
            texto = log.read_text(encoding="utf-8")
        self.assertEqual(codigo, -1)
        self.assertIn("timeout", texto)

    def test_no_se_registran_los_valores_del_entorno(self):
        os.environ["SECRETO_DE_PRUEBA"] = "NO-DEBE-APARECER"
        try:
            with tempfile.TemporaryDirectory() as d:
                log = pathlib.Path(d) / "l"
                r = cr.Registro(log, "DEBUG")
                cr.ejecuta(["sh", "-c", "echo $SECRETO_DE_PRUEBA"], r, espera=lambda s: None)
                texto = log.read_text(encoding="utf-8")
        finally:
            del os.environ["SECRETO_DE_PRUEBA"]
        self.assertNotIn("NO-DEBE-APARECER", texto)


class CheckpointsYHashes(unittest.TestCase):
    def test_sha256_conocido(self):
        with tempfile.TemporaryDirectory() as d:
            f = pathlib.Path(d) / "x"
            f.write_bytes(b"abc")
            self.assertEqual(cr.sha256_de(f), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
            self.assertEqual(cr.sha256_de(f), hashlib.sha256(b"abc").hexdigest())

    def test_checkpoint_ida_y_vuelta_sin_tmp(self):
        with tempfile.TemporaryDirectory() as d:
            cp = cr.Checkpoint(pathlib.Path(d) / "ck.json")
            self.assertEqual(cp.carga(), {})
            estado = {"repos": ["a/b", "c/d"], "offset": 2}
            cp.guarda(estado)
            self.assertEqual(cp.carga(), estado)
            self.assertEqual(list(pathlib.Path(d).glob("*.tmp")), [], "no queda fichero temporal")

    def test_combina_por_clave_sin_duplicados(self):
        base = [{"recurso": "a", "v": 1}, {"recurso": "b", "v": 1}]
        nuevos = [{"recurso": "a", "v": 2}, {"recurso": "c", "v": 1}]
        r = cr.combina(base, nuevos)
        self.assertEqual(len(r), 3)
        self.assertEqual(next(x for x in r if x["recurso"] == "a")["v"], 2)


class CLI(unittest.TestCase):
    def corre(self, argv):
        viejo = sys.argv
        sys.argv = ["censo_robusto.py"] + argv
        try:
            return cr.main()
        finally:
            sys.argv = viejo

    def test_sin_comando_devuelve_2(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(self.corre(["--log", f"{d}/l", "--checkpoint", f"{d}/c"]), 2)

    def test_con_comando_ok_guarda_checkpoint_y_hash(self):
        with tempfile.TemporaryDirectory() as d:
            f = pathlib.Path(d) / "x"
            f.write_text("hola", encoding="utf-8")
            codigo = self.corre(["--log", f"{d}/l", "--checkpoint", f"{d}/c", "--hash", str(f), "--", "sh", "-c", "exit 0"])
            self.assertEqual(codigo, 0)
            estado = cr.Checkpoint(pathlib.Path(f"{d}/c")).carga()
            self.assertEqual(estado["codigo"], 0)
            self.assertEqual(estado["comando"][0], "sh")
            self.assertIn("sha256", (pathlib.Path(d) / "l").read_text(encoding="utf-8"))

    def test_con_comando_que_falla_devuelve_1(self):
        with tempfile.TemporaryDirectory() as d:
            codigo = self.corre(["--log", f"{d}/l", "--checkpoint", f"{d}/c", "--", "sh", "-c", "exit 5"])
        self.assertEqual(codigo, 1)


if __name__ == "__main__":
    unittest.main(verbosity=2)
