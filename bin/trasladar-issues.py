#!/usr/bin/env python3
"""trasladar-issues.py · traslada issues de un repo propio (clon/espejo) a su original.

Qué hace : lee una copia JSON de los issues de un repo local (gh issue list --json ...),
           adapta las referencias al repo original, detecta duplicados por título y
           crea cada issue en el original. Con --borrar elimina el local SOLO tras
           crear el nuevo y guarda el mapa de traslado.
Qué no hace: no borra nada antes de que exista el sustituto; sin --borrar no toca
           el repo local; no decide por ti si un issue sigue vigente.
Límite : empareja duplicados por palabras del título; dos issues sobre lo mismo con
           títulos muy distintos pueden escaparse (revisar el listado antes de --borrar).
Uso: trasladar-issues.py --local OWNER/REPO --original OWNER/REPO --json COPIA.json
                         [--nota "texto"] [--borrar] [--ensayo]
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import unicodedata

VACIAS = {
    "the", "a", "an", "and", "or", "of", "in", "to", "for", "on", "is", "are", "was", "were", "with", "by", "from", "at", "as", "it", "its", "this", "that", "these", "those", "no", "not", "never", "only", "one", "two", "three", "de", "la", "el", "los", "las", "y", "o", "en", "para", "por", "que", "con", "sin", "al", "lo", "su", "sus", "más", "como", "es", "son", "tu", "se", "un", "una", "del"
}


def palabras(titulo: str) -> set[str]:
    t = unicodedata.normalize("NFD", titulo.lower())
    t = "".join(c for c in t if unicodedata.category(c) != "Mn")
    return {w for w in re.findall(r"[a-z0-9]+", t) if len(w) >= 4 and w not in VACIAS}


def gh(*args: str, entrada: str | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(["gh", *args], capture_output=True, text=True, input=entrada, check=False)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--local", required=True)
    ap.add_argument("--original", required=True)
    ap.add_argument("--json", required=True, dest="copia")
    ap.add_argument("--nota", default="")
    ap.add_argument("--borrar", action="store_true")
    ap.add_argument("--ensayo", action="store_true")
    a = ap.parse_args()

    copia = pathlib.Path(a.copia)
    items = json.loads(copia.read_text(encoding="utf-8"))
    r = gh("issue", "list", "-R", a.original, "--state", "all", "--limit", "500", "--json", "number,title,state")
    if r.returncode != 0:
        print(f"no se pudo leer {a.original}: {r.stderr.strip()[:120]}", file=sys.stderr)
        return 2
    originales = json.loads(r.stdout or "[]")

    nota = a.nota or (
        f"> Trasladado desde una revisión en `{a.local}`. "
        "Si el hallazgo ya está resuelto aquí, ciérrese citando el commit.\n\n"
    )
    mapa = []
    for it in sorted(items, key=lambda x: x["number"]):
        mio = palabras(it["title"])
        cands = []
        for u in originales:
            suyo = palabras(u["title"])
            comunes = mio & suyo
            if mio and suyo and (len(comunes) >= 3 or len(comunes) / len(mio) >= 0.6):
                cands.append(u)
        if cands:
            nums = ", ".join(f"#{u['number']}" for u in cands[:3])
            print(f"  #{it['number']} omitido: posible duplicado en {nums} · {it['title'][:60]}")
            mapa.append({"local": it["number"], "nueva": None, "duplicado": [u["number"] for u in cands]})
            continue
        cuerpo = nota + it["body"].replace(a.local, a.original)
        if a.ensayo:
            print(f"  #{it['number']} [ensayo] se crearía: {it['title'][:60]}")
            mapa.append({"local": it["number"], "nueva": None, "ensayo": True})
            continue
        r = gh("issue", "create", "-R", a.original, "--title", it["title"], "--body-file", "-", entrada=cuerpo)
        if r.returncode != 0:
            print(f"  #{it['number']} FALLÓ: {r.stderr.strip()[:100]}")
            mapa.append({"local": it["number"], "nueva": None, "error": r.stderr.strip()[:100]})
            continue
        nueva = r.stdout.strip().splitlines()[-1]
        print(f"  #{it['number']} → {nueva}")
        mapa.append({"local": it["number"], "nueva": nueva})
        if a.borrar:
            d = gh("issue", "delete", str(it["number"]), "-R", a.local, "--yes")
            print(f"     local #{it['number']} {'borrado' if d.returncode == 0 else 'NO borrado: ' + d.stderr.strip()[:80]}")
    salida = copia.with_name(copia.stem + "-traslado.json")
    salida.write_text(json.dumps(mapa, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"mapa guardado en {salida}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
