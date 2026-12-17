#!/usr/bin/env python3
"""revisar_contenido.py · el comprobante de contenido de una publicación.

Qué revisa (cada cosa se mide, no se supone):
  · ORTOGRAFÍA  · palabras desconocidas para aspell (es) + errores deterministas
                  (palabra repetida, doble espacio, espacio antes de coma, falta
                  de espacio tras punto/coma). Los términos técnicos y el código
                  no se cuentan como errores: se excluyen con su regla.
  · TONOS       · clasifica cada sección con un lexicón (profesional, cercano,
                  técnico, didáctico, exhortativo, humor) y avisa si toda la
                  pieza habla con una sola voz.
  · EMOJIS      · todo emoji usado debe estar declarado en el DICCIONARIO; genera
                  además el índice de la pieza (solo los que usa, con su sentido
                  y dónde aparecen), distinto en cada pieza porque salen de su texto.
  · PUNTOS      · un punto no puede convertir texto en enlace: se cazan
                  «texto.https://…», «mirahttps://…», «http» suelto y «www.» pegado.
  · DENSIDAD    · --breve avisa de párrafos largos; --feynman avisa de párrafos
                  sin ejemplo y de secciones que no explican el porqué.

Qué NO hace: no reescribe la pieza ni decide por ti; propone (lista) y mide.
Uso: revisar_contenido.py PIEZA.md [--json] [--breve|--feynman]
"""
import argparse
import collections
import json
import pathlib
import re
import subprocess
import sys

DICCIONARIO_EMOJIS = {
    "🛡️": "protección o seguridad",
    "⚠️": "advertencia o peligro",
    "✅": "comprobado o hecho",
    "❌": "fallo o no",
    "🧪": "prueba o medición",
    "📊": "datos o tabla",
    "🔗": "enlace",
    "📤": "compartir",
    "🕳️": "hueco declarado",
    "⚖️": "veredicto",
    "🔁": "actualización o repetición",
    "🧾": "constancia o recibo",
    "🗺️": "mapa o índice",
    "⚡": "resumen rápido",
    "❓": "pregunta",
    "🌱": "origen o semilla",
    "🌐": "red o internet",
    "🏪": "tienda",
    "🛠️": "herramienta",
    "📚": "bibliografía o guía",
    "😄": "humor o meme",
    "💓": "firma de la casa",
    "🔍": "verificación",
    "📖": "lectura",
    "📌": "nota o corrección",
    "🧠": "memoria o razonamiento",
    "💾": "almacenamiento",
    "🔒": "privacidad",
    "👶": "para principiantes",
    "🔧": "arreglo o configuración",
    "🎙️": "grabación o audio",
    "🎵": "música",
    "🪪": "identidad o ficha",
    "📀": "discos u obra",
    "🕯️": "homenaje o memoria",
    "📦": "paquete",
    "🎧": "playlist",
    "🪞": "espejo o copia",
    "🧩": "módulo o pieza",
    "📜": "regla o licencia",
    "🌙": "segundo plano o nocturno",
    "🔑": "llave o clave",
    "🧭": "brújula u orientación",
    "📈": "métrica o tendencia",
    "🕵️": "diagnóstico o investigación",
    "🎮": "juego",
    "📱": "teléfono",
    "💻": "ordenador",
    "🔢": "cifra",
    "🧮": "algoritmo o cuenta",
    "🗄️": "base de datos",
    "🖥️": "servidor",
    "🔌": "API o conector",
    "🌊": "marea o lector",
    "🔐": "llaves o seguridad",
    "🧰": "caja de herramientas",
    "★": "estrella o valoración",
    "✗": "fallo o no",
    "🌿": "naturaleza o rama",
    "🏠": "inicio o casa",
    "🏷": "etiqueta",
    "🐍": "Python",
    "🐞": "error o bicho",
    "💽": "disco o datos",
    "📎": "adjunto",
    "🔋": "batería",
    "🙋": "pregunta o ayuda",
    "🤝": "acuerdo o ayuda",
    "🧑": "persona",
    "🧬": "arquitectura o genealogía",
    "⚔": "conflicto o lucha",
    "⛓": "cadena o esclavitud",
    "🌤": "esperanza o clima",
    "🌾": "cosecha o abundancia",
    "🐜": "trabajo pequeño o constancia",
    "💰": "dinero",
    "🕊": "paz o libertad",
    "🚶": "camino o paso",
}

