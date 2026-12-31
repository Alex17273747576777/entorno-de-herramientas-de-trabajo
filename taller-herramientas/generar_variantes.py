#!/usr/bin/env python3
"""generar_variantes.py · crea las tres variantes de una publicación, adaptándose a su contenido.

Qué hace : lee una publicación y genera:
             -META.md    · cero enlaces (política de Meta) + sección de compartir generada con
                           los nombres de los dominios que ESA pieza citaba, recortada al tope
                           medido de la plataforma si hace falta (recortar_meta.py).
             -PRIVADA.md · solo los enlaces de confianza (SEGURO) del clasificador; el resto
                           se citan por nombre, con nota de cuántos quedaron fuera.
           La pública es el original: no se toca.
Qué no hace: no copia una plantilla fija: cada variante se calcula del texto de la pieza.
           No imprime secretos. No modifica la original.
Uso: generar_variantes.py PIEZA.md [--forzar]
"""
import argparse
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from clasificar_enlaces_meta import clasifica
from recortar_meta import INICIO_CIERRE, recortar
from validar_publicacion import validar

URL = re.compile(r"https?://[^\s)\]>\"'`]+")


def nombre(u: str) -> str:
    return re.sub(r"^https?://(www\.)?", "", u).rstrip(".,;:")


def seccion_sin_enlaces(dominios: list[str]) -> str:
    lista = ", ".join(sorted(set(dominios))) if dominios else "ninguno"
    return (f"## 📤 Compartir sin enlaces\n\n"
            f"Versión sin enlaces para Meta. Recursos por nombre: {lista}. "
            f"Búscalos en tu buscador; la lista completa está en las versiones privada y pública.")



NOMBRES_DOMINIO = {
    "github.io": "GitHub Pages", "github.com": "GitHub", "gitlab.com": "GitLab", "codeberg.org": "Codeberg",
    "f-droid.org": "F-Droid", "wikidata.org": "Wikidata", "musicbrainz.org": "MusicBrainz",
    "developer.mozilla.org": "MDN", "python.org": "Python", "fmhy.net": "FMHY",
    "dispatchers.io": "el hilo de entrada/salida", "dispatchers.main": "el hilo principal",
    "android.com": "Android", "google.com": "Google", "youtube.com": "YouTube",
    "reddit.com": "Reddit", "discord.gg": "Discord", "discord.com": "Discord",
    "theindex.moe": "The Index", "wotaku.wiki": "Wotaku", "everythingmoe.com": "EverythingMoe",
    "privateers.wiki": "Privateers", "thewiki.moe": "The Wiki", "rentry.org": "Rentry", "rentry.co": "Rentry",
    "itch.io": "Itch", "archive.org": "Internet Archive", "kagi.com": "Kagi", "api.github.com": "la API de GitHub",
    "ooh.directory": "Ooh Directory", "indieblog.page": "IndieBlog", "theindex.fyi": "The Index",
    "forumdirectory.com": "Forum Directory", "ibiblio.org": "ibiblio", "deletedcity.net": "Deleted City",
    "href.cool": "href.cool", "ossinsight.io": "OSS Insight", "libhunt.com": "LibHunt", "bestofjs.org": "Best of JS",
    "opensustain.tech": "OpenSustain", "git.news": "Git News", "disroot.org": "Disroot", "riseup.net": "Riseup",
    "tchncs.de": "Tchncs", "systemli.org": "Systemli", "nolog.cz": "Nolog", "sr.ht": "sourcehut",
}


def neutraliza_dominios(texto: str) -> str:
    """En las versiones Meta, ningún token con forma de dominio (aunque no lleve https://):
    Meta puede convertirlos en enlace y retirarlos. Se sustituyen por su nombre llano."""
    texto = texto.replace("Dispatchers.IO", "el hilo de entrada/salida").replace("Dispatchers.Main", "el hilo principal")
    patron = re.compile(r"\b(\w+(?:\.\w+)*)\.(?:io|com|org|net|dev|app|moe|wiki|xyz|store|gg|tv|me|co)\b", re.IGNORECASE)

    def rep(m):
        completo = m.group(0).lower()
        if completo in NOMBRES_DOMINIO:
            return NOMBRES_DOMINIO[completo]
        etiqueta = completo.split(".")[0]
        return etiqueta[:1].upper() + etiqueta[1:]
    return patron.sub(rep, texto)


