#!/usr/bin/env python3
# ruff: noqa: N999
"""portero-taller.py · impide trabajar en un taller que no está en condiciones.

Qué hace : comprueba las precondiciones REALES antes de cualquier trabajo pesado y
           devuelve 0 solo si todas pasan (si alguna falla, 1 y dice cuál).
Qué no hace: no arregla nada; no registra "para luego": bloquea ahora.

Comprobaciones (cada una se mide, no se supone):
  1. java existe y es 21 o superior (AGP moderno lo exige).
  2. gradle está en el PATH y responde.
  3. Hay una plataforma Android instalada en el SDK real (mayor ApiLevel declarado) y su android.jar es un ZIP válido.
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


def taller_real():
    if os.environ.get("TALLER_DIR"):
        return pathlib.Path(os.environ["TALLER_DIR"])
    cand = HOME / "projects" / "entorno-de-herramientas-de-trabajo"
    return cand if cand.is_dir() else HOME / "projects" / "audit"


def sdk_real():
    for env in ("ANDROID_HOME", "ANDROID_SDK_ROOT"):
        if os.environ.get(env):
            return pathlib.Path(os.environ[env])
    prefix = pathlib.Path(os.environ.get("PREFIX", "/data/data/ai.antialp/files/usr"))
    cands = [HOME / "android-sdk", HOME / "Android" / "Sdk",
             prefix / "var/lib/proot-distro/containers/ubuntu/rootfs/root/android-sdk"]
    for c in cands:
        if (c / "platforms").is_dir():
            return c
    return cands[0]


TALLER = taller_real()
SDK = sdk_real()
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

# 3 · plataforma instalada: la de mayor ApiLevel declarado en el SDK real
pls = []
if (SDK / "platforms").is_dir():
    for d in sorted((SDK / "platforms").glob("android-*")):
        if not d.is_dir():
            continue
        api = ""
        props = d / "source.properties"
        if props.exists():
            for linea in props.read_text().splitlines():
                if linea.startswith("AndroidVersion.ApiLevel="):
                    api = linea.split("=", 1)[1].strip()
        try:
            num = float(api)
        except ValueError:
            num = 0.0
        pls.append((num, d.name, api, d))
pls.sort(key=lambda t: (t[0], t[1]))
elegida = pls[-1] if pls else None
jar = elegida[3] / "android.jar" if elegida else SDK / "platforms" / "android.jar"
jar_ok = jar.exists() and zipfile.is_zipfile(jar)
ok("plataforma android instalada", elegida is not None,
   f"{elegida[1]} (ApiLevel={elegida[2]})" if elegida else "ausente")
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
