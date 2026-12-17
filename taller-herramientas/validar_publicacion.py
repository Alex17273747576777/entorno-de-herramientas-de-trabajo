#!/usr/bin/env python3
"""validar_publicacion.py · el molde de La Bandita, ejecutado.

Qué hace : valida una publicación (o parte de ella) contra el molde mejorado y
           devuelve 0 solo si pasa todas las comprobaciones; si no, 1 y dice cuál.
Qué no hace: no reescribe la pieza ni juzga su contenido; comprueba forma y honestidad.

Comprobaciones (cada una se mide, no se supone):
  C1  cabecera: «Publicación NN» con NN de dos dígitos y una fecha de corte en palabras.
  C2  mapa de la guía (🗺️) presente con 5 a 12 secciones.
  C3  «En una página» presente.
  C4  FAQ: entre 6 y 12 preguntas.
  C5  firma textual exacta: «La Bandita informa a partir de fuentes fechadas.»
  C6  el meme va antes de la firma.
  C7  remate propio después de la firma.
  C8  fichas: todo «★N» va acompañado de URL, versión con fecha y licencia en su misma ficha.
  C9  sin superlativos prohibidos ni autoridad vacía.
  C10 sin promesas de vigilancia sin mecanismo («te avisaré», «estaré pendiente»).
  C11 enlaces: toda URL del cuerpo aparece en la sección de enlaces y viceversa.
  C12 longitud dentro del tope de la plataforma (WhatsApp 63.000 por defecto).
  C13 sin meta-comentarios del proceso («aquí va un dato importante»).
"""
import json
import pathlib
import re
import sys

FIRMA = "La Bandita informa a partir de fuentes fechadas."
PROHIBIDAS = re.compile(
    r"\b(la mejor para todos|imprescindible|100% segur|todo el mundo sabe|según expertos|revolucionari|"
    r"sin precedentes|game changer|el único que necesitas|nadie te cuenta|lo que no quieren que sepas)\b",
    re.IGNORECASE,
)
PROMESAS = re.compile(r"\b(te avisaré|estaré pendiente|te mantendré informad|prometo vigilar)\b", re.IGNORECASE)
META = re.compile(r"\b(aquí va|como te decía|en este punto del proceso|nota del modelo|he generado)\b", re.IGNORECASE)
MESES = r"(enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre)"
FECHA = re.compile(r"\b\d{1,2} de " + MESES + r" de \d{4}\b", re.IGNORECASE)


