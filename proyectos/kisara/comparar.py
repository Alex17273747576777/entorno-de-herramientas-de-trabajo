#!/usr/bin/env python3
"""COMPARACIÓN PARALELA · Komikku (upstream) contra Kisara (fork).

No compara ficheros completos: compara las MARCAS que delatan inestabilidad, para poder decir
«Kisara diverge aquí y esto es lo que se rompe» en vez de «son distintos», que no sirve de nada.

Las marcas salen de lo ya medido en Kisara, ShinKu y Nox:
  · memoria: memoryCachePolicy(DISABLED), runBlocking, GlobalScope
  · tamaño: el monolito :app
  · tests: ficheros por módulo
  · compilación: compileSdk entero y su valor
  · firmas de subsistemas que Kisara añadió (anime, novel, player, translation)

Uso:
    python3 comparar.py <ruta_komikku> <ruta_kisara>
    python3 comparar.py --autoprueba
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

MARCAS = {
    'memoryCachePolicy(DISABLED)': r'memoryCachePolicy\(CachePolicy\.DISABLED\)',
    'runBlocking(': r'\brunBlocking\s*[({]',
    # sólo USOS: `GlobalScope.launch`. Contar el identificador a secas metía las líneas de
    # comentario de CoroutinesExtensions.kt («...memory leaks when GlobalScope is used») y daba
    # 13 donde hay 4, y encima hacía parecer que Kisara añadía sitios que ya estaban en Komikku.
    'GlobalScope.launch': r'\bGlobalScope\.launch\b',
    'TODO(': r'(?<!["\w])TODO\(',   # sin capturar los que van dentro de una cadena
    'FIXME': r'\bFIXME\b',
    'println(': r'\bprintln\(',
    'printStackTrace': r'printStackTrace',
}

# subsistemas que Kisara añadió respecto de Komikku
SUBSISTEMAS = {
    'anime': r'anime',
    'novel': r'novel',
    'player': r'player',
    'translation': r'translation',
    'ocr': r'ocr',
}


def recorrer(raiz: Path):
    """Devuelve (ficheros .kt, líneas totales, conteo por marca, ficheros de test por módulo)."""
    kt = 0
    lineas = 0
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
        if 'src/test' in str(f) or 'src' in partes and 'test' in partes:
            modulo = f.relative_to(raiz).parts[0]
            tests[modulo] = tests.get(modulo, 0) + 1
        for nombre, patron in SUBSISTEMAS.items():
            if re.search(patron, str(f).lower()):
                subs[nombre] += 1
    return kt, lineas, conteo, tests, subs


def compile_sdk(raiz: Path) -> str:
    """Komikku lo pone en gradle/mihon.versions.toml; Kisara en buildSrc/AndroidConfig.kt.
    Buscar sólo en uno de los dos sitios daba «?» y eso se lee como «no lo declara», que es falso."""
    toml = raiz / 'gradle' / 'mihon.versions.toml'
    if toml.exists():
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


def comparar(a: Path, b: Path) -> int:
    ka, la, ca, ta, sa = recorrer(a)
    kb, lb, cb, tb, sb = recorrer(b)
    print(f'{"":<28} {"Komikku":>10} {"Kisara":>10}   diferencia')
    print(f'{"ficheros .kt":<28} {ka:>10} {kb:>10}   {kb-ka:+}')
    print(f'{"líneas":<28} {la:>10} {lb:>10}   {lb-la:+}')
    print(f'{"compileSdk":<28} {compile_sdk(a):>10} {compile_sdk(b):>10}')
    print()
    for k in MARCAS:
        dif = cb[k] - ca[k]
        marca = '  <-- más' if dif > 0 else ''
        print(f'{k:<28} {ca[k]:>10} {cb[k]:>10}   {dif:+}{marca}')
    print()
    print('subsistemas (ficheros cuyo nombre los menciona):')
    for k in SUBSISTEMAS:
        print(f'  {k:<12} {sa[k]:>6} {sb[k]:>8}   {sb[k]-sa[k]:+}')
    print()
    print('tests por módulo:')
    modulos = sorted(set(ta) | set(tb))
    for m in modulos:
        print(f'  {m:<16} {ta.get(m,0):>6} {tb.get(m,0):>8}')
    print(f'  {"TOTAL":<16} {sum(ta.values()):>6} {sum(tb.values()):>8}')

    # Veredicto: lo que de verdad importa no es el volumen, son las marcas de riesgo.
    riesgo = [k for k in MARCAS if cb[k] > ca[k]]
    if riesgo:
        print(f'\n  ATENCIÓN: Kisara tiene MÁS marcas de riesgo que Komikku en: {", ".join(riesgo)}')
    return 1 if riesgo else 0


def autoprueba() -> int:
    import tempfile
    fallos = 0
    with tempfile.TemporaryDirectory() as tmp:
        a = Path(tmp) / 'base'
        b = Path(tmp) / 'fork'
        (a / 'app/src/main').mkdir(parents=True)
        (b / 'app/src/main').mkdir(parents=True)
        (a / 'app/src/main/A.kt').write_text('fun a() { println("x") }\n')
        (b / 'app/src/main/B.kt').write_text(
            'fun b() { println("y") }\nfun c() { println("z") }\nfun d() { runBlocking { } }\n')
        (a / 'app/AndroidConfig.kt').write_text('const val COMPILE_SDK = 36')
        (b / 'app/AndroidConfig.kt').write_text('const val COMPILE_SDK = 36')
        ka, *_ = recorrer(a)
        kb, *_ = recorrer(b)
        # son 2 .kt por árbol: A.kt/B.kt y el AndroidConfig.kt que se crea abajo
        if (ka, kb) != (2, 2):
            print(f'  FALLO: cuenta mal los ficheros ({ka}, {kb})'); fallos += 1
        _, _, ca, _, _ = recorrer(a)
        _, _, cb, _, _ = recorrer(b)
        if ca['println('] != 1 or cb['println('] != 2:
            print(f'  FALLO: cuenta mal println ({ca["println("]}, {cb["println("]})'); fallos += 1
        if cb['runBlocking('] != 1:
            print('  FALLO: no detecta runBlocking'); fallos += 1
        cod = comparar(a, b)
        if cod != 1:
            print('  FALLO: no marca el riesgo cuando el fork tiene más marcas'); fallos += 1
        if compile_sdk(a) != '36':
            print(f'  FALLO: no lee compileSdk ({compile_sdk(a)})'); fallos += 1
    print(f'\n  autoprueba comparar: 5 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


if __name__ == '__main__':
    if '--autoprueba' in sys.argv:
        raise SystemExit(autoprueba())
    if len(sys.argv) < 3:
        print(__doc__)
        raise SystemExit(2)
    raise SystemExit(comparar(Path(sys.argv[1]), Path(sys.argv[2])))
