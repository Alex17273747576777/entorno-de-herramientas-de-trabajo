#!/usr/bin/env python3
"""clasificar_enlaces_meta.py · categoriza enlaces por riesgo frente a las políticas de Meta.

Qué hace : extrae todas las URLs de una carpeta (o fichero), las clasifica por dominio en
           SEGURO / REVISAR / ALTO RIESGO y, con --vivo, comprueba en paralelo que respondan.
Qué no hace: no es el veredicto de Facebook. Es una clasificación heurística basada en la
           política de propiedad intelectual de Meta leída el 2026-12-15 («se retira lo que
           comparte, promueve o facilita la infracción de derechos de autor» y los enlaces
           fuera de plataforma a sitios de falsificaciones) más las prácticas habituales.

Categorías:
  SEGURO     fuente oficial del proyecto o del dato (GitHub, F-Droid, Wikidata, MusicBrainz, MDN…)
  REVISAR    comunidad, foro, invitación, archivo o contenido mixto (puede tener material no autorizado)
  ALTO RIESGO agregadores que enlazan a contenido no autorizado, enlaces de descarga directa
             (.apk .exe .zip .torrent), acortadores y http:// sin cifrar
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
import urllib.parse

SEGURO = ("github.com", "gitlab.com", "codeberg.org", "f-droid.org", "wikidata.org", "musicbrainz.org",
          "developer.mozilla.org", "python.org", "nodejs.org", "kotlinlang.org", "docs.gradle.org",
          "developer.android.com", "api.github.com", "raw.githubusercontent.com", "fsf.org",
          "creativecommons.org", "gnu.org", "go.dev", "rust-lang.org", "jetbrains.com", "antigem.github.io")
REVISAR = ("reddit.com", "discord.gg", "discord.com", "youtube.com", "archive.org", "itch.io",
           "theuselessweb.com", "boredbutton.com", "cloudhiker.net", "wiby.me", "ooh.directory",
           "indieblog.page", "kagi.com", "trackawesomelist.com", "libhunt.com", "bestofjs.org",
           "ossinsight.io", "sr.ht", "opensustain.tech", "git.news", "disroot.org", "riseup.net",
           "tchncs.de", "systemli.org", "nolog.cz", "start.me", "hypestat.com", "cutestat.com",
           "saasdiscovery.com", "nosignups.net", "forumdirectory.com", "theindex.fyi", "ibiblio.org",
           "deletedcity.net", "geocities.restorativland.org", "404pagefound.com", "href.cool",
           "nationalarchives.gov.uk", "archive-it.org", "onemillionscreenshots.com",
           "singleservingsites.cool", "clone-wars", "opensustain.tech", "meta.miraheze.org",
           "wikistats.wmcloud.org", "awesomelists.calvinjeng.io", "reddit.com", "wispydocs.pages.dev",
           "justindex.cc", "projectjust.xyz")
ALTO = ("fmhy.net", "rentry.org", "rentry.co", "privateers.wiki", "theindex.moe", "everythingmoe.com",
        "wotaku.wiki", "ripped.guide", "cs.rin.ru", "pgames", "thewiki.moe", "unapothecary.neocities.org",
        "mw.rat.bz")
DESCARGA = re.compile(r"\.(apk|exe|msi|zip|rar|7z|torrent|dmg|iso)(\?|$)", re.IGNORECASE)
ACORTADOR = ("bit.ly", "tinyurl.com", "t.co", "goo.gl", "cutt.ly", "is.gd")


def clasifica(url: str) -> tuple[str, str]:
    u = urllib.parse.urlparse(url)
    host = (u.hostname or "").lower()
    if DESCARGA.search(url):
        return "ALTO RIESGO", "descarga directa de binario"
    if any(host == a or host.endswith("." + a) for a in ACORTADOR):
        return "REVISAR", "acortador (destino oculto)"
    if u.scheme != "https":
        return "REVISAR", "sin cifrar (http)"
    if any(host == a or host.endswith("." + a) for a in ALTO):
        return "ALTO RIESGO", "agregador de contenido no autorizado"
    if any(host == a or host.endswith("." + a) for a in SEGURO):
        return "SEGURO", "fuente oficial"
    if any(host == a or host.endswith("." + a) for a in REVISAR):
        return "REVISAR", "comunidad / archivo / contenido mixto"
    return "REVISAR", "dominio desconocido: comprobar"


def extrae(texto: str) -> set[str]:
    return {u.rstrip(".,;:`") for u in re.findall(r"https?://[^\s)\]>\"'`]+", texto)}


def vivo(url: str) -> str:
    try:
        r = subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", "--max-time", "12",
                            "-L", "-A", "Mozilla/5.0 Marea", url], capture_output=True, text=True, timeout=20, check=False)
        return r.stdout or "000"
    except Exception:  # noqa: BLE001
        return "000"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("ruta")
    ap.add_argument("--vivo", action="store_true")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()
    ruta = pathlib.Path(a.ruta)
    ficheros = sorted(ruta.glob("*.md")) if ruta.is_dir() else [ruta]
    informe = {}
    for f in ficheros:
        if "comentario" in f.name:
            continue
        urls = sorted(extrae(f.read_text(encoding="utf-8")))
        filas = []
        for u in urls:
            cat, motivo = clasifica(u)
            fila = {"url": u, "categoria": cat, "motivo": motivo}
            if a.vivo:
                fila["http"] = vivo(u)
            filas.append(fila)
        informe[f.name] = filas
        c = {}
        for fila in filas:
            c[fila["categoria"]] = c.get(fila["categoria"], 0) + 1
        print(f"  {f.name:40s} {sum(c.values()):3d} URLs  " + "  ".join(f"{k}:{v}" for k, v in sorted(c.items())))
        for fila in filas:
            if fila["categoria"] == "ALTO RIESGO":
                print(f"       ⚠ {fila['url'][:80]} · {fila['motivo']}" + (f" · HTTP {fila['http']}" if 'http' in fila else ""))
    if a.json:
        salida = pathlib.Path(__file__).resolve().parents[1] / "_informes" / "enlaces-meta.json"
        salida.write_text(json.dumps(informe, ensure_ascii=False, indent=1), encoding="utf-8")
        print("  JSON:", salida)
    return 0


if __name__ == "__main__":
    sys.exit(main())
