#!/usr/bin/env python3
"""ojo_indices.py · rastreo amplio y acotado de los índices de FMHY y sus derivados.

Qué hace:
  1. Toma las semillas de la sección «► Indexes» del wiki local (edit/docs/misc.md).
  2. Las rastrea a profundidad limitada (por defecto 2), con un tope total de URLs.
  3. Clasifica cada enlace por fuente (github, gitlab, codeberg, f-droid, appteka, fmhy, otro).
  4. Mide cada URL (HEAD y, si falla, GET) y guarda el estado en JSONL reanudable.
  5. Escribe `_informes/indices-<fecha>.json` con vivos/muertos por fuente.

Qué NO hace: no descarga contenido, no instala nada y no escribe fuera de `_informes/`.
Reanudable: si se corta, al relanzarlo continúa desde el último enlace guardado.
"""
import datetime
import json
import os
import pathlib
import re
import time
import urllib.error
import urllib.request

RAIZ = pathlib.Path(__file__).resolve().parents[1]
WIKI = RAIZ / "edit" / "docs" / "misc.md"
ESTADO = RAIZ / "_informes" / "ojo-indices.jsonl"
INFORME = RAIZ / "_informes" / f"indices-{datetime.date.today().isoformat()}.json"
PROFUNDIDAD = int(os.environ.get("OJO_PROFUNDIDAD", "2"))
TOPE = int(os.environ.get("OJO_TOPE", "1500"))
CABECERAS = {"User-Agent": "Mozilla/5.0 (Marea; buscador de indices)"}


def semillas():
    """Enlaces de la sección ► Indexes del wiki local."""
    if not WIKI.exists():
        return []
    texto = WIKI.read_text(encoding="utf-8", errors="replace")
    m = re.search(r"^# ► Indexes(.*?)^# ►", texto, re.DOTALL | re.MULTILINE)
    bloque = m.group(1) if m else texto
    return re.findall(r"\((https?://[^)\s]+)\)", bloque)


def fuente(url: str) -> str:
    for clave in ("github.com", "gitlab.com", "codeberg.org", "f-droid.org", "appteka.store", "fmhy.net"):
        if clave in url:
            return clave.split(".")[0]
    return "otro"


def bajar(url: str, metodo="GET"):
    req = urllib.request.Request(url, method=metodo, headers=CABECERAS)
    with urllib.request.urlopen(req, timeout=12) as r:
        return r.status, r.headers.get("content-type", ""), r.read(400_000) if metodo == "GET" else b""


def medir(url: str):
    for metodo in ("HEAD", "GET"):
        try:
            codigo, tipo, cuerpo = bajar(url, metodo)
            if metodo == "HEAD" and codigo >= 400:
                continue
            return codigo, tipo, cuerpo if metodo == "GET" else b""
        except urllib.error.HTTPError as e:
            if metodo == "HEAD":
                continue
            return e.code, "", b""
        except Exception:  # noqa: BLE001
            return "error", "", b""
    return "error", "", b""


def main():
    ya_vistos = set()
    if ESTADO.exists():
        for linea in ESTADO.read_text(encoding="utf-8").splitlines():
            try:
                ya_vistos.add(json.loads(linea)["url"])
            except Exception:  # noqa: BLE001, S112
                continue
    cola = [(u, 0) for u in semillas()]
    vistos = set(ya_vistos)
    with ESTADO.open("a", encoding="utf-8") as salida:
        while cola and len(vistos) < TOPE:
            url, prof = cola.pop(0)
            if url in vistos or not url.startswith("http"):
                continue
            vistos.add(url)
            codigo, tipo, cuerpo = medir(url)
            registro = {"url": url, "prof": prof, "fuente": fuente(url),
                        "codigo": codigo, "tipo": tipo, "hora": datetime.datetime.now(datetime.UTC).isoformat()}
            salida.write(json.dumps(registro, ensure_ascii=False) + "\n")
            salida.flush()
            print(("OK " if codigo == 200 else f"[{codigo}] "), url[:100], flush=True)
            if prof < PROFUNDIDAD and "html" in tipo and cuerpo:
                texto = cuerpo.decode("utf-8", "replace")
                for enlace in re.findall(r'href=["\'](https?://[^"\']+)["\']', texto):
                    if enlace not in vistos:
                        cola.append((enlace, prof + 1))
            time.sleep(0.25)
    registros = [json.loads(l) for l in ESTADO.read_text(encoding="utf-8").splitlines() if l.strip().startswith("{")]
    por_fuente = {}
    for r in registros:
        f = por_fuente.setdefault(r["fuente"], {"total": 0, "vivos": 0, "muertos": 0})
        f["total"] += 1
        if r["codigo"] == 200:
            f["vivos"] += 1
        elif r["codigo"] != "error":
            f["muertos"] += 1
    INFORME.write_text(json.dumps({"fecha": datetime.date.today().isoformat(), "por_fuente": por_fuente,
                                   "total": len(registros)}, ensure_ascii=False, indent=1), encoding="utf-8")
    print("INFORME:", INFORME)


if __name__ == "__main__":
    main()