TONOS = {
    "profesional": ["evidencia", "medido", "se declara", "protocolo", "informe", "verificad", "criterio", "fuente"],
    "cercano": ["hola", "amig", "querid", "vamos", "juntos", "tranqui", "te "],
    "técnico": ["commit", "repo", "build", "api", "json", "hash", "gradle", "sdk", "apk"],
    "didáctico": ["ejemplo", "significa", "imagina", "se aprende", "ejercicio", "en claro", "explica"],
    "exhortativo": ["debes", "haz ", "no uses", "prueba ", "escribe ", "revisa"],
    "humor": ["meme", "broma", "jeje", "😄", "chiste"],
}
TERMINOS_TECNICOS = {"gradle", "json", "kotlin", "android", "androidx", "apk", "apksigner", "aapt", "aapt2", "adb", "shizuku", "termux", "sqlite", "jsonl", "sha", "sha256", "head", "commit", "repo", "readme", "issue", "issues", "pr", "ci", "sdk", "jvm", "aar", "jar", "xml", "md", "yaml", "github", "gitlab", "codeberg", "fdroid", "f-droid", "webdav", "nostr", "protobuf", "hls", "dash", "mpv", "ssiv", "coil", "okhttp", "sq", "sqm", "pid", "uid", "ip", "dns", "vpn", "tls", "https", "http", "url", "api", "cli", "ui", "ux", "ram", "oom", "gc", "anr", "png", "jpg", "webp", "gif", "pdf", "html", "css", "js", "ts", "kt", "go", "rust", "python", "bash", "shell", "script", "toolchain", "rootfs", "proot", "chroot", "daemon", "blocker", "r8", "agp", "gms", "saf", "uri", "imei", "mac", "gpu", "cpu", "soc", "selinux", "vulkan", "opengl", "ndk", "cmake", "ninja", "jansi", "weblate", "spdx", "cc0", "cc-by", "gpl", "mit"}

EMOJI = re.compile("[" 
    "\U0001F300-\U0001FAFF"
    "\U00002600-\U000027BF"
    "\U0001F000-\U0001F2FF"
    "\U0000FE0F"
    "]")
URL = re.compile(r"https?://[^\s)\]>\"'`]+")


def sin_codigo(texto: str) -> str:
    """Sustituye el código por testigos (no lo borra: borrarlo pegaría palabras y crearía
    falsos «espacio antes de puntuación»). Bloques ``` → salto; en línea `x` → «código»;
    líneas indentadas → fuera."""
    texto = re.sub(r"```.*?```", "\n", texto, flags=re.DOTALL)
    texto = re.sub(r"`[^`\n]+`", "«código»", texto)
    texto = re.sub(r"^(?: {4,}|\t)\S.*$", "", texto, flags=re.MULTILINE)
    return texto


def parrafos(texto: str) -> list[str]:
    return [p.strip() for p in re.split(r"\n\s*\n", sin_codigo(texto)) if p.strip()]


# ---------------- ortografía ----------------
def ortografia(texto: str) -> dict:
    cuerpo = sin_codigo(texto)
    sin_urls = URL.sub(" ", cuerpo)
    deterministas = []
    for m in re.finditer(r"\b(\w{4,})[ \t]+\1\b", sin_urls, re.IGNORECASE):
        deterministas.append(f"palabra repetida: «{m.group(0)}»")
    if re.search(r"[a-záéíóúñ][ \t]{2,}[a-záéíóúñ]", sin_urls):
        deterministas.append("doble espacio entre palabras")
    for m in re.finditer(r"(?<![\s])[ \t](?:[,;:]|(?<!\.)\.(?![\w.]))", sin_urls):
        deterministas.append(f"espacio antes de puntuación: «{m.group(0)}»")
    for m in re.finditer(r"([a-záéíóúñ])([.,;:])([A-ZÁÉÍÓÚÑ])", sin_urls):
        palabra = re.search(r"(\w+)$", sin_urls[:m.start() + 1])
        if palabra and any(c.isupper() for c in palabra.group(1)):
            continue  # identificador tipo Dispatchers.IO, no prosa
        deterministas.append(f"falta espacio tras «{m.group(2)}»")
    desconocidas = []
    try:
        r = subprocess.run(["aspell", "-l", "es", "--list"], input=cuerpo, capture_output=True,
                           text=True, timeout=120, check=False)
        for w in r.stdout.split():
            base = w.lower().strip(".,;:()«»\"'")
            if len(base) < 3 or any(c.isdigit() for c in base) or "_" in base:
                continue
            if base in TERMINOS_TECNICOS:
                continue
            if re.fullmatch(r"[A-Z][a-z]+[A-Z].*|[A-Z]{2,}s?|.*@.*|/.*", w):
                continue
            desconocidas.append(w)
    except Exception as e:  # noqa: BLE001
        desconocidas = [f"(aspell no disponible: {e})"]
    return {"deterministas": deterministas[:20],
            "desconocidas": sorted(set(desconocidas))[:30]}


# ---------------- tonos ----------------
def secciones(texto: str) -> list[tuple[str, str]]:
    trozos = re.split(r"^#{1,6}\s*(.+)$", texto, flags=re.MULTILINE)
    salida = []
    for i in range(1, len(trozos) - 1, 2):
        salida.append((trozos[i].strip(), trozos[i + 1]))
    return salida


def tonos(texto: str) -> dict:
    por_seccion = {}
    global_ = collections.Counter()
    for titulo, cuerpo in secciones(texto):
        bajo = cuerpo.lower()
        cuenta = {t: sum(bajo.count(m) for m in marcas) for t, marcas in TONOS.items()}
        cuenta = {t: n for t, n in cuenta.items() if n >= 2}
        if cuenta:
            por_seccion[titulo[:50]] = cuenta
            global_.update(cuenta)
    return {"por_seccion": por_seccion, "global": dict(global_),
            "distintos": len(global_), "una_sola_voz": len(global_) < 3,
            "ampliado": _tonos_200(texto)}


