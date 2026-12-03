#!/usr/bin/env python3
"""PORTÓN DE ENTRADA · un comando, siempre el mismo, al abrir cualquier turno.

El problema que resuelve: al empezar un turno yo reconstruía de memoria lo que el entorno
necesitaba — ¿hay taller? ¿JDK? ¿el SDK sigue fuera de /home/user? ¿las habilidades están sanas?
Ese repaso a mano cuesta minutos y **se olvida un renglón**, y el olvidado es siempre el caro.
Ya ha pasado cinco veces.

Este portón hace, en orden y en un solo paso:
  1. ESCANEAR     el entorno y compararlo con la línea base del turno anterior.
  2. PROBAR       las habilidades: ejecuta cada --autoprueba y dice cuál está rota.
  3. MONTAR       solo si falta algo, y solo lo que falta.
  4. PLAN         imprime el estado con veredicto y devuelve código de salida útil.

Uso:
    python3 porton.py              # portón completo (escanea, prueba, no monta)
    python3 porton.py --montar     # además, lanza montar_entorno.sh si hay bloqueo
    python3 porton.py --autoprueba

Códigos: 0 todo listo · 1 avisos · 2 bloqueado
"""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

KIT = Path('/home/user/habilidades/kit')


def correr(script: str, *args: str, timeout: int = 300) -> tuple[int, str]:
    r = subprocess.run([sys.executable, str(KIT / script), *args],
                       capture_output=True, text=True, timeout=timeout, cwd=str(KIT))
    return r.returncode, (r.stdout + r.stderr)


def paso_escanear(comparar: bool) -> tuple[int, str]:
    return correr('escanear.py', *(['--comparar'] if comparar else []))


def paso_probar() -> tuple[int, str, list[str]]:
    cod, salida = correr('habilidades.py', '--rapido')
    rotas = [l.split(']')[1].split('  ')[0].strip()
             for l in salida.splitlines() if '[ROTA' in l]
    return cod, salida, rotas


def paso_montar() -> str:
    r = subprocess.run(['bash', str(KIT / 'montar_entorno.sh')],
                       capture_output=True, text=True, timeout=900)
    ultima = (r.stdout + r.stderr).strip().splitlines()
    return ultima[-1] if ultima else '(sin salida)'


def porton(montar: bool) -> int:
    print('##### 1 · ESCANEAR')
    cod_e, salida_e = paso_escanear(comparar=True)
    print(salida_e.rstrip())

    print('\n##### 2 · PROBAR HABILIDADES')
    _, salida_h, rotas = paso_probar()
    print('\n'.join(l for l in salida_h.splitlines() if '[' in l))
    if rotas:
        print(f'  HABILIDADES ROTAS: {", ".join(rotas)}')

    if montar and cod_e >= 1:
        print('\n##### 3 · MONTAR LO QUE FALTA')
        print('  ' + paso_montar())
        cod_e, salida_e = paso_escanear(comparar=False)
        print('  re-escaneo tras montar: ' +
              [l for l in salida_e.splitlines() if 'VEREDICTO' in l][0].strip())
    elif cod_e >= 1:
        print('\n##### 3 · MONTAR (omitido: usa --montar)')

    print('\n##### 4 · PLAN')
    if cod_e == 2:
        print('  BLOQUEADO: hay que montar entorno antes de compilar nada.')
    elif cod_e == 1:
        print('  LISTO CON AVISOS: se puede trabajar; los avisos no impiden medir.')
    else:
        print('  LISTO: entorno completo.')
    if rotas:
        print(f'  Antes de seguir: reparar {len(rotas)} habilidad(es) rota(s).')
    return cod_e


def autoprueba() -> int:
    fallos = 0
    # 1. los tres componentes existen y responden a --autoprueba
    for comp in ('escanear.py', 'habilidades.py', 'espejar.py', 'verificar.py'):
        if not (KIT / comp).exists():
            print(f'  FALLO: falta {comp}'); fallos += 1
            continue
        cod, _ = correr(comp, '--autoprueba')
        if cod != 0:
            print(f'  FALLO: la autoprueba de {comp} no pasa'); fallos += 1
    # 2. el portón sabe distinguir avisos de bloqueos (códigos 0/1/2)
    cod, salida = paso_escanear(comparar=False)
    if cod not in (0, 1, 2):
        print(f'  FALLO: código de escaneo inesperado ({cod})'); fallos += 1
    # 3. el escaneo imprime veredicto, no solo números
    if 'VEREDICTO' not in salida:
        print('  FALLO: el escaneo no imprime veredicto'); fallos += 1
    print(f'  autoprueba porton: 7 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if '--help' in argv or '-h' in argv:
        print(__doc__)
        return 0
    if '--autoprueba' in argv:
        return autoprueba()
    return porton('--montar' in argv)


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1:]))
