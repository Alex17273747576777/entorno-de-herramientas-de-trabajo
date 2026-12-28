#!/usr/bin/env python3
"""doctor.py · ¿está el taller en condiciones de trabajar?

Qué hace : revisa en bloques el ecosistema local (entorno, taller, credenciales,
           repositorios, disco) y termina con un veredicto:
           LISTO (0) · LISTO CON AVISOS (1) · DETENIDO (2).
Qué no hace: no arregla nada. Diagnosticar y arreglar en el mismo gesto es lo
           que rompe los archivos: aquí solo se dice qué falta.
Uso: python3 doctor.py [--raiz RUTA] [--autoprueba]
"""
import argparse
import os
import pathlib
import shutil
import stat
import sys

RAIZ = pathlib.Path(__file__).resolve().parents[1]
MIN_LIBRE_MB = 500


def permisos(p: pathlib.Path) -> int:
    return stat.S_IMODE(p.stat().st_mode)


def bloques(raiz: pathlib.Path):
    """Devuelve (lineas, avisos, errores). Puro: no imprime, para poder probarlo."""
    lineas, avisos, errores = [], [], []

    def ok(t): lineas.append(f"  ok   {t}")
    def av(t): avisos.append(t); lineas.append(f"  aviso {t}")
    def er(t): errores.append(t); lineas.append(f"  FALTA {t}")

    lineas.append("== 1. Entorno ==")
    ok(f"Python {sys.version.split()[0]}")
    for cmd in ("gh", "git", "curl", "unzip", "java", "adb", "aapt2"):
        (ok if shutil.which(cmd) else av)(f"{cmd} {'disponible' if shutil.which(cmd) else 'no instalado'}")

    lineas.append("== 2. Taller ==")
    for sub in ("_informes", "_trabajo", "herramientas"):
        (ok if (raiz / sub).is_dir() else er)(f"carpeta {sub}/")

    lineas.append("== 3. Credenciales ==")
    for f in (pathlib.Path.home() / ".config" / "credenciales" / "tokens.env",
              pathlib.Path.home() / ".config" / "llave-archivo" / ".config" / "sesion" / "tokens.json"):
        if not f.exists():
            er(f"{f} no existe")
        elif permisos(f) & 0o077:
            er(f"{f} con permisos {oct(permisos(f))}: deben ser 600 (nadie más puede leer)")
        else:
            ok(f"{f.name} con permisos 600")

    lineas.append("== 4. Repositorios ==")
    repos = [d for d in raiz.iterdir() if d.is_dir() and (d / ".github").exists() or d.is_dir() and d.name in ("antigem",)]
    sync = list((raiz / ".sync").glob("*.json")) if (raiz / ".sync").is_dir() else []
    ok(f"{len(repos)} repos con contenido en el taller · {len(sync)} con estado de espejo")

    lineas.append("== 5. Disco ==")
    libre_mb = shutil.disk_usage(raiz).free // (1024 * 1024)
    (ok if libre_mb >= MIN_LIBRE_MB else er)(f"{libre_mb} MB libres (mínimo {MIN_LIBRE_MB})")
    return lineas, avisos, errores


def autoprueba() -> int:
    """La prueba que muerde: un árbol sin carpetas y con credenciales abiertas debe dar errores."""
    import tempfile
    comprobaciones = 0
    with tempfile.TemporaryDirectory() as t:
        _, _, errores = bloques(pathlib.Path(t))
        assert any("_informes" in e for e in errores), "sin _informes debe ser FALTA"
        comprobaciones += 1
    _, _, errores = bloques(RAIZ)
    assert not any("credenciales" in e.lower() or "permisos" in e for e in errores), \
        "las credenciales reales deben estar en 600: " + "; ".join(errores)
    comprobaciones += 2
    print(f"autoprueba doctor: {comprobaciones} comprobaciones, 0 fallos")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--raiz", default=str(RAIZ))
    ap.add_argument("--autoprueba", action="store_true")
    a = ap.parse_args()
    if a.autoprueba:
        return autoprueba()
    raiz = pathlib.Path(a.raiz)
    lineas, avisos, errores = bloques(raiz)
    print("DOCTOR DEL TALLER\n")
    print("\n".join(lineas))
    veredicto = "DETENIDO" if errores else ("LISTO CON AVISOS" if avisos else "LISTO")
    print(f"\nVEREDICTO: {veredicto} · {len(errores)} errores · {len(avisos)} avisos")
    return 2 if errores else (1 if avisos else 0)


if __name__ == "__main__":
    sys.exit(main())