def validar(texto: str, plataforma: str = "archivo", minimo: int | None = None, maximo: int = 84000) -> list[str]:
    """Devuelve la lista de fallos (vacía = pieza válida)."""
    fallos: list[str] = []

    # C1 cabecera
    m = re.search(r"Publicación\s+(\d+)", texto)
    if not m:
        fallos.append("C1: falta la cabecera «Publicación NN»")
    elif len(m.group(1)) != 2:
        fallos.append(f"C1: el número {m.group(1)} no tiene dos dígitos")
    if not FECHA.search(texto[:400]):
        fallos.append("C1: falta la fecha de corte en palabras en la cabecera")

    # C2 mapa
    mapa = re.search(r"🗺️[^\n]*\n(.*?)(?:\n\n|\Z)", texto, re.DOTALL)
    if not mapa:
        fallos.append("C2: falta el mapa de la guía (🗺️)")
    else:
        secciones = re.findall(r"[├└]──\s*(.+)", mapa.group(1))
        if not 5 <= len(secciones) <= 12:
            fallos.append(f"C2: el mapa tiene {len(secciones)} secciones (se exigen 5 a 12)")
        # C2b: el mapa no promete secciones que no existen (desobediencia silenciosa)
        solo_titulos = " ".join(re.findall(r"^#{1,6}\s*(.+)$", texto, re.MULTILINE)).lower()
        titulos = re.sub(r"[^\wáéíóúñü ]", " ", solo_titulos)
        for s in secciones:
            limpio = re.sub(r"[^\wáéíóúñü ]", " ", s.lower()).strip()
            palabras = [p for p in limpio.split() if len(p) > 2]
            # normalización de plurales: «licencias» casa con «licencia» (mismo lema)
            def base(p):
                return p[:-1] if len(p) > 4 and p.endswith("s") else p
            if palabras and not all(base(p) in titulos for p in palabras):
                fallos.append(f"C2b: el mapa promete «{s.strip()}» y no hay sección con ese título")
                break

    # C3 en una página
    if "En una página" not in texto and "⚡ En una página" not in texto:
        fallos.append("C3: falta la sección «En una página»")

    # C4 FAQ (solo la sección de preguntas frecuentes, no el documento entero)
    sec_faq = re.search(r"^#{1,6}[^\n]*[Pp]reguntas frecuentes[^\n]*\n(.*?)(?=^#{1,6} |\Z)", texto, re.DOTALL | re.MULTILINE)
    if not sec_faq:
        fallos.append("C4: falta la sección de preguntas frecuentes")
    else:
        n = len(re.findall(r"\?\s*(\*\*)?\s*$|^\*\*.*\?\*\*", sec_faq.group(1), re.MULTILINE))
        if not 6 <= n <= 12:
            fallos.append(f"C4: {n} preguntas en FAQ (se exigen 6 a 12)")

    # C5 firma
    if FIRMA not in texto:
        fallos.append("C5: falta la firma textual exacta")
        pos_firma = -1
    else:
        pos_firma = texto.index(FIRMA)

    # C6 meme antes de la firma
    meme = re.search(r"^\s*[—-]\s*¿?.*\n\s*[—-]\s*.*$", texto[:pos_firma] if pos_firma > 0 else texto, re.MULTILINE)
    if not meme:
        fallos.append("C6: no se encontró el meme de dos líneas antes de la firma")

    # C7 remate después de la firma
    if pos_firma > 0:
        resto = texto[pos_firma + len(FIRMA):].strip()
        if len(resto) < 20:
            fallos.append("C7: falta el remate propio después de la firma")

    # C8 fichas: cada ★N, en SU MISMA línea, con URL y versión fechada y licencia
    for mstar in re.finditer(r"★\d", texto):
        ini = texto.rfind("\n", 0, mstar.start()) + 1
        fin = texto.find("\n", mstar.end())
        ventana = texto[ini: fin if fin != -1 else None]
        if "http" not in ventana or not re.search(r"\((\d{1,2}[- ][A-Za-z0-9]{2,10})\)|\b\d{4}-\d{2}-\d{2}\b", ventana):
            fallos.append("C8: hay un ★N sin URL o sin versión con fecha en su ficha")
            break
        if not re.search(r"licencia|GPL|MIT|Apache|AGPL|MPL|BSD|propietari|sin licencia", ventana, re.IGNORECASE):
            fallos.append("C8: hay un ★N sin licencia en su ficha")
            break

    # C9 prohibidas
    for m in PROHIBIDAS.finditer(texto):
        fallos.append(f"C9: expresión prohibida «{m.group(0)}»")
        break

    # C10 promesas
    m = PROMESAS.search(texto)
    if m:
        fallos.append(f"C10: promesa de vigilancia sin mecanismo «{m.group(0)}»")

    # C11 enlaces: cuerpo vs sección (se busca el ENCABEZADO, no el «🔗 Enlaces» del mapa).
    # Las URLs dentro de bloques de código son ejemplos, no citas: no cuentan.
    texto_sin_codigo = re.sub(r"```.*?```", "", texto, flags=re.DOTALL)
    cuerpo_urls = set(re.findall(r"https?://[^\s)\]>\"'`]+", texto_sin_codigo))
    seccion = re.search(r"^#{1,6}[^\n]*Enlaces[^\n]*\n(.*)", texto, re.DOTALL | re.MULTILINE)
    if seccion:
        enlaces_urls = set(re.findall(r"https?://[^\s)\]>\"'`]+", seccion.group(1)))
        en_cuerpo = {u.rstrip(".,;:") for u in cuerpo_urls}
        en_lista = {u.rstrip(".,;:") for u in enlaces_urls}
        if en_cuerpo - en_lista:
            fallos.append(f"C11: {len(en_cuerpo - en_lista)} URL del cuerpo no están en la sección de enlaces")
        if en_lista - en_cuerpo:
            fallos.append(f"C11: {len(en_lista - en_cuerpo)} URL de la sección de enlaces no están en el cuerpo")
    elif cuerpo_urls:
        fallos.append("C11: hay URLs pero no hay sección de enlaces")

    # C12 máximo de la casa · C16 rango de plataforma (solo si se nombra)
    n = len(texto)
    if n > maximo:
        fallos.append(f"C12: {n} caracteres superan el máximo de la casa ({maximo})")
    tramo = {"whatsapp": (50000, 84000), "facebook": (50000, 65000)}.get(plataforma)
    if tramo:
        if n > tramo[1]:
            fallos.append(f"C16: {n} caracteres superan el máximo de {plataforma} ({tramo[1]}): parte la pieza")
        elif n < tramo[0]:
            fallos.append(f"C16: {n} caracteres no llegan al mínimo de {plataforma} ({tramo[0]})")

    # C14 mínimo de la casa (solo si se pide: la regla es de publicación, no de forma)
    if minimo and n < minimo:
        fallos.append(f"C14: {n} caracteres, por debajo del mínimo de la casa ({minimo})")

    # C17 las secciones nuevas obligatorias del molde (2026-12-15)
    for sec in ("Lo que se probó", "Veredicto", "Huecos declarados", "Actualización"):
        if not re.search(r"^#{1,6}\s*[^\n]*" + sec, texto, re.MULTILINE | re.IGNORECASE):
            fallos.append(f"C17: falta la sección obligatoria «{sec}»")

    # C22 versiones Meta (llevan la SECCIÓN «Compartir sin enlaces»): ningún token con forma
    # de dominio, porque Meta puede convertirlo en enlace y retirar la entrada.
    if re.search(r"^##\s*📤 Compartir sin enlaces", texto, re.MULTILINE):
        m = re.search(r"\b\w+(?:\.\w+)*\.(?:io|com|org|net|dev|app|moe|wiki|xyz|store|gg|tv|me|co)\b",
                      texto, re.IGNORECASE)
        if m:
            fallos.append(f"C22: token con forma de dominio en versión Meta: «{m.group(0)}»")

    # C13 meta
    m = META.search(texto)
    if m:
        fallos.append(f"C13: meta-comentario del proceso «{m.group(0)}»")

    # C15 notas al pie: las notas de cierre (del corte, corrección, verificación, pendiente,
    # mudanza) llevan fecha; las notas sueltas del cuerpo no son notas al pie.
    for nota in re.findall(r"^\*\*Nota (?:del corte|de corrección|de verificación|de mudanza|pendiente)[^\n]*", texto, re.MULTILINE):
        if not re.search(r"\d{1,2}[- ]\w{3}|\d{4}-\d{2}-\d{2}|de \w+ de \d{4}", nota):
            fallos.append(f"C15: nota al pie sin fecha: «{nota[:60]}…»")
            break

    return fallos


