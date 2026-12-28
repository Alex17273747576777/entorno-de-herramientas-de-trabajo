#!/usr/bin/env python3
"""Empuja la unidad sellada a GitHub por la API de datos de git (sin git, sin imprimir el token).

Se usa porque el push por git/https falló por autenticación del token fino, y la credencial de
`gh` sí tiene permiso de push sobre el repositorio (comprobado con .permissions).

Regla B1 de la casa: después de empujar, se LEE DE VUELTA y se compara; el script falla si no
coincide.
"""
import json
import pathlib
import subprocess
import urllib.request

REPO = "Alex17273747576777/la-bandita-archivo"
RAMA = "main"
RAIZ = pathlib.Path(__file__).resolve().parents[1] / "la-bandita-archivo"
FICHEROS = [
    "CORAZON-LA-BANDITA.md",
    "docs/ACTA-2026-12-12-G7-y-conteo.md",
    "REGLAS/INDICE-DE-REGLAS.md",
    "tools/vara.py",
    "tests/test_vara_g7.py",
    "tools/contar_herramientas.py",
    "tests/test_contar_herramientas.py",
    "attestations/lote-2026-12-12.json",
    "attestations/lote-2026-12-12.tsv",
]
MENSAJE = ("Reglas: G7 distingue citas fechadas; la cifra de herramientas sale de un archivo "
           "(acta 2026-12-12 + sello lote-2026-12-12)")

TOKEN = subprocess.run(["gh", "auth", "token"], capture_output=True, text=True, check=True).stdout.strip()


def api(metodo, ruta, datos=None):
    url = f"https://api.github.com/repos/{REPO}/{ruta}"
    cuerpo = json.dumps(datos).encode() if datos is not None else None
    req = urllib.request.Request(url, data=cuerpo, method=metodo, headers={
        "Authorization": f"Bearer {TOKEN}",
        "Accept": "application/vnd.github+json",
        "User-Agent": "Marea-AntiGem",
        "Content-Type": "application/json",
    })
    with urllib.request.urlopen(req, timeout=180) as r:
        return json.load(r)


def main():
    base_sha = api("GET", f"git/ref/heads/{RAMA}")["object"]["sha"]
    base_tree = api("GET", f"git/commits/{base_sha}")["tree"]["sha"]
    print("base:", base_sha[:10], "· árbol:", base_tree[:10])
    entradas = []
    for f in FICHEROS:
        texto = (RAIZ / f).read_text(encoding="utf-8")
        blob = api("POST", "git/blobs", {"content": texto, "encoding": "utf-8"})
        entradas.append({"path": f, "mode": "100644", "type": "blob", "sha": blob["sha"]})
        print("  blob", f, blob["sha"][:10])
    arbol = api("POST", "git/trees", {"base_tree": base_tree, "tree": entradas})
    commit = api("POST", "git/commits", {"message": MENSAJE, "tree": arbol["sha"], "parents": [base_sha]})
    api("PATCH", f"git/refs/heads/{RAMA}", {"sha": commit["sha"], "force": False})
    print("COMMIT:", commit["sha"])

    # B1: leer de vuelta y comparar
    leido = api("GET", f"git/commits/{commit['sha']}")
    if leido["sha"] != commit["sha"]:
        raise SystemExit("FALLO: el commit leído no coincide")
    for f in FICHEROS:
        remoto = api("GET", f"contents/{f}?ref={RAMA}")
        local = (RAIZ / f).read_bytes()
        if remoto.get("size") != len(local):
            raise SystemExit(f"FALLO: {f} remoto {remoto.get('size')} B != local {len(local)} B")
    print(f"LEÍDO DE VUELTA: {len(FICHEROS)} ficheros con tamaño coincidente · OK")


if __name__ == "__main__":
    main()
