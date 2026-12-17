#!/usr/bin/env python3
"""consultar_forja.py · lo que hacemos con GitHub, para GitLab y Codeberg.

Qué hace:
  · buscar proyectos (por texto) en GitLab o Codeberg;
  · leer la ficha de un proyecto (estrellas, licencia, último empuje);
  · bajar un fichero y dar su sha256 (verificación de integridad);
  · dejar un registro fechado en _trabajo/forjas.log.
Qué no hace: no escribe en las forjas (solo lee); no imprime tokens.
Uso:
  consultar_forja.py --forja gitlab|codeberg --buscar antigem
  consultar_forja.py --forja codeberg --ficha forgejo/forgejo
  consultar_forja.py --forja gitlab --fichero gitlab-org/gitlab README.md
Tokens opcionales (más cuota): GITLAB_TOKEN · CODEBERG_TOKEN.
"""
import argparse
import datetime
import hashlib
import json
import os
import pathlib
import urllib.error
import urllib.parse
import urllib.request

API = {"gitlab": "https://gitlab.com/api/v4", "codeberg": "https://codeberg.org/api/v1"}
TOKEN = {"gitlab": "GITLAB_TOKEN", "codeberg": "CODEBERG_TOKEN"}
LOG = pathlib.Path(__file__).resolve().parents[1] / "_trabajo" / "forjas.log"


def get(url: str, forja: str) -> dict | bytes:
    req = urllib.request.Request(url, headers={"User-Agent": "LaBandita-Taller/1.0",
                                               "Accept": "application/json"})
    tok = os.environ.get(TOKEN[forja])
    if tok:
        cab = "PRIVATE-TOKEN" if forja == "gitlab" else "Authorization"
        req.add_header(cab, tok if forja == "gitlab" else f"token {tok}")
    try:
        with urllib.request.urlopen(req, timeout=45) as r:
            datos = r.read()
            tipo = r.headers.get("Content-Type", "")
    except urllib.error.HTTPError as e:
        print(f"  {forja}: HTTP {e.code} · no medido (límite o error de la forja); no se inventa")
        anota(f"error forja={forja} url={url} codigo={e.code}")
        raise SystemExit(2)
    return json.loads(datos) if "json" in tipo else datos


def anota(linea: str) -> None:
    LOG.parent.mkdir(parents=True, exist_ok=True)
    with LOG.open("a", encoding="utf-8") as f:
        f.write(f"{datetime.datetime.now(datetime.UTC).isoformat()} {linea}\n")


def buscar(forja: str, texto: str) -> int:
    q = urllib.parse.quote(texto)
    if forja == "gitlab":
        r = get(f"{API[forja]}/projects?search={q}&order_by=star_count&sort=desc&per_page=8", forja)
    else:
        r = get(f"{API[forja]}/repos/search?q={q}&limit=8", forja)
        if isinstance(r, bytes):
            print(f"  codeberg: la respuesta no es JSON ({len(r)} bytes): se reintenta sin límite")
            r = get(f"{API[forja]}/repos/search?q={q}", forja)
            if isinstance(r, bytes):
                print("  codeberg: sigue sin ser JSON; se declara y no se inventa")
                anota(f"buscar forja=codeberg texto={texto!r} resultado=no-json")
                return 1
        r = r.get("data") or [] if isinstance(r, dict) else r
    print(f"  {forja} · búsqueda «{texto}»: {len(r)} resultados")
    for x in r[:8]:
        nombre = x.get("path_with_namespace") or x.get("full_name")
        estrellas = x.get("star_count", x.get("stars_count", "?"))
        print(f"    {nombre} · ★{estrellas}")
    anota(f"buscar forja={forja} texto={texto!r} resultados={len(r)}")
    return 0


def ficha(forja: str, ruta: str) -> int:
    if forja == "gitlab":
        d = get(f"{API[forja]}/projects/{urllib.parse.quote(ruta, safe='')}", forja)
        res = (d.get("star_count"), d.get("license", {}).get("name") if d.get("license") else None, d.get("last_activity_at"))
    else:
        d = get(f"{API[forja]}/repos/{ruta}", forja)
        res = (d.get("stars_count"), (d.get("license") or ""), d.get("updated_at"))
    print(f"  {forja} · {ruta} · ★{res[0]} · licencia {res[1] or 'sin declarar'} · último {str(res[2])[:10]}")
    anota(f"ficha forja={forja} ruta={ruta} estrellas={res[0]} licencia={res[1]}")
    return 0


def fichero(forja: str, ruta: str, archivo: str, rama: str = "") -> int:
    if forja == "gitlab":
        rama = rama or get(f"{API[forja]}/projects/{urllib.parse.quote(ruta, safe='')}", forja).get("default_branch", "main")
        url = f"{API[forja]}/projects/{urllib.parse.quote(ruta, safe='')}/repository/files/{urllib.parse.quote(archivo, safe='')}/raw?ref={rama}"
    else:
        rama = rama or get(f"{API[forja]}/repos/{ruta}", forja).get("default_branch", "main")
        url = f"https://codeberg.org/{ruta}/raw/branch/{rama}/{archivo}"
    datos = get(url, forja)
    if isinstance(datos, dict):
        print("  no se pudo leer el fichero (respuesta JSON):", str(datos)[:120])
        return 1
    huella = hashlib.sha256(datos).hexdigest()
    print(f"  {forja} · {ruta}/{archivo} ({rama}) · {len(datos)} bytes · sha256 {huella[:16]}…")
    anota(f"fichero forja={forja} ruta={ruta} archivo={archivo} bytes={len(datos)} sha256={huella}")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--forja", choices=["gitlab", "codeberg"], required=True)
    ap.add_argument("--buscar")
    ap.add_argument("--ficha")
    ap.add_argument("--fichero", nargs=2, metavar=("OWNER/REPO", "RUTA"))
    ap.add_argument("--rama", default="")
    a = ap.parse_args()
    if a.buscar:
        return buscar(a.forja, a.buscar)
    if a.ficha:
        return ficha(a.forja, a.ficha)
    if a.fichero:
        return fichero(a.forja, a.fichero[0], a.fichero[1], a.rama)
    ap.error("usa --buscar, --ficha o --fichero")


if __name__ == "__main__":
    import sys
    sys.exit(main())
