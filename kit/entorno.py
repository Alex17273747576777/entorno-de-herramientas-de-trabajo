#!/usr/bin/env python3
"""entorno.py — G34: el entorno de ejecución se reconstruye rápido, y se comprueba antes de usarlo.

Qué problema resuelve. Cada turno empieza con `/var/tmp` vacío (G26): sin SDK, sin JDK, sin caché de Gradle.
Montarlo a mano cuesta 4-6 minutos y, peor, se monta **distinto cada vez** — una vez faltaba `android-37.2`,
otra el locale, otra el `build-tools` — y los fallos que salen de ahí no se parecen a los fallos de verdad.

Qué hace, en tres piezas:

  1. CAPAS versionadas. El entorno se describe como una lista de capas, cada una con su huella
     (`sha256`) de los ficheros que la definen. Si la huella coincide con la del almacén, la capa se
     restaura empaquetada; si no, se reconstruye y se vuelve a empaquetar. Así, cambiar una herramienta
     invalida sólo esa capa.
  2. VERIFICACIÓN antes de compilar. `--verificar` responde a la única pregunta que importa al abrir un
     turno: ¿esto sirve para compilar Kototoro/Nox ahora mismo? Comprueba java, sdk, plataformas,
     build-tools, locale y caché, y devuelve un código de salida utilizable en un `if`.
  3. PERFIL DE MEMORIA. Gradle y Kotlin se comen la RAM: el perfil de este sandbox (1,9 GB, sin swap) mata
     compilaciones a mitad. `--perfil` escribe `gradle.properties` con los valores que sí caben y avisa de
     cuándo hay que activar el swap.

Uso:
    python3 entorno.py --verificar           # comprueba y sale con 0/1
    python3 entorno.py --perfil              # escribe ~/.gradle/gradle.properties
    python3 entorno.py --capas               # lista las capas y sus huellas
    python3 entorno.py --guardar <dir>       # empaqueta las capas presentes en <dir>
    python3 entorno.py --restaurar <dir>     # restaura desde <dir> lo que falte
"""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
import time
from pathlib import Path

SDK = Path("/var/tmp/android-sdk")
GRADLE_HOME = Path("/var/tmp/gradle-home")
TALLER = Path("/var/tmp/taller")
ALMACEN = Path("/var/tmp/cache/entorno")
ESTADO = Path(__file__).resolve().parents[1] / "proyectos/equipo/entorno/entorno-estado.json"

# Cada capa: nombre, ruta, y los ficheros que definen su contenido (su huella).
CAPAS = [
    {
        "nombre": "sdk",
        "ruta": SDK,
        "define": [
            str(Path(__file__).resolve().parents[1] / "equipo/habilidades/montar_entorno.sh"),
        ],
        "obligatoria": True,
        "por_que": "sin platform 37.2 y build-tools 37 no compila Kototoro (compileSdk release(37) minor 1)",
    },
    {
        "nombre": "gradle-home",
        "ruta": GRADLE_HOME,
        "define": [
            str(Path.home() / ".gradle/gradle.properties"),
        ],
        "obligatoria": False,
        "por_que": "sin caché, cada turno vuelve a descargar 6 GB de dependencias",
    },
    {
        "nombre": "clones",
        "ruta": TALLER,
        "define": [],
        "obligatoria": False,
        "por_que": "los cinco clones son reconstruibles con git; se cachean sólo si sobran minutos",
    },
]

PLATAFORMAS_MINIMAS = ["android-36", "android-37.2"]
BUILD_TOOLS_MINIMAS = ["36.0.0", "37.0.0"]


def sha(path: Path) -> str:
    try:
        return hashlib.sha256(path.read_bytes()).hexdigest()
    except OSError:
        return "-"


def huella(capa: dict) -> str:
    """Huella de la capa: sus ficheros que la definen **y** lo que tiene instalado.

    La segunda parte se añadió al ver que AGP instala por su cuenta `platforms/android-37.0` y
    `android-37.1` al compilar (compileSdk 37 con minor): la capa crecía de 780 MB a 3,3 GB sin que la
    huella cambiara, y el tar guardado dejaba de describir el entorno real. Ahora, si el contenido
    cambia, la huella cambia y la capa se vuelve a empaquetar.
    """
    h = hashlib.sha256()
    for f in capa["define"]:
        h.update(f.encode())
        h.update(sha(Path(f)).encode())
    for sub in ("platforms", "build-tools", "cmdline-tools"):
        h.update(sub.encode())
        h.update("|".join(listar(capa["ruta"] / sub)).encode())
    return h.hexdigest()[:16]


