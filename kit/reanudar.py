#!/usr/bin/env python3
"""REANUDAR · el punto de control que hace que una interrupción no cueste un turno entero.

Existe por un problema real y repetido: el agente se queda sin margen de llamadas a mitad de una tarea
(una compilación de 28 minutos, un run de CI en curso) y el turno siguiente empieza otra vez desde cero:
vuelve a leer el estado, vuelve a lanzar lo que ya estaba corriendo, y a veces pierde el hilo de lo que
faltaba. Eso es trabajo duplicado y, peor, resultados inventados por prisa.

La regla (G26) es: **al abrir un turno, primero se lee el punto de control y se comprueba el entorno; no se
empieza a trabajar hasta que los dos coinciden.**

Uso:
    python3 reanudar.py                 # comprueba y dice por dónde seguir
    python3 reanudar.py --escribir      # guarda el estado actual como punto de control
    python3 reanudar.py --json          # salida legible por máquina

Qué comprueba, y por qué cada cosa:
  · reloj            — el turno se fecha solo; sin esto se escriben fechas a mano y se equivocan
  · taller           — si /var/tmp se borró, hay que reconstruir ANTES de intentar medir nada
  · sdk              — android-37 tiene que existir como enlace; sin él, 8 minutos perdidos por build
  · gradle-home      — la caché; si falta, cada build tarda el doble
  · tokens           — sin credenciales no se puede ni leer un issue
  · procesos         — un build vivo del turno anterior se APROVECHA, no se relanza
  · nube             — el último bloque subido, para no volver a empaquetar lo mismo
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

CONTROL = Path(__file__).resolve().parents[1] / "proyectos/equipo/PUNTO-DE-CONTROL.json"
TALLER = Path("/var/tmp/taller")
REPOS = ["kototoro", "kisara", "ShinKu", "AniZen", "komikku"]


def sh(cmd: str) -> str:
    try:
        return subprocess.run(
            ["bash", "-c", cmd], capture_output=True, text=True, timeout=25
        ).stdout.strip()
    except Exception:
        return ""


def reloj() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def taller() -> dict:
    estado = {}
    for r in REPOS:
        p = TALLER / r
        if p.is_dir():
            sha = sh(f"git -C {p} rev-parse --short HEAD 2>/dev/null")
            estado[r] = sha or "?"
        else:
            estado[r] = None
    return estado


def sdk() -> dict:
    plataformas = sorted(os.listdir("/var/tmp/android-sdk/platforms")) if Path("/var/tmp/android-sdk/platforms").is_dir() else []
    return {
        "presente": Path("/var/tmp/android-sdk").is_dir(),
        "android_37": "android-37" in plataformas,  # el enlace que evita 8 min de build perdido
        "plataformas": plataformas,
    }


def procesos() -> list[dict]:
    salida = sh("ps -eo pid,rss,etime,args --sort=-rss | grep -E '[G]radle|[K]otlin' | head -5")
    vivos = []
    for linea in salida.splitlines():
        partes = linea.split(None, 3)
        if len(partes) < 4:
            continue
        pid, rss, etime, args = partes
        vivos.append({"pid": pid, "rss_mb": round(int(rss) / 1024), "tiempo": etime, "cmd": args[:90]})
    return vivos


def entorno() -> dict:
    memoria = sh("free -m | sed -n 2p").split()
    disco = sh("df -h /var | tail -1").split()
    return {
        "ram_total_mb": int(memoria[1]) if len(memoria) > 1 else None,
        "ram_libre_mb": int(memoria[3]) if len(memoria) > 3 else None,
        "var_libre": disco[3] if len(disco) > 3 else None,
        "gradle_home": Path("/var/tmp/gradle-home").is_dir(),
        "tokens": Path(os.path.expanduser("~/.config/sesion/tokens.json")).is_file(),
    }


def nube() -> dict:
    respaldos = sorted(
        Path.home().joinpath("respaldo-nube").glob("bloque-*.tar.gz"),
        key=lambda p: p.stat().st_mtime,  # por fecha, no por nombre: el último subido, no el último alfabético
    )
    if not respaldos:
        return {"ultimo": None}
    ultimo = respaldos[-1]
    return {"ultimo": ultimo.name, "bytes": ultimo.stat().st_size}


def leer_control() -> dict | None:
    if CONTROL.is_file():
        try:
            return json.loads(CONTROL.read_text())
        except json.JSONDecodeError:
            return {"__ilegible__": True}
    return None


def diagnostico() -> dict:
    return {
        "leido_en": reloj(),
        "entorno": entorno(),
        "sdk": sdk(),
        "taller": taller(),
        "procesos_vivos": procesos(),
        "nube": nube(),
        "punto_de_control": leer_control(),
    }


def escribir(d: dict) -> Path:
    CONTROL.parent.mkdir(parents=True, exist_ok=True)
    d.setdefault("guardado_en", reloj())
    CONTROL.write_text(json.dumps(d, indent=2, ensure_ascii=False) + "\n")
    return CONTROL


def main(argv: list[str]) -> int:
    d = diagnostico()
    if "--json" in argv:
        print(json.dumps(d, indent=2, ensure_ascii=False))
        return 0
    if "--escribir" in argv:
        # «dónde» y «pendientes» son lo único que no se puede deducir del entorno: los pone la persona
        # (o el agente) que está trabajando. El resto se mide solo.
        for i, a in enumerate(argv):
            if a == "--donde" and i + 1 < len(argv):
                d["donde"] = argv[i + 1]
        d["pendientes"] = [argv[i + 1] for i, a in enumerate(argv) if a == "--pendiente" and i + 1 < len(argv)]
        ruta = escribir(d)
        print(f"  punto de control escrito: {ruta} ({ruta.stat().st_size} B)")
        if d.get("donde"):
            print(f"  donde    : {d['donde']}")
        for p in d["pendientes"]:
            print(f"  pendiente: {p}")
        return 0

    print(f"  reloj      : {d['leido_en']}")
    e, s = d["entorno"], d["sdk"]
    print(f"  memoria    : {e['ram_libre_mb']}/{e['ram_total_mb']} MB libres · /var libre {e['var_libre']}")
    print(f"  gradle-home: {'sí' if e['gradle_home'] else 'NO'} · tokens: {'sí' if e['tokens'] else 'NO'}")
    print(f"  sdk        : {'presente' if s['presente'] else 'AUSENTE'} · android-37 {'sí' if s['android_37'] else 'NO ← enlazar antes de compilar'}")
    faltan = [r for r, v in d["taller"].items() if v is None]
    print(f"  taller     : {len(d['taller']) - len(faltan)}/{len(d['taller'])} clones · "
          + (", ".join(f"{k}@{v}" for k, v in d["taller"].items() if v) or "vacío"))
    if faltan:
        print(f"               FALTAN: {', '.join(faltan)} → reconstruir ANTES de medir")
    if d["procesos_vivos"]:
        print("  procesos   :")
        for p in d["procesos_vivos"]:
            print(f"               pid {p['pid']} · {p['rss_mb']} MB · {p['tiempo']} · {p['cmd']}")
        print("               ↑ APROVECHAR: es trabajo del turno anterior, no relanzar lo mismo")
    else:
        print("  procesos   : ninguno vivo")
    print(f"  nube       : {d['nube']['ultimo']} ({d['nube'].get('bytes', 0)} B)")
    c = d["punto_de_control"]
    if c:
        print(f"  control    : {c.get('guardado_en', '?')} → «{c.get('donde', '?')}»")
        for pend in c.get("pendientes", [])[:8]:
            print(f"               · {pend}")
    else:
        print("  control    : (sin punto de control; se puede crear con --escribir)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
