#!/usr/bin/env python3
"""inventario_entorno.py · el inventario del entorno se genera, nunca se recuerda.

Qué hace : sondea los comandos y paquetes Python disponibles AHORA y escribe
           INVENTARIO-ENTORNO.md con fecha, ruta y versión de cada uno.
Por qué  : la información «de memoria» envejece y se vuelve falsa; la generada
           en el momento no. Para actualizarla: volver a ejecutar este programa.
Qué no hace: no instala nada y no opina; solo mide lo que hay.
Uso: python3 inventario_entorno.py [--autoprueba]
"""
import argparse
import datetime
import importlib.metadata
import pathlib
import shutil
import subprocess
import sys

SALIDA = pathlib.Path(__file__).resolve().parent / "INVENTARIO-ENTORNO.md"

COMANDOS = {
    "python": ["python", "--version"], "pip": ["pip", "--version"],
    "git": ["git", "--version"], "gh": ["gh", "--version"], "curl": ["curl", "--version"],
    "unzip": ["unzip", "-v"], "java": ["java", "--version"], "javac": ["javac", "--version"],
    "adb": ["adb", "--version"], "aapt2": ["aapt2", "version"], "sqlite3": ["sqlite3", "--version"],
    "jq": ["jq", "--version"], "fd": ["fd", "--version"], "rg": ["rg", "--version"],
    "ffmpeg": ["ffmpeg", "-version"], "yt-dlp": ["yt-dlp", "--version"],
    "codex": ["codex", "--version"], "opencode": ["opencode", "--version"],
    "rustc": ["rustc", "--version"], "cargo": ["cargo", "--version"],
    "shellcheck": ["shellcheck", "--version"], "flake8": ["flake8", "--version"],
    "pytest": ["pytest", "--version"], "node": ["node", "--version"], "npm": ["npm", "--version"],
}
PAQUETES = ["jsonschema", "mcp", "pytest", "tzdata", "numpy", "scipy", "pillow", "cryptography",
            "bcrypt", "yt-dlp", "yt_dlp"]


def version(cmd):
    """(ruta, primera línea de versión) o (None, None) si no existe."""
    ruta = shutil.which(cmd)
    if not ruta:
        return None, None
    args = COMANDOS[cmd]
    try:
        r = subprocess.run(args, capture_output=True, text=True, timeout=20, check=False)
        texto = (r.stdout or r.stderr).strip().splitlines()
        return ruta, (texto[0] if texto else "?")
    except Exception as e:  # noqa: BLE001
        return ruta, f"error {type(e).__name__}"


def paquete(nombre):
    try:
        return importlib.metadata.version(nombre)
    except importlib.metadata.PackageNotFoundError:
        return None


def generar() -> str:
    hoy = datetime.date.today().isoformat()
    filas = []
    for cmd in COMANDOS:
        ruta, ver = version(cmd)
        filas.append((cmd, "✓" if ruta else "✗", (ruta or "no instalado")[:52], (ver or "·")[:60]))
    lineas = [
        f"# Inventario del entorno · generado el {hoy}",
        "",
        "> Generado por `herramientas/inventario_entorno.py`. **No editar a mano**: se regenera.",
        "",
        "## Comandos",
        "",
        "| comando | hay | ruta | versión |",
        "|---|---|---|---|",
    ]
    lineas += [f"| {c} | {e} | `{r}` | {v} |" for c, e, r, v in filas]
    lineas += ["", "## Paquetes de Python", "", "| paquete | versión |", "|---|---|"]
    for p in PAQUETES:
        v = paquete(p)
        lineas.append(f"| {p} | {v or 'no instalado'} |")
    faltan = [c for c, e, _, _ in filas if e == "✗"]
    lineas += ["", f"**Resumen:** {len(filas) - len(faltan)} de {len(filas)} comandos presentes"
                   + (f" · faltan: {', '.join(faltan)}" if faltan else " · ninguno falta"), ""]
    return "\n".join(lineas)


def autoprueba() -> int:
    """La prueba que muerde: si el clasificador de versiones se rompiera, esto falla."""
    ruta, _ = version("python")
    assert ruta, "python debe existir en este entorno"
    ruta_no, ver_no = version("comando_que_no_existe_xyz")
    assert ruta_no is None and ver_no is None, "un comando inexistente debe dar None, no una versión inventada"
    ok = paquete("jsonschema") is not None
    texto = generar()
    assert "| python | ✓ |" in texto and "# Inventario del entorno" in texto
    assert "comando_que_no_existe_xyz" not in texto
    print(f"autoprueba inventario: 4/4 · jsonschema instalado: {ok}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--autoprueba", action="store_true")
    a = ap.parse_args()
    if a.autoprueba:
        return autoprueba()
    SALIDA.write_text(generar(), encoding="utf-8")
    print(f"inventario escrito en {SALIDA}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
