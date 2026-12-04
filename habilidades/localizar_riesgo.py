#!/usr/bin/env python3
"""localizar_riesgo.py — señala los puntos calientes CON línea, para poder reproducirlos.

No juzga: enseña dónde está y qué comando abre el fichero en esa línea.
Uso: python3 localizar_riesgo.py <repo> [--todas]
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

PATRONES = {
    'GlobalScope.launch': r'\bGlobalScope\.launch\b',
    'runBlocking': r'\brunBlocking\s*[({]',
    'memoryCachePolicy(DISABLED)': r'memoryCachePolicy\(CachePolicy\.DISABLED\)',
    'Thread.sleep': r'\bThread\.sleep\s*\(',
    'printStackTrace': r'\bprintStackTrace\(\)',
    'TODO(': r'(?<!["\w])TODO\(',
    'System.currentTimeMillis': r'\bSystem\.currentTimeMillis\(\)',
}

# ruido conocido: no son defectos
EXCLUIR = ('ReaderPageImageView.kt',)


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    raiz = Path(sys.argv[1]).resolve()
    todas = '--todas' in sys.argv
    total = 0
    for nombre, patron in PATRONES.items():
        regex = re.compile(patron)
        hits = []
        for f in sorted(raiz.rglob('*.kt')):
            if 'build' in f.parts or '.git' in f.parts:
                continue
            if any(x in f.name for x in EXCLUIR):
                continue
            try:
                for i, linea in enumerate(f.read_text(errors='ignore').splitlines(), 1):
                    if regex.search(linea):
                        hits.append((f.relative_to(raiz), i, linea.strip()[:110]))
            except OSError:
                continue
        if not hits:
            continue
        print(f'\n### {nombre} — {len(hits)} uso(s)')
        total += len(hits)
        for rel, i, txt in (hits if todas else hits[:8]):
            print(f'  {rel}:{i}')
            print(f'    {txt}')
        if not todas and len(hits) > 8:
            print(f'  … y {len(hits)-8} más (--todas)')
    print(f'\nTOTAL marcas: {total}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