def tam(path: Path) -> str:
    if not path.exists():
        return "ausente"
    out = subprocess.run(["du", "-sh", str(path)], capture_output=True, text=True, check=False).stdout
    return out.split()[0] if out else "?"


def java_bin() -> str:
    """El java del PATH puede ser el 11 del sistema; el proyecto necesita el 21 (G34)."""
    preferido = "/usr/lib/jvm/java-21-openjdk-amd64/bin/java"
    return preferido if Path(preferido).exists() else "java"


def java_version() -> str:
    out = subprocess.run([java_bin(), "-version"], capture_output=True, text=True, check=False).stderr
    import re
    m = re.search(r'version\s+"([^"]+)"', out or "")
    return m.group(1) if m else "ausente"


def locale_utf8() -> bool:
    return "UTF-8" in (os.environ.get("LC_ALL", "") + os.environ.get("LANG", "")).upper() or \
        "UTF8" in (os.environ.get("LC_ALL", "") + os.environ.get("LANG", "")).upper()


def listar(dir_: Path) -> list[str]:
    try:
        return sorted(p.name for p in dir_.iterdir())
    except OSError:
        return []


def verificar() -> int:
    fallos: list[str] = []
    avisos: list[str] = []
    print(f"  java        : {java_version()}")
    if not shutil.which(java_bin()):
        fallos.append("no hay java utilizable")
    elif not java_version().startswith("21"):
        fallos.append(f"java {java_version()} — el proyecto compila con JDK 21 "
                      f"({java_bin()})")

    plataformas = listar(SDK / "platforms")
    bt = listar(SDK / "build-tools")
    print(f"  sdk         : {'presente' if SDK.exists() else 'AUSENTE'} · plataformas={plataformas or '—'}")
    print(f"  build-tools : {bt or '—'}")
    for p in PLATAFORMAS_MINIMAS:
        if p not in plataformas:
            fallos.append(f"falta platforms/{p}")
    for b in BUILD_TOOLS_MINIMAS:
        if b not in bt:
            fallos.append(f"falta build-tools/{b}")

    print(f"  locale      : {'UTF-8' if locale_utf8() else 'NO UTF-8 ← el informe de tests fallará'}")
    if not locale_utf8():
        avisos.append("exportar LANG=C.UTF-8 LC_ALL=C.UTF-8 (ver G34; sin esto el informe HTML de Gradle "
                      "aborta en tests con nombres no ASCII)")

    print(f"  gradle-home : {tam(GRADLE_HOME)}")
    if not GRADLE_HOME.exists():
        avisos.append("sin caché de Gradle: la primera compilación descargará dependencias (6 GB)")

    print(f"  claro/os    : {tam(SDK.parent)}")
    libre = shutil.disk_usage("/").free // (1024 ** 3)
    print(f"  disco libre : {libre} G")
    print(f"  swapeo      : {tam(Path('/swapfile'))}")
    # Medido el 2026-12-05: con 1,0 G libres el daemon de Gradle desapareció a los 68 min de compilación
    # (disco al 97 %). No es un fallo de compilación y se diagnostica mal: por eso es FALLO, no aviso.
    if libre < 3:
        fallos.append(f"quedan {libre} G: por debajo de 3 G el daemon muere a mitad de compilación "
                      "(medido: 68 min tirados con 1,0 G libres)")
    elif libre < 8:
        avisos.append(f"quedan {libre} G: una compilación en frío de :app pide ~5 G temporales")

    if avisos:
        print("\n  AVISOS (no impiden compilar):")
        for a in avisos:
            print(f"    · {a}")
    if fallos:
        print("\n  VEREDICTO: NO sirve para compilar")
        for f in fallos:
            print(f"    ✗ {f}")
        return 1
    print("\n  VEREDICTO: entorno utilizable para compilar")
    return 0


