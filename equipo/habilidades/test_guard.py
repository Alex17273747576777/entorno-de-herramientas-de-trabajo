"""Tests del guardián: cada caso es un error que YA se cometió, reproducido en pequeño.

Si algún día alguien relaja una regla, esto se pone rojo y recuerda por qué estaba.
"""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from guard import Guardia  # noqa: E402


def preparar(tmp_path: Path, ficheros: dict[str, str]) -> Guardia:
    """Repo git mínimo con los ficheros dados, ya modificados respecto de HEAD."""
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    subprocess.run(["git", "-c", "user.email=a@b", "-c", "user.name=a", "commit", "-q",
                    "--allow-empty", "-m", "base"], cwd=tmp_path, check=True)
    for nombre, contenido in ficheros.items():
        p = tmp_path / nombre
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(contenido, encoding="utf-8")
    return Guardia(tmp_path)


def reglas(hallazgos):
    return {h.regla for h in hallazgos}


def test_token_en_fichero_bloquea(tmp_path):
    """Error real: un token acabó en el árbol y hubo que purgar el historial."""
    g = preparar(tmp_path, {"nota.md": "cabecera: ghp_" + "A" * 36 + "\n"})
    assert "credencial" in reglas(g.ejecutar())


def test_try_sin_finally_bloquea(tmp_path):
    """Error real: `Unresolved reference` + `Expecting 'catch' or 'finally'` tras un script de limpieza."""
    codigo = "fun f() {\n    val x = 1\n    try {\n        println(x)\n    }\n}\n"
    g = preparar(tmp_path, {"A.kt": codigo})
    assert "try-sin-cierre" in reglas(g.ejecutar())


def test_llaves_descuadradas_bloquean(tmp_path):
    g = preparar(tmp_path, {"A.kt": "fun f() {\n    if (true) {\n}\n"})
    assert "balance" in reglas(g.ejecutar())


def test_llave_dentro_de_cadena_no_cuenta(tmp_path):
    """Falso positivo que haría inútil el guardián: las llaves de un literal no descuadran nada."""
    g = preparar(tmp_path, {"A.kt": 'fun f() = "{ no es una llave }"\n'})
    assert "balance" not in reglas(g.ejecutar())


def test_import_dsl_es_aviso_no_bloqueo(tmp_path):
    """Error real: se dudó de si `.size()` necesitaba import. Es miembro del Builder; avisar sin bloquear."""
    codigo = "fun f() {\n    val b = ImageRequest.Builder(c)\n        .size(10)\n}\n"
    g = preparar(tmp_path, {"A.kt": codigo})
    h = [x for x in g.ejecutar() if x.regla == "import-dsl"]
    assert h and all(not x.grave for x in h)


def test_prosa_mayuscula_en_fun_bloquea(tmp_path):
    g = preparar(tmp_path, {"A.kt": "fun CargarPagina() {}\n"})
    assert "prosa" in reglas(g.ejecutar())


def test_nombre_de_test_con_backticks_pasa(tmp_path):
    """La excepción existe y hay que respetarla, o se bloquean 1.634 tests legítimos."""
    g = preparar(tmp_path, {"A.kt": "fun `carga la página`() {}\n"})
    assert "prosa" not in reglas(g.ejecutar())


def test_codigo_limpio_no_reporta_nada(tmp_path):
    codigo = "fun f(a: Int): Int {\n    return try {\n        a + 1\n    } catch (e: Exception) {\n        0\n    }\n}\n"
    g = preparar(tmp_path, {"A.kt": codigo})
    assert g.ejecutar() == []


def test_fichero_de_credenciales_en_el_repo_bloquea(tmp_path):
    """Un tokens.json dentro del repo es el siguiente `git add -A` llevándose el token."""
    g = preparar(tmp_path, {"config/tokens.json": '{"github_fino": "x"}\n'})
    assert "credencial-en-arbol" in reglas(g.ejecutar())


if __name__ == '__main__':
    # Ejecutado directamente no probaba NADA y devolvía 0: un verde falso.
    # Ahora delega en pytest, recibe la opción --autoprueba sin pasársela a pytest
    # (se la pasaba y por eso «no tests ran»), y EXIGE que se hayan ejecutado pruebas.
    import pytest
    cod = pytest.main([__file__, '-q'])
    # segunda red de seguridad: aunque pytest devuelva 0, sin pruebas no hay éxito (R-2)
    if cod == 0:
        r = pytest.main([__file__, '-q', '--collect-only'])
        if r != 0:
            print('  VERDE FALSO: pytest devolvió 0 sin recolectar pruebas')
            raise SystemExit(1)
    raise SystemExit(cod)
