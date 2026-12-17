#!/usr/bin/env python3
"""hora_mundial.py · hora y fecha exactas, y desde dónde se trabaja.

Qué hace:
  · Muestra la hora local, la UTC y varias zonas del mundo con su desplazamiento.
  · Detecta la zona del sistema (persist.sys.timezone o $TZ).
  · Contrasta el reloj del teléfono con la cabecera `Date` de servidores HTTP conocidos
    y avisa si hay deriva de más de 120 s.
Qué no hace: no cambia el reloj del sistema (eso sería tocar configuración del dueño);
  solo mide y avisa.
Uso: hora_mundial.py [--json] [--comprobar]
     --comprobar: 0 si el reloj es fiable, 1 si hay deriva, 2 si no se pudo verificar.
"""
import argparse
import datetime
import json
import subprocess
import sys
import urllib.request
from email.utils import parsedate_to_datetime

ZONAS = ["America/Santo_Domingo", "UTC", "Europe/Madrid", "America/Mexico_City",
         "America/New_York", "America/Los_Angeles", "Asia/Tokyo", "America/Argentina/Buenos_Aires"]
FUENTES = ["https://www.google.com", "https://api.github.com"]
TOLERANCIA_S = 120


def zona_sistema() -> str:
    try:
        r = subprocess.run(["getprop", "persist.sys.timezone"], capture_output=True, text=True, timeout=10, check=False)
        if r.stdout.strip():
            return r.stdout.strip()
    except Exception:  # noqa: BLE001, S110
        pass
    return datetime.datetime.now().astimezone().tzinfo.tzname(None) or "?"


def hora_externa(url: str) -> datetime.datetime | None:
    try:
        req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": "Marea-Hora"})
        with urllib.request.urlopen(req, timeout=20) as r:
            d = r.headers.get("Date")
            return parsedate_to_datetime(d) if d else None
    except Exception:  # noqa: BLE001
        return None


def informe() -> dict:
    ahora = datetime.datetime.now(datetime.UTC)
    zonas = {}
    try:
        from zoneinfo import ZoneInfo
        for z in ZONAS:
            zonas[z] = datetime.datetime.now(ZoneInfo(z)).strftime("%Y-%m-%d %H:%M:%S %Z")
    except Exception:  # noqa: BLE001
        zonas["UTC"] = ahora.strftime("%Y-%m-%d %H:%M:%S UTC")
    externas = {}
    for f in FUENTES:
        h = hora_externa(f)
        if h:
            externas[f] = {"hora": h.isoformat(), "deriva_s": round((ahora - h).total_seconds(), 1)}
    deriva_max = max((abs(v["deriva_s"]) for v in externas.values()), default=None)
    if deriva_max is None:
        estado = "SIN VERIFICAR (sin red)"
    elif deriva_max <= TOLERANCIA_S:
        estado = "FIABLE"
    else:
        estado = "DERIVA"
    return {"local": datetime.datetime.now().astimezone().strftime("%Y-%m-%d %H:%M:%S %Z"),
            "utc": ahora.strftime("%Y-%m-%d %H:%M:%S UTC"),
            "zona_sistema": zona_sistema(), "zonas": zonas,
            "fuentes": externas, "deriva_max_s": deriva_max, "estado": estado}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--comprobar", action="store_true")
    a = ap.parse_args()
    d = informe()
    if a.json:
        print(json.dumps(d, ensure_ascii=False, indent=1))
    else:
        print(f"  local : {d['local']}")
        print(f"  UTC   : {d['utc']}")
        print(f"  zona  : {d['zona_sistema']}")
        for z, v in d["zonas"].items():
            print(f"  {z:34s} {v}")
        for f, v in d["fuentes"].items():
            print(f"  fuente {f:22s} deriva {v['deriva_s']:+.1f} s")
        print(f"  ESTADO DEL RELOJ: {d['estado']}" + (f" (deriva máx {d['deriva_max_s']} s)" if d['deriva_max_s'] is not None else ""))
    if a.comprobar:
        return 0 if d["estado"] == "FIABLE" else (1 if d["estado"] == "DERIVA" else 2)
    return 0


if __name__ == "__main__":
    sys.exit(main())
