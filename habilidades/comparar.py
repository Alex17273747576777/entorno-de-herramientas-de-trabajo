#!/usr/bin/env python3
"""COMPARACIÓN PARALELA · una base (Komikku) contra uno o varios forks.

Corregido respecto de la primera versión: `\\bGlobalScope\\b` capturaba también los comentarios
(«…memory leaks when GlobalScope is used») y daba 13 donde hay 6, además de falsear la atribución.
Ahora cuenta USOS (`GlobalScope.launch`), que es lo que produce el fallo.

Uso:
    python3 comparar.py <base> <fork> [<fork2> ...]
    python3 comparar.py --autoprueba
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

MARCAS = {
    'memoryCachePolicy(DISABLED)': r'memoryCachePolicy\(CachePolicy\.DISABLED\)',
    'runBlocking(': r'\brunBlocking\s*[({]',
    'GlobalScope.launch': r'\bGlobalScope\.launch\b',
    'TODO(': r'(?<!["\w])TODO\(',
    'FIXME': r'\bFIXME\b',
    'println(': r'\bprintln\(',
    'printStackTrace': r'printStackTrace',
    'Thread.sleep(': r'\bThread\.sleep\s*\(',
}

SUBSISTEMAS = ['anime', 'novel', 'player', 'translation', 'ocr', 'torrent']


def recorrer(raiz: Path):
    kt = lineas = 0
    conteo = {k: 0 for k in MARCAS}
    tests: dict[str, int] = {}
    subs = {k: 0 for k in SUBSISTEMAS}
    for f in raiz.rglob('*.kt'):
        partes = f.parts
        if 'build' in partes or '.git' in partes:
            continue
        kt += 1
        try:
            texto = f.read_text(errors='ignore')
        except OSError:
            continue
        lineas += texto.count('\n')
        for nombre, patron in MARCAS.items():
            conteo[nombre] += len(re.findall(patron, texto))
        if 'src' in partes and 'test' in partes:
            modulo = f.relative_to(raiz).parts[0]
            tests[modulo] = tests.get(modulo, 0) + 1
        bajo = str(f).lower()
        for nombre in SUBSISTEMAS:
            if nombre in bajo:
                subs[nombre] += 1
    return kt, lineas, conteo, tests, subs


def compile_sdk(raiz: Path) -> str:
    """Komikku lo pone en gradle/(mihon|libs).versions.toml; otros forks en buildSrc/AndroidConfig.kt."""
    for toml in (raiz / 'gradle').glob('*.versions.toml'):
        m = re.search(r'android-sdk-compile\s*=\s*"([^"]+)"', toml.read_text(errors='ignore'))
        if m:
            return m.group(1)
    for f in raiz.rglob('AndroidConfig.kt'):
        if 'build' in f.parts:
            continue
        m = re.search(r'COMPILE_SDK\s*=\s*(\S+)', f.read_text(errors='ignore'))
        if m:
            return m.group(1).rstrip(';')
    return '?'


def comparar(base: Path, forks: list[Path]) -> int:
    datos = [recorrer(base)] + [recorrer(f) for f in forks]
    nombres = ['base'] + [f.name for f in forks]

    ancho = max(10, *[len(n) for n in nombres]) + 2
    cab = f'{"":<28}' + ''.join(f'{n:>{ancho}}' for n in nombres)
    print(cab)
    print(f'{"ficheros .kt":<28}' + ''.join(f'{d[0]:>{ancho}}' for d in datos))
    print(f'{"líneas":<28}' + ''.join(f'{d[1]:>{ancho}}' for d in datos))
    print(f'{"compileSdk":<28}' + ''.join(f'{compile_sdk(p):>{ancho}}' for p in [base, *forks]))
    print()
    riesgos: dict[str, list[int]] = {}
    for m in MARCAS:
        fila = [d[2][m] for d in datos]
        difs = [f - fila[0] for f in fila[1:]]
        marca = '  <--' if any(d > 0 for d in difs) else ''
        print(f'{m:<28}' + ''.join(f'{v:>{ancho}}' for v in fila) + marca)
        riesgos[m] = fila
    print()
    print('subsistemas (ficheros cuyo nombre los menciona):')
    for s in SUBSISTEMAS:
        fila = [d[4][s] for d in datos]
        print(f'  {s:<12}' + ''.join(f'{v:>{ancho}}' for v in fila))
    print()
    print(f'  {"módulo":<16}' + ''.join(f'{n:>{ancho}}' for n in nombres))
    modulos = sorted({m for d in datos for m in d[3]})
    for m in modulos:
        print(f'  {m:<16}' + ''.join(f'{d[3].get(m, 0):>{ancho}}' for d in datos))
    print(f'  {"TOTAL tests":<16}' + ''.join(f'{sum(d[3].values()):>{ancho}}' for d in datos))

    peores = [m for m, f in riesgos.items() if any(v > f[0] for v in f[1:])]
    if peores:
        print(f'\n  ATENCIÓN: algún fork tiene MÁS marcas de riesgo que la base en: {", ".join(peores)}')
    return 1 if peores else 0


def autoprueba() -> int:
    import tempfile
    fallos = 0
    with tempfile.TemporaryDirectory() as tmp:
        a = Path(tmp) / 'base'
        b = Path(tmp) / 'fork'
        (a / 'app/src/main').mkdir(parents=True)
        (b / 'app/src/main').mkdir(parents=True)
        (a / 'app/src/main/A.kt').write_text('fun a() { println("x") }\n')
        # el comentario NO debe contarse como uso de GlobalScope
        (b / 'app/src/main/B.kt').write_text(
            '/** cuidado: memory leaks when GlobalScope is used */\n'
            'fun b() { println("y") }\nfun c() { GlobalScope.launch { } }\n')
        (a / 'gradle').mkdir()
        (a / 'gradle/mihon.versions.toml').write_text('android-sdk-compile = "36"')
        (b / 'app/AndroidConfig.kt').write_text('const val COMPILE_SDK = 37')
        _, _, ca, _, _ = recorrer(a)
        _, _, cb, _, _ = recorrer(b)
        if cb['GlobalScope.launch'] != 1:
            print(f'  FALLO: GlobalScope mal contado ({cb["GlobalScope.launch"]}, esperado 1)'); fallos += 1
        if compile_sdk(a) != '36' or compile_sdk(b) != '37':
            print(f'  FALLO: compileSdk ({compile_sdk(a)}, {compile_sdk(b)})'); fallos += 1
        if comparar(a, [b]) != 1:
            print('  FALLO: no marca el riesgo'); fallos += 1
    print(f'\n  autoprueba comparar: 3 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


if __name__ == '__main__':
    if '--autoprueba' in sys.argv:
        raise SystemExit(autoprueba())
    if len(sys.argv) < 3:
        print(__doc__)
        raise SystemExit(2)
    raise SystemExit(comparar(Path(sys.argv[1]), [Path(p) for p in sys.argv[2:]]))