def main(argv: list[str]) -> int:
    as_json = "--json" in argv
    argv = [a for a in argv if a != "--json"]
    minimo, maximo = 50000, 84000
    if "--minimo" in argv:
        i = argv.index("--minimo"); minimo = int(argv[i + 1]); del argv[i:i + 2]
    if "--maximo" in argv:
        i = argv.index("--maximo"); maximo = int(argv[i + 1]); del argv[i:i + 2]
    if not argv:
        print("uso: validar_publicacion.py <pieza.md> [whatsapp|facebook|archivo] [--minimo N] [--maximo N] [--json]")
        return 2
    ruta = pathlib.Path(argv[0])
    if not ruta.exists():
        print(f"no existe: {ruta}")
        return 2
    plataforma = argv[1] if len(argv) > 1 else "archivo"
    texto = ruta.read_text(encoding="utf-8")
    fallos = validar(texto, plataforma, minimo=minimo, maximo=maximo)
    if as_json:
        print(json.dumps({"pieza": ruta.name, "caracteres": len(texto), "plataforma": plataforma,
                          "estado": "VERDE" if not fallos else "ROJO", "fallos": fallos},
                         ensure_ascii=False, indent=1))
        return 0 if not fallos else 1
    print(f"{ruta.name}: {len(texto)} caracteres · plataforma {plataforma}")
    if not fallos:
        print("VERDE: todas las comprobaciones del molde pasan")
        return 0
    for f in fallos:
        print("  ROJO ", f)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
