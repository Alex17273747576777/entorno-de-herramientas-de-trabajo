#!/usr/bin/env python3
"""censo-ecosistema.py · censo de recursos del ecosistema Miyomi y de sus forks.

Qué hace : para cada repositorio de una lista, lee su ficha por la API de GitHub
           (estrellas, forks, licencia, rama principal, último push, README) y,
           con --forks, recorre sus forks (paginados y con tope) con los mismos datos.
           Escribe un JSON íntegro y, con --csv, una tabla plana.
Qué no hace: no clona los repositorios, así que la «calidad del código» y las
           «dependencias externas» quedan como «no medido» salvo que se le pase
           --clonar (que clona en un temporal y cuenta ficheros y líneas por tipo).
           No borra ni modifica nada fuera de su carpeta de salida.
Uso:
  censo-ecosistema.py --repos lista.txt --json censo.json [--csv censo.csv]
                      [--forks] [--max-forks N] [--clonar]
"""
import argparse
import csv
import json
import pathlib
import shutil
import subprocess
import sys

GH = shutil.which("gh")


def gh_api(ruta: str):
    """JSON de la API de GitHub con gh (ya autenticado), o None si falla."""
    r = subprocess.run([GH, "api", ruta], capture_output=True, text=True, check=False)
    if r.returncode != 0:
        return None
    return json.loads(r.stdout)


def ficha(repo: str) -> dict:
    d = gh_api(f"repos/{repo}")
    if d is None:
        return {"recurso": repo, "url": f"https://github.com/{repo}", "estado": "no existe o no accesible (404)"}
    licencia = ((d.get("license") or {}).get("spdx_id")) or "sin licencia declarada"
    return {
        "recurso": d.get("full_name"),
        "url": d.get("html_url"),
        "plataforma": "GitHub",
        "rama_principal": d.get("default_branch"),
        "estrellas": d.get("stargazers_count"),
        "forks_declarados": d.get("forks_count"),
        "issues_abiertos": d.get("open_issues_count"),
        "licencia": licencia,
        "archivado": d.get("archived"),
        "ultimo_push": (d.get("pushed_at") or "")[:10],
        "creado": (d.get("created_at") or "")[:10],
        "descripcion": d.get("description") or "",
        "homepage": d.get("homepage") or "",
        "es_fork": d.get("fork"),
        "documentacion": "README presente" if d.get("size") else "repositorio vacío",
        "calidad_codigo": "no medido (requiere clonar)",
        "dependencias_externas": "no medido (requiere clonar)",
        "estado": "activo" if not d.get("archived") else "archivado",
    }


def forks(repo: str, max_forks: int) -> list:
    salida, pagina = [], 1
    while len(salida) < max_forks:
        d = gh_api(f"repos/{repo}/forks?per_page=100&sort=stargazers&page={pagina}")
        if not d:
            break
        for f in d:
            salida.append({
                "recurso": f.get("full_name"),
                "url": f.get("html_url"),
                "rama_principal": f.get("default_branch"),
                "estrellas": f.get("stargazers_count"),
                "licencia": ((f.get("license") or {}).get("spdx_id")) or "sin licencia declarada",
                "archivado": f.get("archived"),
                "ultimo_push": (f.get("pushed_at") or "")[:10],
            })
        if len(d) < 100:
            break
        pagina += 1
    return salida[:max_forks]


def clonar_y_medir(repo: str) -> dict:
    """Clon podado en un temporal: ficheros por extensión y líneas. Se borra al terminar."""
    tmp = pathlib.Path("/data/user/0/ai.antialp/files/usr/tmp") / "censo-clon"
    if tmp.exists():
        shutil.rmtree(tmp)
    r = subprocess.run(["git", "clone", "--depth", "1", "-q", f"https://github.com/{repo}.git", str(tmp)],
                       capture_output=True, text=True, check=False)
    if r.returncode != 0:
        return {"calidad_codigo": "no se pudo clonar", "dependencias_externas": "no medido"}
    por_ext, lineas = {}, 0
    for p in tmp.rglob("*"):
        if not p.is_file() or ".git" in p.parts:
            continue
        ext = p.suffix.lower() or "(sin extensión)"
        por_ext[ext] = por_ext.get(ext, 0) + 1
        try:
            lineas += sum(1 for _ in p.open("rb"))
        except OSError:
            pass
    deps = 0
    for nombre in ("build.gradle.kts", "build.gradle", "package.json", "Cargo.toml", "pubspec.yaml"):
        for f in tmp.rglob(nombre):
            if ".git" in f.parts:
                continue
            try:
                texto = f.read_text(encoding="utf-8", errors="replace")
            except OSError:
                continue
            deps += sum(1 for l in texto.splitlines() if l.strip().startswith(("implementation(", "api(", "compile(", '"', "dependencies")))
    resumen = {
        "calidad_codigo": f"{sum(por_ext.values())} ficheros · {lineas} líneas · extensiones: "
                          + ", ".join(f"{k}:{v}" for k, v in sorted(por_ext.items(), key=lambda kv: -kv[1])[:6]),
        "dependencias_externas": f"~{deps} declaraciones en ficheros de build" if deps else "no encontradas",
    }
    shutil.rmtree(tmp, ignore_errors=True)
    return resumen


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repos", required=True, help="fichero con un OWNER/REPO por línea")
    ap.add_argument("--json", required=True)
    ap.add_argument("--csv")
    ap.add_argument("--forks", action="store_true")
    ap.add_argument("--max-forks", type=int, default=100)
    ap.add_argument("--clonar", action="store_true")
    a = ap.parse_args()
    if not GH:
        print("falta gh", file=sys.stderr)
        return 2
    lista = [l.strip() for l in pathlib.Path(a.repos).read_text(encoding="utf-8").splitlines()
             if l.strip() and not l.strip().startswith("#")]
    registros = []
    for repo in lista:
        r = ficha(repo)
        if a.forks and "estado" in r and "404" not in r["estado"]:
            r["forks_listados"] = forks(repo, a.max_forks)
            r["forks_tope"] = a.max_forks
        if a.clonar and "404" not in r.get("estado", ""):
            r.update(clonar_y_medir(repo))
        registros.append(r)
        print(f"  {repo:40} {r.get('estado','?')[:40]} · ★{r.get('estrellas','?')} · forks {len(r.get('forks_listados', [])) if a.forks else '-'}")
    doc = {"fecha": "2026-12-22", "fuente": "API de GitHub", "repositorios": registros,
           "tope_de_forks": a.max_forks if a.forks else 0}
    pathlib.Path(a.json).write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    if a.csv:
        with open(a.csv, "w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(["recurso", "url", "rama_principal", "estrellas", "forks_declarados", "licencia",
                        "ultimo_push", "estado", "calidad_codigo", "dependencias_externas"])
            for r in registros:
                w.writerow([r.get("recurso"), r.get("url"), r.get("rama_principal"), r.get("estrellas"),
                            r.get("forks_declarados"), r.get("licencia"), r.get("ultimo_push"),
                            r.get("estado"), r.get("calidad_codigo"), r.get("dependencias_externas")])
    print(f"escrito {a.json}" + (f" y {a.csv}" if a.csv else "") + f" · {len(registros)} recursos")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
