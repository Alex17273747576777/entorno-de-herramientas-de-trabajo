#!/usr/bin/env python3
"""Localiza y clasifica las marcas de riesgo de Kisara, para poder arreglarlas una a una.

Contar no sirve: 13 `GlobalScope` no son 13 problemas iguales. Este script dice, de cada sitio,
si está en el hilo principal, si es de arranque, si es de test, o si es intencionado.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

RAIZ = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('/var/tmp/taller/kisara')

PATRONES = {
    'GlobalScope': re.compile(r'\bGlobalScope\b'),
    'runBlocking': re.compile(r'\brunBlocking\s*[({]'),
    'cacheDisabled': re.compile(r'memoryCachePolicy\(CachePolicy\.DISABLED\)'),
}

INTENCIONADOS = {'ReaderPageImageView.kt'}   # reintento con BufferedSource, medido


def contexto(linea: str) -> str:
    if 'fun main' in linea or 'LaunchedEffect' in linea or 'onClick' in linea:
        return 'ui/interactivo'
    if 'init' in linea or 'initialize' in linea or 'onCreate' in linea:
        return 'arranque'
    if 'ViewModel' in linea or 'CoroutineScope' in linea:
        return 'modelo'
    return 'sin clasificar'


def main() -> int:
    filas = {k: [] for k in PATRONES}
    for f in (RAIZ / 'app/src/main').rglob('*.kt'):
        texto = f.read_text(errors='ignore').splitlines()
        for n, linea in enumerate(texto, 1):
            if linea.strip().startswith(('*', '//')):
                continue
            for nombre, patron in PATRONES.items():
                if patron.search(linea):
                    if nombre == 'cacheDisabled' and f.name in INTENCIONADOS:
                        continue
                    filas[nombre].append((f.relative_to(RAIZ), n, linea.strip()[:90],
                                          contexto(linea)))

    for nombre in PATRONES:
        print(f'\n=== {nombre} · {len(filas[nombre])} sitios (los intencionados excluidos)')
        por_contexto: dict[str, int] = {}
        for _, _, _, ctx in filas[nombre]:
            por_contexto[ctx] = por_contexto.get(ctx, 0) + 1
        for ctx, n in sorted(por_contexto.items(), key=lambda x: -x[1]):
            print(f'  {ctx:<16} {n}')
        for ruta, n, codigo, ctx in filas[nombre][:12]:
            print(f'    {str(ruta)[-58:]:<58}:{n:<5} [{ctx}] {codigo[:46]}')
        if len(filas[nombre]) > 12:
            print(f'    … y {len(filas[nombre])-12} más')

    # prioridad: lo que corre en UI o en el modelo es lo que produce ANR y fugas
    ui = [x for k in ('GlobalScope', 'runBlocking') for x in filas[k] if x[3] in ('ui/interactivo', 'modelo')]
    print(f'\n  PRIORIDAD: {len(ui)} sitios de GlobalScope/runBlocking en UI o modelo')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
