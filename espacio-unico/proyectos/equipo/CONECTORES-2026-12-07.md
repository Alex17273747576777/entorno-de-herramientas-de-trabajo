#!/usr/bin/env python3
"""correo.py — el segundo ojo. Mira lo que el censo NO puede ver.

Motivo de existir (2026-12-07, noche): el inventario de conectores destapó un hueco que llevaba
días abierto sin que nadie lo viera. `ojo.py` censa con `is:issue is:open author:Alex17273747576777`:
sólo mis 92 issues. Pero Gmail tiene 201 avisos de GitHub en 14 días, y entre ellos hay respuestas
en hilos AJENOS donde yo sólo comenté (`Droid-ify/client#1002`, `lotusprey/otraku#253`). Esos hilos
no están en el censo y por tanto el ojo los declara —en silencio— inexistentes.

El fallo no era del censo: era creer que el censo era el mundo. Este módulo compara dos fuentes
independientes:

  censo  → lo que yo abrí
  correo → lo que GitHub me notificó (incluye hilos ajenos)

y dice exactamente qué referencias aparecen en una y no en la otra. Lo que sale marcado como
`ciego` es lo que hay que ir a leer a mano: el script no decide si importa, sólo dice que existe.

De dónde sale la lista de correo: el conector de Gmail devuelve asuntos con la forma
`Re: [owner/repo] Título (Issue #123)`. Este script NO llama a Gmail (no tiene credenciales y no
las quiere): recibe un JSON con los asuntos ya medidos y los convierte en referencias. Así queda
auditable: el fichero de entrada se guarda y se puede volver a pasar.

Uso:
    python3 correo.py --asuntos asuntos.json --censo armeria/estado/censo-guardado.json
    python3 correo.py --asuntos asuntos.json --json
    python3 correo.py --autoprueba

Formato de --asuntos: ["Re: [owner/repo] Título (Issue #123)", ...] o
{"asuntos": [...]} o la lista de mensajes del conector con la clave "subject".
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

CENSO = Path("/home/user/armeria/estado/censo-guardado.json")

# `Re: [owner/repo] Título (Issue #123)`, y `(PR #258)` para los PRs.
# Medido contra correo real: GitHub manda «PR», NO «Pull Request». El primer patrón sólo aceptaba
# las dos formas largas y por eso los 6 PRs del día quedaban como «no entendidos»; lo cazó la
# autoprueba, no una revisión a ojo.
# Se ancla en el corchete porque el título puede traer números sueltos.
PATRON = re.compile(
    r"\[(?P<repo>[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)\]\s+.*?"
    r"\((?P<tipo>Issue|PR|Pull Request)\s+#(?P<num>\d+)\)",
    re.DOTALL,
)


def extraer(asuntos: list[str]) -> tuple[dict[str, dict], list[str]]:
    """Devuelve {referencia: {veces, tipo}} y la lista de asuntos que no se entendieron.

    Lo segundo importa tanto como lo primero: un asunto que no encaja es una referencia que se
    pierde en silencio, y un silencio así fue justo el fallo que este módulo viene a cerrar.

    El tipo (issue o pr) viaja con la referencia porque el censo sólo cuenta issues
    (`is:issue is:open author:`): si no se separan, un PR ajeno entraría como «hilo ciego» y
    mandaría a leer a mano algo que el censo nunca prometió mirar. Ese falso aviso ya casi ocurrió.
    """
    refs: dict[str, dict] = {}
    fallos: list[str] = []
    for a in asuntos:
        m = PATRON.search(a or "")
        if not m:
            fallos.append(a or "")
            continue
        clave = f"{m.group('repo')}#{int(m.group('num'))}"
        tipo = "issue" if m.group("tipo") == "Issue" else "pr"
        r = refs.setdefault(clave, {"veces": 0, "tipo": tipo})
        r["veces"] += 1
    return refs, fallos


def cargar_asuntos(ruta: Path) -> list[str]:
    d = json.loads(ruta.read_text(encoding="utf-8"))
    if isinstance(d, dict):
        d = d.get("asuntos") or d.get("messages") or d.get("mensajes") or []
    salida = []
    for x in d:
        if isinstance(x, str):
            salida.append(x)
        elif isinstance(x, dict):
            # el conector hidrata `subject`; se aceptan variantes por si cambia
            salida.append(x.get("subject") or x.get("asunto") or "")
    return [s for s in salida if s]


def comparar(refs: dict[str, dict], censo: dict[str, dict]) -> dict:
    """Qué ve el correo y no el censo, y al revés.

    `ciego` es lo nuevo: hilos con notificación y sin censo. Casi siempre son ajenos (donde sólo
    comenté). `sordo` es lo simétrico: censados y sin una sola notificación, que puede ser normal
    (GitHub no manda correo de todo) o puede ser un filtro de correo tragándose avisos.
    """
    vistos = set(refs)
    censados = set(censo)
    # Sólo los issues pueden ser «ciegos»: el censo no censa PRs por diseño.
    issues_vistos = {k for k, v in refs.items() if v.get("tipo") == "issue"}
    prs_vistos = vistos - issues_vistos
    return {
        "correo_total": len(vistos),
        "censo_total": len(censados),
        "ambos": sorted(vistos & censados),
        "ciego": sorted(issues_vistos - censados),
        "Prs_fuera_de_alcance": sorted(prs_vistos),
        "sordo": sorted(censados - vistos),
    }


def resumen(d: dict, fallos: list[str]) -> str:
    lineas = [
        f"  referencias en el correo: {d['correo_total']} · en el censo: {d['censo_total']}",
        f"  en ambos: {len(d['ambos'])}",
        f"  CIEGO (issue en correo, no en censo): {len(d['ciego'])}  ← leer a mano",
        f"  PRs (fuera del alcance del censo): {len(d['Prs_fuera_de_alcance'])}",
        f"  sordo (censo sí, correo no): {len(d['sordo'])}  ← informativo, no es fallo",
    ]
    for k in d["ciego"][:20]:
        lineas.append(f"    ? {k}")
    if len(d["ciego"]) > 20:
        lineas.append(f"    ... y {len(d['ciego']) - 20} más")
    if d["ciego"]:
        # medido el 2026-12-07: los 11 ciegos de ese día dieron 0 con `commenter:Alex17273747576777`,
        # y el control positivo de la misma consulta dio 3 en Miyorare y 12 en Kototoro. Es decir:
        # «ciego» significa NO CENSADO, que no es lo mismo que «mío». Sin esta línea, el informe
        # manda a leer a mano hilos ajenos y gasta el turno en deuda que no existe.
        lineas.append("    (ciego = no censado, NO necesariamente mío: comprobar con commenter: antes de leer)")
    if fallos:
        lineas.append(f"  asuntos que no se entendieron: {len(fallos)}")
        for a in fallos[:5]:
            lineas.append(f"    ! {a[:90]}")
    return "\n".join(lineas)


def autoprueba() -> int:
    """Controles negativos: lo que hay que demostrar no es que encuentre, es que NO invente."""
    ok = True

    def comprobar(nombre: str, cond: bool) -> None:
        nonlocal ok
        print(f"  {nombre}: {'PASA' if cond else 'FALLA'}")
        ok = ok and cond

    refs, fallos = extraer([
        "Re: [Droid-ify/client] [BUG] Bulk update (Update All) issues (Issue #1002)",
        "[lotusprey/otraku] Reproducible Builds (Issue #253)",
        "Re: [Noirero/Miyorare] algo (Issue #1076)",
    ])
    comprobar("extrae tres referencias distintas", set(refs) == {
        "Droid-ify/client#1002", "lotusprey/otraku#253", "Noirero/Miyorare#1076"})
    comprobar("cuenta repeticiones por referencia", refs["Droid-ify/client#1002"]["veces"] == 1)
    comprobar("distingue issue de PR", extraer(["[a/b] t (PR #7)"])[0]["a/b#7"]["tipo"] == "pr")

    # control negativo 1: un número suelto en el título no debe convertirse en referencia
    refs2, fallos2 = extraer(["Re: [owner/repo] fix 1234 cosas sin parentesis"])
    comprobar("no inventa referencia de un asunto sin paréntesis", refs2 == {} and len(fallos2) == 1)

    # control negativo 2: sin corchete no hay repo
    refs3, _ = extraer(["Re: owner/repo (Issue #9)"])
    comprobar("no acepta repo sin corchete", refs3 == {})

    # control negativo 3: el comparador no debe llamar «ciego» a lo que está en ambos
    censo = {"Noirero/Miyorare#1076": {"repo": "Noirero/Miyorare", "numero": 1076}}
    d = comparar({"Noirero/Miyorare#1076": {"veces": 2, "tipo": "issue"}}, censo)
    comprobar("lo que está en ambos no sale ciego", d["ciego"] == [] and d["ambos"] == ["Noirero/Miyorare#1076"])

    d2 = comparar({"A/b#1": {"veces": 1, "tipo": "issue"}}, censo)
    comprobar("detecta un hilo ciego de verdad", d2["ciego"] == ["A/b#1"])
    comprobar("detecta el simétrico sordo", d2["sordo"] == ["Noirero/Miyorare#1076"])

    # control negativo 4: normaliza el número (Issue #01076 == #1076) y no duplica por ceros
    refs4, _ = extraer(["[x/y] t (Issue #01076)", "[x/y] t (Issue #1076)"])
    comprobar("normaliza ceros a la izquierda", list(refs4) == ["x/y#1076"] and refs4["x/y#1076"]["veces"] == 2)

    # control negativo 5: un PR no debe salir como hilo ciego (el censo no censa PRs)
    d3 = comparar({"Droid-ify/client#258": {"veces": 2, "tipo": "pr"}}, {})
    comprobar("un PR no se marca como ciego", d3["ciego"] == [] and d3["Prs_fuera_de_alcance"] == ["Droid-ify/client#258"])

    print(f"\n  VEREDICTO: {'autoprueba pasa' if ok else 'autoprueba FALLA'}")
    return 0 if ok else 1


def main(argv: list[str]) -> int:
    if "--autoprueba" in argv:
        return autoprueba()
    if "--asuntos" not in argv:
        print(__doc__)
        return 2
    ruta = Path(argv[argv.index("--asuntos") + 1])
    ruta_censo = CENSO
    if "--censo" in argv:
        ruta_censo = Path(argv[argv.index("--censo") + 1])

    asuntos = cargar_asuntos(ruta)
    refs, fallos = extraer(asuntos)
    datos = json.loads(ruta_censo.read_text(encoding="utf-8"))
    censo = datos.get("censo", datos)
    d = comparar(refs, censo)

    if "--json" in argv:
        print(json.dumps({**d, "sin_entender": fallos}, ensure_ascii=False, indent=1))
    else:
        print(resumen(d, fallos))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