def tiempo_lectura(texto: str) -> str:
    """Línea de tiempo de lectura atenta: ~200 palabras/min español, ~5,8 car/palabra."""
    palabras = max(1, len(texto) // 6)
    minutos = max(1, round(palabras / 200))
    return f"⏱️ Tiempo estimado de lectura atenta: {minutos}–{minutos + 3} minutos"


def anotar_tiempo(texto: str) -> str:
    """Pone (o actualiza) la línea de tiempo de lectura justo debajo del título."""
    linea = tiempo_lectura(texto)
    if re.search(r"^⏱️ Tiempo estimado de lectura atenta:.*$", texto, re.MULTILINE):
        return re.sub(r"^⏱️ Tiempo estimado de lectura atenta:.*$", linea, texto, count=1, flags=re.MULTILINE)
    m = re.search(r"^# .+\n", texto, re.MULTILINE)
    if not m:
        return texto
    return texto[:m.end()] + "\n" + linea + "\n" + texto[m.end():]


PALABRAS_VACIAS = {"una", "un", "el", "la", "los", "las", "de", "del", "y", "o", "en", "para", "por",
                   "que", "con", "sin", "al", "lo", "su", "sus", "más", "como", "es", "son", "tu"}


def hashtags(texto: str) -> str:
    """Hashtags dinámicos de la pieza: del título (palabras útiles) + los de la casa."""
    import unicodedata
    m = re.search(r"^# .+$", texto, re.MULTILINE)
    titulo = m.group(0) if m else texto[:200]
    palabras = re.findall(r"[A-Za-zÁÉÍÓÚÑáéíóúñ0-9]{4,}", titulo)
    etiquetas = ["#LaBandita", "#SoftwareLibre"]
    vistos = {e.lower() for e in etiquetas}
    for w in palabras:
        w = "".join(c for c in unicodedata.normalize("NFD", w.lower()) if unicodedata.category(c) != "Mn")
        if w in PALABRAS_VACIAS or len(w) < 5:
            continue
        tag = "#" + w
        if tag not in vistos:
            etiquetas.append(tag)
            vistos.add(tag)
        if len(etiquetas) >= 8:
            break
    return " ".join(etiquetas)


def rehacer_mapa(texto: str) -> str:
    """Tras recortar, el mapa se regenera con las secciones que de verdad quedan (máx 12)."""
    titulos = re.findall(r"^## (.+)$", texto, re.MULTILINE)
    lineas = ["⚡ En una página"] + [t for t in titulos if "En una página" not in t][:11]
    arbol = "\n".join(("├── " if i < len(lineas) - 1 else "└── ") + t for i, t in enumerate(lineas))
    return re.sub(r"🗺️[^\n]*\n.*?\n\n", f"🗺️ Mapa de esta guía\n\n{arbol}\n\n", texto, count=1, flags=re.DOTALL)


def _sin_nota_recorte(texto: str) -> str:
    """Quita la nota de recorte que recortar() añadió al final (si la hay).

    recortar() no cuenta su propia nota al medir el tope, así que la nota puede
    empujar el resultado por encima de 48.000; el bucle antiguo volvía a llamar
    a recortar() con la nota ya dentro del cierre y cada llamada añadía otra
    nota (03/08: 2 notas; 01: 5 notas perdiendo una sección por nota). Sin la
    nota anterior delante, cada pasada recorta de verdad y al final va UNA."""
    i = texto.find("\n\n**Nota de recorte para Meta (15-dic):**")
    return texto[:i] if i >= 0 else texto


def _nota_recorte(quitadas: list[str]) -> str:
    """La misma nota que añade recortar_meta.recortar, en un solo párrafo.

    Cada partida se aplana a una línea: la partida de párrafo de recortar()
    puede traer saltos de línea y, tal cual, fabricaba un falso titular
    «# La Bandita …» dentro de la nota (pieza 01)."""
    partes = " · ".join(re.sub(r"\s+", " ", q).strip().rstrip(".:") for q in quitadas)
    return ("\n\n**Nota de recorte para Meta (15-dic):** esta versión se recortó al límite medido de la "
            "plataforma (~49.166 caracteres; Meta cortó la entrada ahí). Se omitieron partes del cuerpo: "
            + partes +
            ". El cierre completo (firma, meme, notas) se conserva. La versión íntegra está en la pública "
            "y en la privada.\n")


def _recortar_parrafo_final(texto: str) -> tuple[str, str] | None:
    """Quita el último párrafo del cuerpo (antes del cierre): (texto, partida) o None.

    Para excesos pequeños (la nota o el mapa rehecho): recortar() borraría la
    última parte ENTERA —en la 10, justo la recién ganada «La Bandita 164»—
    para arreglar ~68 caracteres; cortar el párrafo final deja el titular y
    el resto de la parte intactos. Solo se lleva un titular cuando ya quedó
    suelto (sin contenido); si trae contenido en el mismo bloque, devuelve
    None y recorta recortar() entero."""
    m = INICIO_CIERRE.search(texto)
    if not m:
        return None
    cuerpo, cierre = texto[:m.start()].rstrip(), texto[m.start():]
    while True:
        i = cuerpo.rfind("\n\n")
        if i < 0:
            return None
        parrafo = cuerpo[i + 2:].strip()
        if parrafo == "---":  # separador suelto: se quita y se sigue pelando
            cuerpo = cuerpo[:i].rstrip()
            continue
        break
    if not parrafo:
        return None
    if parrafo.startswith("#"):
        # titular suelto (su sección ya se peló hasta dejar solo el titular):
        # se lleva el titular; un titular CON contenido en el mismo bloque, no
        if "\n" in parrafo:
            return None
        partida = parrafo
    else:
        partida = "…" + re.sub(r"\s+", " ", parrafo)[:50]
    cuerpo = cuerpo[:i].rstrip()
    if cuerpo.endswith("---"):
        cuerpo = cuerpo[:-3].rstrip()
    return cuerpo + "\n\n" + cierre, partida


def _ajustar_meta(meta: str) -> tuple[str, list[str]]:
    """Deja la META ≤48.000 con UNA sola nota de recorte y el mapa ya rehecho.

    Orden correcto: recortar → quitar su nota → rehacer el mapa → añadir una
    sola nota consolidada → medir. Antes el mapa se rehacía DESPUÉS de medir
    (+197 car. en la 10: 47.871 → 48.068 ROJA) y el bucle re-recortaba con la
    nota dentro, duplicándola. Si aún sobra, se pela el párrafo final del
    cuerpo antes de borrar otra parte entera."""
    meta, quitadas = recortar(meta)
    quitadas = list(quitadas)
    candidato = meta
    for _ in range(200):
        meta = _sin_nota_recorte(meta)
        if quitadas:
            meta = rehacer_mapa(meta)
            candidato = meta + _nota_recorte(quitadas)
        else:
            candidato = meta
        if len(candidato) <= 48000:
            return candidato, quitadas
        cortado = _recortar_parrafo_final(meta)
        if cortado is not None:
            meta, partida = cortado
            # peladas seguidas = un solo corte de cola: una sola partida «…»
            if not (quitadas and quitadas[-1].startswith("…")):
                quitadas.append(partida)
            continue
        meta, mas = recortar(meta)
        if not mas:
            return candidato, quitadas
        quitadas += mas
    return candidato, quitadas


def generar(pieza: pathlib.Path, forzar: bool) -> int:
    texto = pieza.read_text(encoding="utf-8")
    urls = sorted({u for u in URL.findall(texto)})
    categorias = {u: clasifica(u)[0] for u in urls}
    meta_f = pieza.with_name(pieza.stem + "-META.md")
    priv_f = pieza.with_name(pieza.stem + "-PRIVADA.md")
    if (meta_f.exists() or priv_f.exists()) and not forzar:
        print(f"  {pieza.name}: ya existen variantes (usa --forzar para regenerarlas)")
        return 0

    # META: quitar todos los enlaces y neutralizar tokens con forma de dominio
    dominios = [nombre(u) for u in urls]
    meta = URL.sub(lambda m: nombre(m.group(0)), texto)
    meta = neutraliza_dominios(meta)
    meta = re.sub(r"^## (?:🔗 Enlaces|📤 Compartir sin enlaces)\n.*?(?=^## |\n---|\Z)",
                  seccion_sin_enlaces(dominios), meta, flags=re.DOTALL | re.MULTILINE)
    meta = meta.replace("└── 🔗 Enlaces", "└── 📤 Compartir sin enlaces")
    meta = re.sub(r"★(\d[\d.,]*)", r"\1 estrellas", meta)
    meta = neutraliza_dominios(meta)  # pasada final: la sección de compartir también
    meta = meta.rstrip() + "\n\n" + hashtags(texto) + "\n"
    meta = re.sub(r"^(.+)$", r"\1", meta, flags=re.MULTILINE)
    meta = meta.replace("# Publicación ", "# Publicación ", 1)
    # nota + mapa dentro del presupuesto y una sola nota (ver _ajustar_meta)
    meta, quitadas = _ajustar_meta(meta)
    meta_f.write_text(meta, encoding="utf-8")

    # PRIVADA: solo confianza
    def rep(m):
        u = m.group(0)
        return u if categorias.get(u) == "SEGURO" else nombre(u)
    fuera = [u for u, c in categorias.items() if c != "SEGURO"]
    priv = URL.sub(rep, texto)
    priv += (f"\n\n**Nota de la versión privada (15-dic):** {len(fuera)} enlace(s) se citan por nombre "
             f"por no ser fuente oficial; la lista completa está en la versión pública.\n")
    priv_f.write_text(priv, encoding="utf-8")

    # verificación
    for f, minimo, maximo in ((meta_f, 0, 48000), (priv_f, 40000, 84000)):
        t = f.read_text(encoding="utf-8")
        fallos = validar(t, "archivo", minimo=minimo, maximo=maximo) if minimo else validar(t, "archivo", maximo=maximo)
        n = len(URL.findall(re.sub(r"```.*?```", "", t, flags=re.DOTALL)))
        print(f"  {f.name:48s} {len(t):6d} car. · {n:3d} URLs · "
              + ("VERDE" if not fallos else "ROJO: " + fallos[0][:60])
              + (f" · recortadas {len(quitadas)} partes" if quitadas else ""))
    return 0


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("pieza")
    ap.add_argument("--forzar", action="store_true")
    a = ap.parse_args()
    return generar(pathlib.Path(a.pieza), a.forzar)


if __name__ == "__main__":
    sys.exit(main())