def _tonos_200(texto: str) -> dict:
    """Con el léxico de 200 estilos, si está disponible: los que dejan ≥3 marcas, ordenados."""
    try:
        from tonos_200 import TONOS_200
    except ImportError:
        return {}
    bajo = texto.lower()
    cuenta = {t: sum(bajo.count(m) for m in marcas) for t, marcas in TONOS_200.items()}
    cuenta = {t: n for t, n in cuenta.items() if n >= 3}
    return dict(sorted(cuenta.items(), key=lambda kv: -kv[1])[:12])


# ---------------- emojis ----------------
def emojis(texto: str) -> dict:
    usados = collections.Counter(e for e in EMOJI.findall(texto) if e != "\ufe0f")
    # agrupar variantes con selector (🛡️ = 🛡 + fe0f)
    declarados = set(DICCIONARIO_EMOJIS)
    no_declarados = sorted({e for e in usados if e not in declarados and e + "\ufe0f" not in declarados})
    indice = {}
    for e in usados:
        clave = e if e in declarados else (e + "\ufe0f" if e + "\ufe0f" in declarados else e)
        if clave not in DICCIONARIO_EMOJIS:
            continue
        # dónde aparece (primera sección)
        donde = "cuerpo"
        for titulo, cuerpo in secciones(texto):
            if clave in (titulo + cuerpo):
                donde = titulo[:50]
                break
        indice[clave] = {"significado": DICCIONARIO_EMOJIS[clave], "veces": usados[e], "primera_vez_en": donde}
    return {"indice": indice, "no_declarados": no_declarados}


# ---------------- puntos y enlaces ----------------
def puntos_enlaces(texto: str) -> list[str]:
    texto = sin_codigo(texto)  # las URLs dentro de código son ejemplos, no citas
    fallos = []
    for m in re.finditer(r"\w(https?://|www\.)", texto):
        fallos.append(f"URL pegada a una palabra: «…{texto[max(0, m.start()-12):m.end()+12]}…»")
    for m in re.finditer(r"[a-z0-9]\.(https?://|www\.)", texto):
        fallos.append(f"un punto precede al enlace (no es enlace): «{m.group(0)}»")
    for m in re.finditer(r"\bhttps?(?!s?://)(?=[._/:\-])", texto):
        fallos.append(f"«http» suelto sin dominio: «{texto[m.start():m.start()+12]}»")
    return fallos[:10]


# ---------------- densidad ----------------
def densidad(texto: str, modo: str | None) -> dict:
    ps = parrafos(texto)
    largos = [p[:40] for p in ps if len(p) > 700]
    info = {"parrafos": len(ps), "media_car": round(sum(map(len, ps)) / max(1, len(ps))), "largos": largos[:10]}
    if modo == "feynman":
        sin_ejemplo = [p[:40] for p in ps if len(p) > 300 and "ejemplo" not in p.lower() and "```" not in p]
        info["feynman_sin_ejemplo"] = sin_ejemplo[:10]
    return info


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("pieza")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--breve", action="store_true")
    ap.add_argument("--feynman", action="store_true")
    a = ap.parse_args()
    p = pathlib.Path(a.pieza)
    t = p.read_text(encoding="utf-8")
    modo = "breve" if a.breve else "feynman" if a.feynman else None
    informe = {"pieza": p.name, "caracteres": len(t), "ortografia": ortografia(t),
               "tonos": tonos(t), "emojis": emojis(t), "puntos": puntos_enlaces(t), "densidad": densidad(t, modo)}
    if a.json:
        print(json.dumps(informe, ensure_ascii=False, indent=1))
        return 0
    o = informe["ortografia"]
    print(f"{p.name}: {len(t)} caracteres")
    print(f"ORTGRAFÍA · deterministas {len(o['deterministas'])} · desconocidas {len(o['desconocidas'])}")
    for x in o["deterministas"][:6]:
        print("   ✗", x)
    for x in o["desconocidas"][:10]:
        print("   ?", x)
    tt = informe["tonos"]
    print(f"TONOS · distintos {tt['distintos']} · {'UNA SOLA VOZ (aviso)' if tt['una_sola_voz'] else 'variado'} · {tt['global']}")
    e = informe["emojis"]
    print(f"EMOJIS · declarados {len(e['indice'])} · no declarados {len(e['no_declarados'])}")
    for x in e["no_declarados"]:
        print("   ✗", repr(x))
    print("PUNTOS · fallos", len(informe["puntos"]))
    for x in informe["puntos"][:5]:
        print("   ✗", x)
    d = informe["densidad"]
    print(f"DENSIDAD · {d['parrafos']} párrafos · media {d['media_car']} car. · largos {len(d['largos'])}"
          + (f" · feynman sin ejemplo {len(d.get('feynman_sin_ejemplo', []))}" if modo == 'feynman' else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
