#!/usr/bin/env python3
"""MAESTRO DE HABILIDADES · ninguna herramienta sin prueba, ninguna regla sin dueño.

Nace de dos fallos propios:
  · `test_guard.py` decía «OK» sin ejecutar nada: una herramienta sin autoprueba miente.
  · HABILIDADES-NUEVAS.md declaraba 8 habilidades y solo una tenía código que las hiciera cumplir.
    Una regla que solo vive en un documento no se aplica sola: se olvida.

Este maestro obliga a que cada habilidad esté en uno de tres estados, y lo demuestra ejecutando:
  MEDIDA   hay script y su --autoprueba pasa            (la mejor)
  DECLARADA hay script pero sin autoprueba              (avisada, no bloquea)
  PAPEL    solo está escrita en el documento            (deuda visible)

Uso:
    python3 habilidades.py               # inventario + ejecuta todas las autopruebas
    python3 habilidades.py --json        # inventario en JSON
    python3 habilidades.py --autoprueba  # se prueba a sí mismo
"""
from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

KIT = Path('/home/user/habilidades/kit')
DOC = Path('/home/user/espacio-unico/proyectos/equipo/HABILIDADES-NUEVAS.md')

# Mapa: habilidad -> script que la hace cumplir. Si no hay script, es PAPEL.
MAPA = {
    'H-N01 taller en /var/tmp': 'escanear.py',
    'H-N02 tres lecturas antes de decir «sincronizado»': 'espejar.py',
    'H-N05 no hay push sin comprobación por API': 'espejar.py',
    'H-N06 el criterio es «las capturas son distintas»': None,
    'H-N07 ningún verde falso': 'verificar.py',
    'H-N08 escanear antes de empezar': 'escanear.py',
    'H-N09 el SDK nunca dentro de /home/user': 'escanear.py',
    'H-N10 herramienta repetida = script en el kit': 'habilidades.py',
    'H-N11 toda herramienta responde a --autoprueba': 'gh.py',
    'H-N12 toda cifra de un issue lleva su run': 'verificar_issues.py',
    'H-N13 el cierre no exige token para lo comprobable': 'cierre.py',
}


def scripts() -> dict[str, Path]:
    return {p.stem: p for p in KIT.glob('*.py') if p.stem not in {'tokens', '__init__'}}


def tiene_autoprueba(ruta: Path) -> bool:
    try:
        return '--autoprueba' in ruta.read_text(errors='ignore')
    except OSError:
        return False


def ejecutar_autoprueba(ruta: Path) -> tuple[bool, str]:
    r = subprocess.run([sys.executable, str(ruta), '--autoprueba'],
                       capture_output=True, text=True, timeout=120,
                       cwd=str(KIT))
    salida = (r.stdout + r.stderr).strip().splitlines()
    ultima = salida[-1] if salida else '(sin salida)'
    return r.returncode == 0, ultima


def inventario(ejecutar: bool = True) -> list[dict]:
    dispo = scripts()
    filas = []
    for habilidad, script in MAPA.items():
        if script is None:
            filas.append({'habilidad': habilidad, 'estado': 'PAPEL', 'detalle': 'sin script'})
            continue
        ruta = dispo.get(script.replace('.py', ''))
        if ruta is None:
            filas.append({'habilidad': habilidad, 'estado': 'PAPEL', 'detalle': f'falta {script}'})
            continue
        if not tiene_autoprueba(ruta):
            filas.append({'habilidad': habilidad, 'estado': 'DECLARADA',
                          'detalle': f'{script} sin autoprueba'})
            continue
        if ejecutar:
            ok, detalle = ejecutar_autoprueba(ruta)
            filas.append({'habilidad': habilidad, 'estado': 'MEDIDA' if ok else 'ROTA',
                          'detalle': detalle})
        else:
            filas.append({'habilidad': habilidad, 'estado': 'MEDIDA', 'detalle': 'no ejecutada'})
    return filas


def imprimir(filas: list[dict]) -> int:
    conteo: dict[str, int] = {}
    print('=== INVENTARIO DE HABILIDADES')
    for f in filas:
        conteo[f['estado']] = conteo.get(f['estado'], 0) + 1
        marca = {'MEDIDA': 'OK  ', 'DECLARADA': 'AVISO', 'PAPEL': 'PAPEL', 'ROTA': 'ROTA '}[f['estado']]
        print(f'  [{marca}] {f["habilidad"][:52]:<52} {f["detalle"][:46]}')
    total = len(filas)
    print(f'\n  {total} habilidades · ' + ' · '.join(f'{k} {v}' for k, v in sorted(conteo.items())))
    return 1 if conteo.get('ROTA') or conteo.get('PAPEL') else 0


def autoprueba() -> int:
    fallos = 0
    # 1. el inventario se construye y no está vacío
    filas = inventario(ejecutar=False)
    if not filas:
        print('  FALLO: inventario vacío'); fallos += 1
    # 2. detecta correctamente un script que sí tiene autoprueba
    if not tiene_autoprueba(KIT / 'escanear.py'):
        print('  FALLO: no ve la autoprueba de escanear.py'); fallos += 1
    # 3. detecta una habilidad en papel
    if not any(f['estado'] == 'PAPEL' for f in filas):
        print('  FALLO: no marca ninguna habilidad como PAPEL (H-N06 debería serlo)'); fallos += 1
    # 4. las claves del mapa son coherentes
    if set(MAPA) != set(f['habilidad'] for f in filas):
        print('  FALLO: el mapa y el inventario no coinciden'); fallos += 1
    print(f'  autoprueba habilidades: 4 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if '--help' in argv or '-h' in argv:
        print(__doc__)
        return 0
    if '--autoprueba' in argv:
        return autoprueba()
    filas = inventario(ejecutar='--rapido' not in argv)
    if '--json' in argv:
        print(json.dumps(filas, indent=2, ensure_ascii=False))
        return 0
    return imprimir(filas)


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1:]))
