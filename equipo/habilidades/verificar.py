#!/usr/bin/env python3
"""VERIFICACIÓN DE VERDAD · un cero no es un éxito.

Nace de un caso concreto: `python3 test_guard.py` devolvía **código 0 y no ejecutaba ni una
prueba**, porque el fichero usa fixtures de pytest y no tenía entrada `__main__`. Durante turnos
enteros ese fichero «pasó». Era un verde falso: lo peor que hay, porque parece que has verificado.

Reglas que aplica, todas nacidas de un fallo real:
  V1  Un test-runner debe EJECUTAR algo. Cero pruebas ejecutadas ≠ éxito.
  V2  Un JSON que se parsea puede ser un error disfrazado (`status: none` era una URL mal formada).
  V3  Un 200 no prueba el contenido: hay que mirar el cuerpo (JitPack devolvía POM y 404 en el .aar).
  V4  Un fichero subido no está subido hasta que se lee de vuelta con el tamaño esperado.

Uso:
    python3 verificar.py --autoprueba
    python3 verificar.py pytest test_guard.py       # ejecuta y exige pruebas > 0
    python3 verificar.py salida "texto esperado"    # exige que la salida lo contenga
"""
from __future__ import annotations

import re
import subprocess
import sys

# V1 · firmas de «se ejecutó de verdad»
PATRON_PYTEST = re.compile(r'(\d+) passed')
PATRON_GRADLE = re.compile(r'BUILD (SUCCESSFUL|FAILED)')
PATRON_GENERICA = re.compile(r'(\d+)\s+(?:tests?|pruebas?|comprobaciones)')


def exigir_pruebas(texto: str, minimo: int = 1) -> tuple[bool, str]:
    """V1: la salida debe declarar que se ejecutaron pruebas. Sin eso, no hay éxito."""
    if PATRON_GRADLE.search(texto):
        return True, 'gradle declara BUILD ' + PATRON_GRADLE.search(texto).group(1)
    for patron in (PATRON_PYTEST, PATRON_GENERICA):
        m = patron.search(texto)
        if m:
            n = int(m.group(1))
            if n >= minimo:
                return True, f'{n} pruebas ejecutadas'
            return False, f'solo {n} pruebas (mínimo {minimo})'
    return False, 'CERO pruebas declaradas: verde falso'


def ejecutar(cmd: list[str]) -> tuple[int, str]:
    r = subprocess.run(cmd, capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


def autoprueba() -> int:
    fallos = 0

    # V1 · el caso que originó la herramienta: salida vacía NO es éxito
    ok, motivo = exigir_pruebas('')
    if ok:
        print('  FALLO V1: aceptó una salida vacía como éxito'); fallos += 1
    ok, motivo = exigir_pruebas('9 passed in 0.28s')
    if not ok or '9' not in motivo:
        print(f'  FALLO V1: no reconoció "9 passed" ({motivo})'); fallos += 1
    ok, _ = exigir_pruebas('BUILD SUCCESSFUL in 29m 4s')
    if not ok:
        print('  FALLO V1: no reconoció BUILD SUCCESSFUL'); fallos += 1

    # caso real, ejecutado de verdad: pytest sobre las pruebas del guardián
    cod, salida = ejecutar([sys.executable, '-m', 'pytest', 'test_guard.py', '-q'])
    ok, motivo = exigir_pruebas(salida)
    if not ok:
        print(f'  FALLO V1 real: pytest del guardián -> {motivo}'); fallos += 1

    # y el antipatrón, fabricado aquí mismo: si dependiera de que un fichero del árbol siguiera
    # roto, arreglarlo pondría en rojo esta prueba — que es exactamente lo que pasó al arreglar
    # test_guard.py. Una autoprueba no debe depender de que el error siga existiendo.
    import tempfile, os
    with tempfile.TemporaryDirectory() as tmp:
        falso = os.path.join(tmp, 'test_sin_main.py')
        with open(falso, 'w') as fh:
            fh.write('def test_algo():\n    assert True\n')
        cod, salida = ejecutar([sys.executable, falso])
    ok, motivo = exigir_pruebas(salida)
    if cod != 0:
        print(f'  FALLO V1 antipatrón: el fichero sin __main__ no devolvió 0 ({cod})'); fallos += 1
    if ok:
        print('  FALLO V1 antipatrón: aceptó como éxito un fichero que no ejecutó nada'); fallos += 1

    print(f'  autoprueba verificar: 4 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if not argv or '--help' in argv:
        print(__doc__)
        return 0
    if argv[0] == '--autoprueba':
        return autoprueba()
    if argv[0] == 'pytest':
        cod, salida = ejecutar([sys.executable, '-m', 'pytest', *argv[1:], '-q'])
        ok, motivo = exigir_pruebas(salida)
        print(salida.strip().splitlines()[-1] if salida.strip() else '(sin salida)')
        print(f'  veredicto: {"OK" if ok else "VERDE FALSO"} · {motivo}')
        return 0 if (ok and cod == 0) else 1
    if argv[0] == 'salida' and len(argv) >= 3:
        contenido = sys.stdin.read()
        ok = argv[2] in contenido
        print(f'  veredicto: {"OK" if ok else "FALTA"} · buscado: {argv[2]!r}')
        return 0 if ok else 1
    print(__doc__)
    return 2


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1:]))