def perfil() -> int:
    mem = os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") // (1024 ** 2)
    # Regla medida: Xmx = 60 % de la RAM, nunca por debajo de 1600m (es el valor con el que :app compiló
    # en 30m39s sin morir) ni por encima de 2500m (con 1,9 GB de RAM y swap, más acaba en OOM-kill).
    xmx = max(1600, min(2500, int(mem * 0.6)))
    destino = Path.home() / ".gradle"
    destino.mkdir(parents=True, exist_ok=True)
    (destino / "gradle.properties").write_text(
        f"""# Generado por entorno.py --perfil (G34). RAM detectada: {mem} MB.
# Por qué estos valores: con 1,9 GB y sin swap, un daemon con Xmx2g mata la compilación a mitad
# ("daemon has disappeared"). Medido: :app de Kototoro con estos valores, 30m39s en frío.
# kotlin.incremental=true a propósito: con false, el `jstack` del daemon mostraba
# `IncrementalCompilerRunner.compileNonIncrementally` y cada compilación de :app volvía a empezar
# de cero (20-30 min). El valor anterior venía de un perfil escrito a mano sin medir.
# No se activa configuration-cache: no está medido con estos proyectos.
org.gradle.jvmargs=-Xmx{xmx}m -XX:MaxMetaspaceSize=512m -Dfile.encoding=UTF-8
org.gradle.parallel=false
org.gradle.workers.max=1
org.gradle.daemon=false
org.gradle.caching=true
kotlin.incremental=true
kotlin.daemon.jvmargs=-Xmx512m
""")
    print(f"  escrito {destino / 'gradle.properties'} · Xmx={xmx}m para {mem} MB de RAM")
    if mem < 2600:
        print("  nota: con menos de 2,6 GB conviene el swap de 8 GB de montar_entorno.sh")
    return 0


def capas() -> int:
    print(f"  {'capa':<12} {'ruta':<24} {'tamaño':<9} {'huella':<9} obligatoria")
    for c in CAPAS:
        print(f"  {c['nombre']:<12} {str(c['ruta']):<24} {tam(c['ruta']):<9} {huella(c):<9} {c['obligatoria']}")
        if not c["ruta"].exists():
            print(f"     · ausente — {c['por_que']}")
    return 0


def guardar(destino: str) -> int:
    d = Path(destino)
    d.mkdir(parents=True, exist_ok=True)
    guardadas = []
    for c in CAPAS:
        if not c["ruta"].exists():
            continue
        # Una capa sin ficheros que la definan no se puede validar por huella: empaquetarla daría un
        # tar de 200 bytes y una falsa sensación de caché. Se dice en vez de guardarla.
        if not c["define"]:
            print(f"  {c['nombre']:<12} no se empaqueta: sin ficheros que la definan (se reconstruye con git)")
            continue
        nombre = f"{c['nombre']}-{huella(c)}.tar.gz"
        ruta = d / nombre
        t0 = time.time()
        with tarfile.open(ruta, "w:gz") as t:
            # arcname = nombre real del directorio: con c["nombre"] ("sdk") se restauraba
            # /var/tmp/sdk en vez de /var/tmp/android-sdk, y la restauración «funcionaba» en falso.
            t.add(c["ruta"], arcname=c["ruta"].name)
        guardadas.append({
            "capa": c["nombre"],
            "fichero": nombre,
            "bytes": ruta.stat().st_size,
            "segundos": round(time.time() - t0, 1),
            "origen": str(c["ruta"]),
        })
        print(f"  {nombre:<34} {ruta.stat().st_size/1e6:6.1f} MB  ({time.time()-t0:.0f}s)")
    ESTADO.parent.mkdir(parents=True, exist_ok=True)
    ESTADO.write_text(json.dumps({"guardado_en": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                                  "capas": guardadas}, indent=2) + "\n")
    print(f"  estado: {ESTADO}")
    return 0


def restaurar(origen: str) -> int:
    d = Path(origen)
    if not d.exists():
        print(f"  no existe el almacén: {d}")
        return 2
    for c in CAPAS:
        ruta = d / f"{c['nombre']}-{huella(c)}.tar.gz"
        if not ruta.exists():
            print(f"  {c['nombre']:<12} sin capa empaquetada para la huella {huella(c)} → hay que reconstruirla")
            continue
        t0 = time.time()
        with tarfile.open(ruta) as t:
            t.extractall(path=c["ruta"].parent, filter="data")  # filtro: no escribir fuera del destino
        print(f"  {c['nombre']:<12} restaurada en {time.time()-t0:.0f}s desde {ruta.name}")
    return 0


def main() -> int:
    args = sys.argv[1:]
    if not args:
        print(__doc__)
        return 2
    if args[0] == "--verificar":
        return verificar()
    if args[0] == "--perfil":
        return perfil()
    if args[0] == "--capas":
        return capas()
    if args[0] == "--guardar" and len(args) > 1:
        return guardar(args[1])
    if args[0] == "--restaurar" and len(args) > 1:
        return restaurar(args[1])
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
