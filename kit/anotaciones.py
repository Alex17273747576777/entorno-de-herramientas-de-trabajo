#!/usr/bin/env python3
"""anotaciones.py — por qué un job quedó `cancelled`, leído donde GitHub sí lo escribe.

Motivo de existir (G29): `steps: []` no identifica una causa. Un job puede quedar cancelado por
tres motivos distintos y con tres arreglos distintos:

  (a) concurrencia   — otro run del mismo `concurrency.group` lo sustituye. Correcto, no se toca.
  (b) plataforma     — el runner pedido no existe o no está soportado. Se cambia la etiqueta.
  (c) capacidad      — el runner no se pudo adquirir. `continue-on-error` o reintento.

El discriminante es la anotación del check-run. Los logs del job piden permiso de administración
y devuelven 401; las anotaciones se leen con el token fino.

Uso:
    python3 anotaciones.py <owner/repo> <run_id> [--json]
    python3 anotaciones.py --buscar <owner/repo> [n_runs]
"""
from __future__ import annotations

import json
import sys
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
API = "https://api.github.com"


def token() -> str:
    import tokens  # noqa: PLC0415
    return tokens.leer("github_fino")


def get(url: str) -> dict | list:
    req = urllib.request.Request(
        url,
        headers={
            "Authorization": "Bearer " + token(),
            "Accept": "application/vnd.github+json",
            "User-Agent": "kit-anotaciones",
        },
    )
    return json.load(urllib.request.urlopen(req, timeout=60))


def clasificar(mensaje: str) -> tuple[str, str]:
    """Devuelve (categoría, arreglo sugerido)."""
    m = mensaje.lower()
    if "capacity constraints" in m:
        return "(c) capacidad", "restricción de capacidad de macOS arm64: continue-on-error o esperar"
    if "not acquired by runner" in m:
        return "(c) capacidad", "runner no adquirido: reintento o continue-on-error"
    if "is not supported" in m or "not supported" in m:
        return "(b) plataforma", "el runner pedido no existe: cambiar de etiqueta"
    if "cancel" in m:
        return "(a) concurrencia", "otro run del mismo grupo: no requiere arreglo"
    return "(?)", "revisar a mano"


def jobs_del_run(repo: str, run_id: str) -> list[dict]:
    return get(f"{API}/repos/{repo}/actions/runs/{run_id}/jobs?per_page=100")["jobs"]


def anotaciones(check_run_url: str) -> list[dict]:
    try:
        return get(check_run_url + "/annotations")
    except urllib.error.HTTPError as e:
        return [{"annotation_level": "error", "message": f"(anotaciones no legibles: HTTP {e.code})"}]


def informe(repo: str, run_id: str) -> int:
    run = get(f"{API}/repos/{repo}/actions/runs/{run_id}")
    print(f"run    : {run_id} · {run['name']} · {run['conclusion'] or 'en curso'} · {run['head_sha'][:7]}")
    print(f"evento : {run['event']} · rama {run.get('head_branch')} · intento {run['run_attempt']}")
    print("concurr: se lee del YAML del workflow; si otro run del mismo grupo existe, aparece abajo")
    print()
    cancelados = 0
    for job in jobs_del_run(repo, run_id):
        if job["conclusion"] != "cancelled":
            continue
        cancelados += 1
        etiquetas = ",".join(l["name"] if isinstance(l, dict) else str(l) for l in (job.get("labels") or [])) or "(sin etiqueta)"
        print(f"job    : {job['name']}")
        print(f"  etiqueta : {etiquetas} · runner='{job.get('runner_name') or ''}' · pasos={len(job['steps'])}")
        print(f"  creado   : {job['created_at']}  terminado: {job['completed_at']}")
        an = anotaciones(job["check_run_url"])
        if not an:
            print("  anotación: (ninguna) → comprobar si otro run del grupo lo sustituyó")
            continue
        for a in an:
            cat, arreglo = clasificar(a.get("message", ""))
            print(f"  anotación [{a.get('annotation_level')}]: {a.get('message')}")
            print(f"  categoría : {cat} → {arreglo}")
        print()
    if cancelados == 0:
        print("  ningún job cancelado en este run.")
    return 0


def buscar(repo: str, n: int = 30) -> int:
    """Recorre los últimos runs y agrupa las causas de cancelación encontradas."""
    from collections import Counter  # noqa: PLC0415

    runs = get(f"{API}/repos/{repo}/actions/runs?per_page={n}")["workflow_runs"]
    causas: Counter = Counter()
    for r in runs:
        if r["conclusion"] not in ("cancelled", "failure"):
            continue
        for job in jobs_del_run(repo, r["id"]):
            if job["conclusion"] != "cancelled":
                continue
            for a in anotaciones(job["check_run_url"]):
                cat, _ = clasificar(a.get("message", ""))
                etiquetas = tuple(l["name"] if isinstance(l, dict) else str(l) for l in (job.get("labels") or []))
                causas[(etiquetas, cat, a.get("message", "")[:70])] += 1
    print(f"runs examinados: {len(runs)} · jobs cancelados con causa: {sum(causas.values())}")
    print()
    for (etiquetas, cat, msg), n_veces in causas.most_common():
        print(f"  {n_veces:>2}×  {','.join(etiquetas) or '(sin etiqueta)':<16} {cat:<14} {msg}")
    if not causas:
        print("  ninguna cancelación con anotación: revisar concurrencia")
    return 0


def main() -> int:
    args = sys.argv[1:]
    if len(args) >= 2 and args[0] == "--buscar":
        return buscar(args[1], int(args[2]) if len(args) > 2 else 30)
    if len(args) < 2:
        print(__doc__)
        return 2
    return informe(args[0], args[1])


if __name__ == "__main__":
    raise SystemExit(main())
