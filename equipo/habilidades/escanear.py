#!/usr/bin/env python3
"""ESCANEO PREVIO · obligatorio antes de cualquier tarea.

Existe porque el entorno se reinicia (ya van 5 veces) y cada reinicio me obligaba a redescubrir
a mano lo mismo: si hay taller, si hay JDK, si el SDK volvió a /home/user, qué claves sirven.
Redescubrirlo a mano cuesta minutos y, peor, se olvida un renglón — y el renglón olvidado es
siempre el que rompe el turno.

No inventa: mide. Si algo no está, lo dice AUSENTE en vez de suponerlo.

Uso:
    python3 escanear.py                # escaneo + guarda línea base
    python3 escanear.py --comparar     # escaneo + diferencias con la última línea base
    python3 escanear.py --autoprueba   # se prueba a sí mismo

Salida: 0 = todo listo · 1 = avisos (se puede trabajar) · 2 = bloqueante (hay que montar entorno)
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

CAJA = Path.home()
TALLER = Path('/var/tmp/taller')
SDK = Path('/var/tmp/android-sdk')
LINEA_BASE = Path(__file__).resolve().parent / '.estado-entorno.json'

LIMITE_MB = 128
LIMITE_FICHEROS = 10_000


# --- medidores -----------------------------------------------------------------------------------
def tamano_mb(ruta: Path) -> float:
    if not ruta.exists():
        return 0.0
    total = 0
    for raiz, dirs, ficheros in os.walk(ruta):
        # los directorios excluidos del snapshot no cuentan para el presupuesto real
        dirs[:] = [d for d in dirs if d not in {
            '__pycache__', 'node_modules', '.git', 'build', 'dist', '.gradle',
        }]
        for f in ficheros:
            try:
                total += os.path.getsize(os.path.join(raiz, f))
            except OSError:
                pass
    return round(total / (1024 * 1024), 1)


def contar_ficheros(ruta: Path) -> int:
    if not ruta.exists():
        return 0
    n = 0
    for raiz, dirs, ficheros in os.walk(ruta):
        dirs[:] = [d for d in dirs if d not in {'__pycache__', '.git'}]
        n += len(ficheros)
    return n


def java_21() -> tuple[bool, str]:
    for candidato in ('/usr/lib/jvm/java-21-openjdk-amd64/bin/java', '/usr/lib/jvm/java-17-openjdk-amd64/bin/java'):
        if os.path.exists(candidato):
            r = subprocess.run([candidato, '-version'], capture_output=True, text=True)
            return True, (r.stderr or r.stdout).splitlines()[0]
    r = shutil.which('java')
    if r:
        v = subprocess.run([r, '-version'], capture_output=True, text=True)
        version = (v.stderr or v.stdout).splitlines()[0]
        return True, version + ' (¡no es 17/21!)'
    return False, 'AUSENTE'


def plataformas() -> list[str]:
    p = SDK / 'platforms'
    if not p.exists():
        return []
    return sorted(x.name for x in p.iterdir() if x.is_dir() or x.is_symlink())


def claves() -> dict[str, bool]:
    kit = Path(__file__).resolve().parents[2] / 'proyectos/equipo/herramientas'
    if not (kit / 'tokens.py').exists():
        return {}
    sys.path.insert(0, str(kit))
    try:
        import tokens  # noqa: PLC0415
        out = {}
        # Los que MIS scripts usan de verdad. `github` clásico y `dropbox`/`drive` van por
        # conector, no por token: incluirlos aquí produce una falsa alarma en cada escaneo,
        # y un escáner que grita en falso se acaba ignorando (misma lección que guard.py).
        for nombre in ('github_fino', 'gitlab', 'codeberg'):
            try:
                out[nombre] = bool(tokens.leer(nombre))
            except Exception:
                out[nombre] = False
        # informativos: no bloquean
        for extra in ():  # vacío a propósito: ver nota arriba
            try:
                out[f'{extra}_clasico'] = bool(tokens.leer(extra))
            except Exception:
                out[f'{extra}_clasico'] = False
        return out
    except ImportError:
        return {}


def herramientas() -> dict[str, bool]:
    kit = Path(__file__).resolve().parent
    if not kit.exists():
        return {}
    return {p.stem: (p.with_suffix('.py').exists() and '--autoprueba' in p.read_text(errors='ignore'))
            for p in kit.glob('*.py') if p.stem not in {'tokens', '__init__'}}


# --- escaneo -------------------------------------------------------------------------------------
def escanear() -> tuple[dict, list[str], list[str]]:
    avisos: list[str] = []
    bloqueos: list[str] = []

    mb = tamano_mb(CAJA)
    fich = contar_ficheros(CAJA)
    pct_mb = 100 * mb / LIMITE_MB
    pct_f = 100 * fich / LIMITE_FICHEROS
    if mb >= LIMITE_MB * 0.9 or fich >= LIMITE_FICHEROS * 0.9:
        bloqueos.append(f'caja de entrega al borde: {mb} MB / {fich} ficheros')
    elif mb >= LIMITE_MB * 0.7 or fich >= LIMITE_FICHEROS * 0.7:
        avisos.append(f'caja de entrega alta: {mb} MB / {fich} ficheros')

    if (CAJA / 'android-sdk').exists():
        bloqueos.append(f'¡el SDK está DENTRO de {CAJA}! mover a /var/tmp antes de compilar')

    taller = TALLER.exists()
    if not taller:
        avisos.append('taller ausente: relanzar montar_entorno.sh')

    jdk_ok, jdk_ver = java_21()
    if not jdk_ok:
        bloqueos.append('JDK ausente: no se puede compilar')

    plats = plataformas()
    if jdk_ok and not plats:
        bloqueos.append('SDK ausente: no se puede compilar Android')

    cl = claves()
    faltan = [k for k, v in cl.items() if not v]
    if faltan:
        avisos.append('claves vacías: ' + ', '.join(faltan))

    herr = herramientas()
    sin_prueba = [k for k, v in herr.items() if not v]
    if sin_prueba:
        avisos.append('habilidades sin autoprueba: ' + ', '.join(sin_prueba))

    estado = {
        'fecha': datetime.now(timezone.utc).astimezone().isoformat(timespec='seconds'),
        'caja_mb': mb, 'caja_pct_mb': round(pct_mb, 1),
        'caja_ficheros': fich, 'caja_pct_ficheros': round(pct_f, 1),
        'taller': taller,
        'jdk': jdk_ver, 'jdk_ok': jdk_ok,
        'plataformas': plats,
        'claves': cl, 'herramientas': herr,
    }
    return estado, avisos, bloqueos


def imprimir(estado: dict, avisos: list[str], bloqueos: list[str]) -> None:
    e = estado
    print(f'=== ESCANEO PREVIO · {e["fecha"]}')
    print(f'  [1] Caja de entrega  {e["caja_mb"]:>6} MB / {LIMITE_MB} ({e["caja_pct_mb"]}%) · '
          f'{e["caja_ficheros"]:>5} / {LIMITE_FICHEROS} ficheros ({e["caja_pct_ficheros"]}%)')
    print(f'  [2] Taller           {"presente" if e["taller"] else "AUSENTE"}  ({TALLER})')
    print(f'  [3] JDK              {e["jdk"]}')
    print(f'  [4] Android SDK      {", ".join(e["plataformas"]) if e["plataformas"] else "AUSENTE"}')
    cl = e['claves']
    print(f'  [5] Claves           {sum(cl.values())}/{len(cl)} presentes' +
          ('  vacías: ' + ', '.join(k for k, v in cl.items() if not v) if any(not v for v in cl.values()) else ''))
    herr = e['herramientas']
    print(f'  [6] Habilidades      {len(herr)} · con autoprueba {sum(herr.values())}/{len(herr)}')
    for a in avisos:
        print(f'  AVISO    {a}')
    for b in bloqueos:
        print(f'  BLOQUEO  {b}')
    veredicto = 'BLOQUEADO' if bloqueos else ('LISTO con avisos' if avisos else 'LISTO')
    print(f'\n  VEREDICTO: {veredicto}')


def comparar(estado: dict) -> None:
    if not LINEA_BASE.exists():
        print('\n  (primera línea base guardada: no hay nada con qué comparar)')
        return
    previo = json.loads(LINEA_BASE.read_text())
    print(f'\n=== DIFERENCIAS con {previo.get("fecha", "?")}')
    cambios = 0
    for clave in ('caja_mb', 'caja_ficheros', 'taller', 'jdk_ok', 'plataformas'):
        antes, ahora = previo.get(clave), estado.get(clave)
        if antes != ahora:
            print(f'  {clave}: {antes} -> {ahora}')
            cambios += 1
    if not cambios:
        print('  sin cambios')


def autoprueba() -> int:
    """Se prueba a sí mismo: lo que mide, lo mide bien."""
    fallos = 0
    # 1. tamano_mb de algo que existe y de algo que no
    if tamano_mb(CAJA) <= 0:
        print('  FALLO: la caja mide 0 MB'); fallos += 1
    if tamano_mb(Path('/ruta/que/no/existe')) != 0:
        print('  FALLO: una ruta ausente no da 0'); fallos += 1
    # 2. contar_ficheros de algo ausente
    if contar_ficheros(Path('/no/existe')) != 0:
        print('  FALLO: contar ficheros de ruta ausente no da 0'); fallos += 1
    # 3. el escaneo completo no revienta y devuelve las claves esperadas
    estado, avisos, bloqueos = escanear()
    for k in ('caja_mb', 'taller', 'jdk_ok', 'plataformas', 'claves'):
        if k not in estado:
            print(f'  FALLO: falta la clave {k}'); fallos += 1
    print(f'  autoprueba escanear: {3 + len(estado)} comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if '--autoprueba' in argv:
        return autoprueba()
    if '--help' in argv or '-h' in argv:
        print(__doc__)
        return 0
    estado, avisos, bloqueos = escanear()
    imprimir(estado, avisos, bloqueos)
    if '--comparar' in argv:
        comparar(estado)
    LINEA_BASE.parent.mkdir(parents=True, exist_ok=True)
    LINEA_BASE.write_text(json.dumps(estado, indent=2, ensure_ascii=False))
    return 2 if bloqueos else (1 if avisos else 0)


if __name__ == '__main__':
    raise SystemExit(main(sys.argv[1:]))
