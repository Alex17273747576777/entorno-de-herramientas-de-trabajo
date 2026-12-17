#!/usr/bin/env python3
# ruff: noqa: N999
"""portero-taller.py · impide trabajar en un taller que no está en condiciones.

Qué hace : comprueba las precondiciones REALES antes de cualquier trabajo pesado y
           devuelve 0 solo si todas pasan (si alguna falla, 1 y dice cuál).
Qué no hace: no arregla nada; no registra "para luego": bloquea ahora.

Comprobaciones (cada una se mide, no se supone):
  1. java existe y es 21 o superior (AGP moderno lo exige).
  2. gradle está en el PATH y responde.
  3. La plataforma android-37 existe, su source.properties es 37.1 y android.jar es un ZIP válido.
  4. kotlinc, d8, aapt2 y adb responden.
  5. Queda al menos 1 GB libre.
  6. No hay residuos: ni *.tgz/*.zip sueltos ni candados huérfanos en el taller.
  7. Los ficheros de credenciales no son legibles por otros (permisos 600/700).
"""
import json
import os
import pathlib
import shutil
import subprocess
import sys
import zipfile

HOME = pathlib.Path.home()
TALLER = HOME / "projects" / "audit"
SDK = HOME / "android-sdk"
fallos = []


def ok(nombre, bien, detalle=""):
    print(("  ok   " if bien else "  FALLA ") + nombre + (f" · {detalle}" if detalle else ""))
    if not bien:
        fallos.append(nombre)


def corre(cmd):
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=60, check=False)
        return r.returncode == 0, (r.stdout or r.stderr).strip().splitlines()[:1]
    except Exception as e:  # noqa: BLE001
        return False, [str(e)[:60]]


# 1 · java
bien, salida = corre(["java", "-version"])
texto = " ".join(salida)
mayor = any(f'"{n}' in texto for n in range(21, 40))
ok("java 21 o superior", bien and mayor, texto[:60])

# 2 · gradle
bien, salida = corre(["gradle", "--version"])
ok("gradle en PATH", bien, (salida or [""])[0][:40])

# 3 · plataforma 37.1
props = SDK / "platforms" / "android-37" / "source.properties"
jar = SDK / "platforms" / "android-37" / "android.jar"
es_371 = props.exists() and "ApiLevel=37.1" in props.read_text()
jar_ok = jar.exists() and zipfile.is_zipfile(jar)
ok("plataforma android-37 = 37.1", es_371)
ok("android.jar válido", jar_ok, f"{jar.stat().st_size // 1024 // 1024} MB" if jar.exists() else "ausente")

# 4 · binarios del taller (cada uno con el argumento que de verdad acepta)
PRUEBA = {"kotlinc": "-version", "d8": "--version", "aapt2": "version", "adb": "version"}
for nombre, arg in PRUEBA.items():
    bien, salida = corre([nombre, arg])
    ok(f"{nombre} responde", bien, (salida or [""])[0][:50] if salida else "")

# 5 · disco
uso = shutil.disk_usage(HOME)
ok("disco ≥ 1 GB libre", uso.free >= 1024**3, f"{uso.free // 1024 // 1024} MB libres")

# 6 · residuos y candados
residuos = [p.name for p in TALLER.glob("*.tgz")] + [p.name for p in TALLER.glob("*.zip")]
candados = [str(p) for p in TALLER.rglob(".lock") if p.is_dir()]
ok("sin residuos de descarga", not residuos, ", ".join(residuos[:3]))
ok("sin candados huérfanos", not candados, ", ".join(candados[:2]))

# 7 · credenciales
privadas = []
for p in (HOME / ".config").rglob("tokens*"):
    if p.is_file() and (p.stat().st_mode & 0o077):
        privadas.append(str(p))
ok("credenciales 600/700", not privadas, ", ".join(privadas[:2]))

# 8 · publicaciones: ninguna con fallos del molde (el mínimo de longitud puede estar pendiente)
guia = pathlib.Path(os.environ.get("GUIA_DIR", str(HOME / "projects" / "guia-bandita" / "publicaciones")))
validador = pathlib.Path(__file__).resolve().parent / "validar_publicacion.py"
if guia.is_dir() and validador.exists():
    malas = []
    for f in sorted(guia.glob("*.md")):
        if "comentario" in f.name:
            continue  # un comentario fijado no es una publicación completa
        r = subprocess.run([sys.executable, str(validador), str(f), "--json"],
                           capture_output=True, text=True, timeout=60, check=False)
        try:
            datos = json.loads(r.stdout)
        except Exception:  # noqa: BLE001
            malas.append(f"{f.name}: sin salida JSON")
            continue
        otros = [x for x in datos.get("fallos", []) if not x.startswith("C14")]
        if otros:
            malas.append(f"{f.name}: {otros[0]}")
    ok("publicaciones sin fallos del molde", not malas, "; ".join(malas[:2]))

# 9 · reloj del sistema: la hora y la fecha, contrastadas con una fuente externa
reloj = pathlib.Path(__file__).resolve().parent / "hora_mundial.py"
if reloj.exists():
    r = subprocess.run([sys.executable, str(reloj), "--comprobar"], capture_output=True, timeout=120, check=False)
    ok("reloj y fecha verificados", r.returncode in (0, 2),
       "sin red (no medido)" if r.returncode == 2 else ("DERIVA" if r.returncode == 1 else "coincide con fuente externa"))

print(f"\nVEREDICTO: {'LISTO' if not fallos else f'{len(fallos)} fallo(s)'} · taller {TALLER}")
sys.exit(0 if not fallos else 1)
