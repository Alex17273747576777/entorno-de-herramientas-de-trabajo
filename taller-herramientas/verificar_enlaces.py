#!/usr/bin/env python3
"""Verifica hoy todos los enlaces de las 70 fichas de la guía maestra de la-bandita-archivo.

- Los `owner/repo` se miden con la API de GitHub (vivo / archivado / borrado / error).
- Las URLs https se miden con una petición HEAD (código HTTP), salvo las de github.com,
  que se resuelven con el resultado del repo correspondiente para no gastar cuota.
- Escribe `_informes/enlaces-2026-12-13.json` y lista los enlaces muertos o dudosos.
"""
import glob
import json
import pathlib
import subprocess
import time
import urllib.error
import urllib.request

RAIZ = pathlib.Path(__file__).resolve().parents[1] / "la-bandita-archivo"
TOKEN = subprocess.run(["gh", "auth", "token"], capture_output=True, text=True, check=False).stdout.strip()


ESQUEMAS_PERMITIDOS = ("http://", "https://")


def _permitida(url: str) -> bool:
    """Solo http(s): una URL que venga de una ficha no puede colarse como file:// u otro esquema."""
    return url.startswith(ESQUEMAS_PERMITIDOS)


def api(url):
    if not _permitida(url):
        raise ValueError(f"esquema no permitido: {url[:40]}")
    req = urllib.request.Request(url, headers={
        "Authorization": f"Bearer {TOKEN}",
        "Accept": "application/vnd.github+json",
        "User-Agent": "Marea-AntiGem",
    })
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.load(r)


def http(url):
    """Código HTTP, con dos intentos. Un 403/429/451 no es «muerto»: es «no me dejó mirar»."""
    if not _permitida(url):
        return "esquema no permitido"
    ultimo = "error"
    for _ in range(2):
        for metodo in ("HEAD", "GET"):
            try:
                req = urllib.request.Request(url, method=metodo, headers={"User-Agent": "Mozilla/5.0 Marea"})
                with urllib.request.urlopen(req, timeout=15) as r:
                    return r.status
            except urllib.error.HTTPError as e:
                if e.code in (403, 429, 451):
                    return f"sin-medir {e.code}"
                if metodo == "HEAD" and e.code >= 400:
                    continue  # algunos servidores no contestan HEAD: se reintenta con GET
                return e.code
            except Exception as e:  # noqa: BLE001
                ultimo = f"error {type(e).__name__}"
        time.sleep(1)
    return ultimo


def main():
    fichas = sorted(glob.glob(str(RAIZ / "guia-maestra/datos/apps/*.json")))
    repos, urls = set(), set()

    def rec(o):
        if isinstance(o, dict):
            for v in o.values():
                rec(v)
        elif isinstance(o, list):
            for v in o:
                rec(v)
        elif isinstance(o, str) and o.startswith("http"):
            urls.add(o)

    for f in fichas:
        with open(f, encoding="utf-8") as fh:
            d = json.load(fh)
        if d.get("repo"):
            repos.add(d["repo"])
        rec(d)

    print(f"{len(fichas)} fichas · {len(repos)} repos · {len(urls)} URLs", flush=True)
    informe = {"fecha": "2026-12-13", "fichas": len(fichas), "repos": {}, "urls": {}}

    for r in sorted(repos):
        try:
            d = api(f"https://api.github.com/repos/{r}")
            informe["repos"][r] = "archivado" if d.get("archived") else "vivo"
        except urllib.error.HTTPError as e:
            informe["repos"][r] = "borrado" if e.code == 404 else f"error {e.code}"
        except Exception as e:  # noqa: BLE001
            informe["repos"][r] = f"error {type(e).__name__}"
        print("repo", r, informe["repos"][r], flush=True)

    for u in sorted(urls):
        if "github.com" in u:
            partes = u.split("github.com/")[1].split("/")
            if len(partes) >= 2 and f"{partes[0]}/{partes[1]}" in informe["repos"]:
                informe["urls"][u] = informe["repos"][f"{partes[0]}/{partes[1]}"]
                continue
        informe["urls"][u] = http(u)
        print("url", u[:70], informe["urls"][u], flush=True)

    salida = pathlib.Path(__file__).resolve().parents[1] / "_informes" / "enlaces-2026-12-13.json"
    salida.write_text(json.dumps(informe, ensure_ascii=False, indent=1), encoding="utf-8")
    todos = {**informe["repos"], **informe["urls"]}
    malos = [k for k, v in todos.items()
             if not (v in ("vivo", 200, 301, 302) or str(v).startswith("sin-medir"))]
    sin_medir = [(k, v) for k, v in todos.items() if str(v).startswith("sin-medir")]
    print(f"INFORME en {salida}")
    print(f"muertos o dudosos: {len(malos)} · sin medir (403/429/451): {len(sin_medir)}")
    for m in malos[:40]:
        print("  ✗", m, "→", todos[m])
    for m, v in sin_medir[:10]:
        print("  ~", m, "→", v, "(no se pudo mirar, no es que no exista)")


if __name__ == "__main__":
    main()
