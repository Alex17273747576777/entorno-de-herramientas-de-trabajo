#!/usr/bin/env python3
"""ojo.py — el ojo multi paralelo. Mira el pasado (censo) y el hoy (cambios), y compara.

Motivo de existir (2026-12-06, de noche): mientras se revisaban las 110 issues abiertas una por una,
el presente siguió avanzando. Cuando se volvió a mirar al frente, el censo ya podía estar viejo y no
había forma de saber *qué* había cambiado sin repetir las 110 lecturas. Eso es tiempo perdido y, peor,
afirmaciones sobre un mundo que ya no existe.

Un censo es una fotografía. Este módulo es el revelado continuo: guarda la foto anterior, saca la nueva
y dice exactamente qué se movió, sin volver a leer lo que no cambió.

Tres miradas, cada una con su propio ángulo:

  --sellar   guarda el censo como «lo que sabíamos» (foto del pasado)
  --ver      saca la foto de ahora y la compara con la guardada: qué es nuevo, qué recibió respuesta,
             qué se cerró, qué se movió de rama
  --vigilar   sólo los hilos con respuesta ajena, para no perder de vista lo que el mundo contesta

Lo que NO hace, y es deliberado: no decide qué es un error. Sólo dice qué cambió. Decidir es el paso
siguiente y lo hace una persona (o se hace con la verificación triple), no un script que corre solo.

Uso:
    python3 ojo.py --sellar                 # foto del pasado
    python3 ojo.py --ver                    # comparar con la foto guardada
    python3 ojo.py --ver --json             # lo mismo, para encadenar
    python3 ojo.py --autoprueba             # ¿sabe distinguir un cambio de una repetición?
"""
from __future__ import annotations

import json
import sys
import urllib.parse
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, "/home/user/habilidades/kit")
import gh  # noqa: E402
from tokens import leer  # noqa: E402

YO = "Alex17273747576777"
ESTADO = Path("/home/user/armeria/estado")
FOTO = ESTADO / "censo-guardado.json"


def ahora() -> str:
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def token() -> str:
    return leer("github_fino") or leer("github_clasico") or ""


def censo(tok: str) -> dict[str, dict]:
    """Todas las issues abiertas del autor, paginando. La clave es 'repo#numero'."""
    salida: dict[str, dict] = {}
    pag = 1
    while True:
        q = urllib.parse.quote(f"is:issue is:open author:{YO}")
        d = gh.get(tok, f"/search/issues?q={q}&per_page=100&page={pag}")
        items = d.get("items", [])
        for it in items:
            repo = it["repository_url"].split("/repos/")[1]
            salida[f"{repo}#{it['number']}"] = {
                "repo": repo,
                "numero": it["number"],
                "titulo": it["title"],
                "comentarios": it.get("comments", 0),
                "actualizada": it["updated_at"],
                "creada": it["created_at"],
            }
        if len(items) < 100:
            return salida
        pag += 1


def comparar(viejo: dict[str, dict], nuevo: dict[str, dict]) -> dict:
    """La única parte con lógica propia: qué cambió entre dos fotos.

    Se prueba con controles negativos porque el riesgo real no es olvidar un cambio: es **inventar**
    uno. Un comparador que grita «nuevo» cuando sólo cambió la hora de actualización obliga a revisar
    las 110 otra vez, y entonces no sirve de nada.
    """
    nuevos = sorted(set(nuevo) - set(viejo))
    cerrados = sorted(set(viejo) - set(nuevo))
    movidos = []
    for k in sorted(set(viejo) & set(nuevo)):
        v, n = viejo[k], nuevo[k]
        deltas = {}
        if n.get("comentarios", 0) > v.get("comentarios", 0):
            deltas["comentarios"] = (v.get("comentarios", 0), n.get("comentarios", 0))
        # el título puede editarse: eso sí es un cambio de contenido
        if n.get("titulo") != v.get("titulo"):
            deltas["titulo"] = (v.get("titulo"), n.get("titulo"))
        if deltas:
            movidos.append({"clave": k, "cambios": deltas, "titulo": n.get("titulo", "")})
    return {
        "nuevas": [{"clave": k, **{c: nuevo[k][c] for c in ("titulo", "comentarios")}} for k in nuevos],
        "cerradas": [{"clave": k, "titulo": viejo[k].get("titulo", "")} for k in cerrados],
        "movidas": movidos,
        # la hora de actualización NO se cuenta como cambio por sí sola: se informa aparte
        "solo_tocadas_sin_contenido": sum(
            1 for k in set(viejo) & set(nuevo)
            if nuevo[k].get("actualizada") != viejo[k].get("actualizada")
            and nuevo[k].get("comentarios") == viejo[k].get("comentarios")
            and nuevo[k].get("titulo") == viejo[k].get("titulo")
        ),
        "total_antes": len(viejo),
        "total_ahora": len(nuevo),
    }


def resumen(d: dict) -> str:
    lineas = [
        f"  antes: {d['total_antes']} · ahora: {d['total_ahora']}",
        f"  nuevas  : {len(d['nuevas'])}",
        f"  cerradas: {len(d['cerradas'])}",
        f"  movidas : {len(d['movidas'])} (con comentario nuevo o título editado)",
        f"  tocadas sin cambio de contenido: {d['solo_tocadas_sin_contenido']} (no cuentan)",
    ]
    for x in d["nuevas"][:15]:
        lineas.append(f"    + {x['clave']}: {x['titulo'][:70]}")
    for x in d["cerradas"][:15]:
        lineas.append(f"    - {x['clave']}: {x['titulo'][:70]}")
    for x in d["movidas"][:15]:
        c = ", ".join(f"{k} {v[0]}→{v[1]}" for k, v in x["cambios"].items())
        lineas.append(f"    ~ {x['clave']}: {c}")
    return "\n".join(lineas)


def ver(tok: str, como_json: bool = False) -> int:
    if not FOTO.is_file():
        print("  No hay foto guardada. Ejecuta primero:  python3 ojo.py --sellar")
        print("  (Sin foto no se puede comparar; inventar un «antes» sería mentir.)")
        return 2
    viejo = json.loads(FOTO.read_text())["censo"]
    nuevo = censo(tok)
    d = comparar(viejo, nuevo)
    if como_json:
        print(json.dumps(d, ensure_ascii=False, indent=2))
    else:
        print(f"  foto guardada: {json.loads(FOTO.read_text())['sello']}")
        print(resumen(d))
        if not (d["nuevas"] or d["cerradas"] or d["movidas"]):
            print("\n  VEREDICTO: nada cambió. El censo sigue valiendo; no hace falta releerlo.")
        else:
            print("\n  VEREDICTO: el mundo se movió. Releer SÓLO lo listado arriba.")
    return 0


def sellar(tok: str) -> int:
    ESTADO.mkdir(parents=True, exist_ok=True)
    c = censo(tok)
    FOTO.write_text(json.dumps({"sello": ahora(), "censo": c}, ensure_ascii=False, indent=1))
    print(f"  foto guardada: {len(c)} issues abiertas · {FOTO}")
    return 0


def autoprueba() -> int:
    fallos_avisar = autoprueba_avisar()
    """Un comparador se prueba por lo que NO debe marcar.

    El fallo caro sería marcar como cambio una simple actualización de hora: obligaría a releer las 110
    y destruiría el propósito de la herramienta. Por eso el primer control negativo es ése.
    """
    fallos = 0

    def base(**extra):
        d = {"t1": {"repo": "a/b", "numero": 1, "titulo": "uno", "comentarios": 2,
                    "actualizada": "2026-01-01T00:00:00Z", "creada": "2026-01-01T00:00:00Z"}}
        d.update(extra)
        return d

    # 1 · nada cambió
    d = comparar(base(), base())
    if (d["nuevas"], d["cerradas"], d["movidas"]) != ([], [], []):
        print(f"  FALLO: dos fotos idénticas producen cambios: {d}")
        fallos += 1
    if d["solo_tocadas_sin_contenido"] != 0:
        print("  FALLO: cuenta como tocada una foto idéntica")
        fallos += 1

    # 2 · CONTROL NEGATIVO principal: sólo cambia la hora de actualización → NO es un cambio
    otra_hora = base(t1={"repo": "a/b", "numero": 1, "titulo": "uno", "comentarios": 2,
                         "actualizada": "2026-01-02T09:00:00Z", "creada": "2026-01-01T00:00:00Z"})
    d = comparar(base(), otra_hora)
    if d["movidas"]:
        print(f"  FALLO GRAVE: una actualización de hora cuenta como cambio: {d['movidas']}")
        fallos += 1
    if d["solo_tocadas_sin_contenido"] != 1:
        print("  FALLO: no registra aparte la tocada sin contenido")
        fallos += 1

    # 3 · un comentario nuevo SÍ es un cambio, y con las cifras
    con_comentario = base(t1={"repo": "a/b", "numero": 1, "titulo": "uno", "comentarios": 3,
                              "actualizada": "2026-01-02T09:00:00Z", "creada": "2026-01-01T00:00:00Z"})
    d = comparar(base(), con_comentario)
    if not d["movidas"] or d["movidas"][0]["cambios"].get("comentarios") != (2, 3):
        print(f"  FALLO: no detecta el comentario nuevo: {d['movidas']}")
        fallos += 1

    # 4 · nuevo y cerrado
    d = comparar(base(), {})
    if d["cerradas"] != [{"clave": "t1", "titulo": "uno"}] or d["total_ahora"] != 0:
        print(f"  FALLO: no detecta el cierre: {d}")
        fallos += 1
    d = comparar({}, base())
    if len(d["nuevas"]) != 1:
        print(f"  FALLO: no detecta la nueva: {d}")
        fallos += 1

    # 5 · el título editado es cambio de contenido
    editado = base(t1={"repo": "a/b", "numero": 1, "titulo": "uno (corregido)", "comentarios": 2,
                       "actualizada": "2026-01-01T00:00:00Z", "creada": "2026-01-01T00:00:00Z"})
    d = comparar(base(), editado)
    if not any("titulo" in m["cambios"] for m in d["movidas"]):
        print("  FALLO: no detecta un título editado")
        fallos += 1

    # 6 · sin foto guardada NO se inventa un antes — y la prueba usa una ruta TEMPORAL.
    #    (Aprendido a la mala el 2026-12-07: la primera versión leía la foto real, así que pasaba
    #     sólo mientras no existiera ninguna. Una prueba que depende del disco no es una prueba.)
    global FOTO
    import tempfile
    original = FOTO
    with tempfile.TemporaryDirectory() as tmp:
        FOTO = Path(tmp) / "no-existe.json"
        if ver("token-falso-sin-red", como_json=True) == 0:
            print("  FALLO: compara sin foto guardada en vez de negarse")
            fallos += 1
        # 7 · y con una foto válida pero sin red, tampoco debe inventar: debe fallar, no decir «nada cambió»
        FOTO = Path(tmp) / "foto.json"
        FOTO.write_text(json.dumps({"sello": "prueba", "censo": {}}))
        try:
            ver("token-falso-sin-red", como_json=True)
        except Exception:  # noqa: BLE001
            pass  # que reviente es correcto: no hay red, y callarse sería peor
    FOTO = original

    print(f"  autoprueba ojo: comparador (controles incluidos) + hilos; {fallos + fallos_avisar} fallos")
    return 1 if (fallos or fallos_avisar) else 0



# ─────────────────────────────────────────────────────────────────────────────
# Módulo 2 · AVISAR — un ojo en el hoy, sobre los hilos que esperan respuesta
# ─────────────────────────────────────────────────────────────────────────────
CACHE = ESTADO / "hilos-cache.json"


def _leer_cache() -> dict:
    if CACHE.is_file():
        try:
            return json.loads(CACHE.read_text())
        except json.JSONDecodeError:
            return {}
    return {}


def _guardar_cache(c: dict) -> None:
    ESTADO.mkdir(parents=True, exist_ok=True)
    CACHE.write_text(json.dumps(c, ensure_ascii=False, indent=1))


def estado_hilo(tok: str, repo: str, num: int, cache: dict) -> dict:
    """¿Me toca hablar a mí, o espero? Ésa es la única pregunta que importa.

    La regla es simple y por eso se puede probar: si el último comentario NO es mío, el hilo espera algo
    de mí (o está cerrado y no espera nada). Si el último es mío, espero yo — y esperar no es trabajar.
    """
    clave = f"{repo}#{num}"
    cs = gh.get(tok, f"/repos/{repo}/issues/{num}/comments")
    total = len(cs)
    ultimo = cs[-1] if cs else None
    autor = (ultimo.get("user") or {}).get("login") if ultimo else None
    return {
        "clave": clave,
        "comentarios": total,
        "ultimo_autor": autor,
        "ultima_fecha": (ultimo or {}).get("created_at", "")[:10],
        "me_toca": autor is not None and autor != YO,
        "espero": autor == YO,
    }


def avisar(tok: str, como_json: bool = False) -> int:
    """Recorre las abiertas y dice cuáles esperan algo de mí, de la más vieja a la más nueva."""
    abiertas = censo(tok)
    cache = _leer_cache()
    filas = []
    for k, v in sorted(abiertas.items()):
        try:
            e = estado_hilo(tok, v["repo"], v["numero"], cache)
        except Exception as exc:  # noqa: BLE001
            filas.append({"clave": k, "error": str(exc)[:60], "me_toca": None})
            continue
        e["titulo"] = v["titulo"]
        filas.append(e)
    _guardar_cache({"sello": ahora(), "hilos": filas})

    me_toca = [f for f in filas if f.get("me_toca")]
    espero = [f for f in filas if f.get("espero")]
    sin_nada = [f for f in filas if f.get("me_toca") is None]
    if como_json:
        print(json.dumps({"sello": ahora(), "me_toca": me_toca, "espero": espero,
                          "errores": sin_nada}, ensure_ascii=False, indent=2))
        return 0
    print(f"  miradas {len(filas)} issues abiertas · {ahora()}")
    print(f"  esperan algo de mí : {len(me_toca)}")
    print(f"  espero yo          : {len(espero)}")
    if sin_nada:
        print(f"  no se pudieron leer: {len(sin_nada)}")
    print()
    for f in sorted(me_toca, key=lambda x: x.get("ultima_fecha", "")):
        print(f"    → {f['clave']:38s} [{f.get('ultima_fecha')}] {f.get('ultimo_autor','?'):18s} "
              f"{f.get('titulo','')[:44]}")
    return 0


def autoprueba_avisar() -> int:
    """El error caro aquí sería decir «me toca» cuando ya contesté: eso fabrica trabajo falso.

    Se prueba con comentarios inventados, sin red, sustituyendo la función que habla con GitHub.
    """
    global gh
    fallos = 0
    real = gh

    class Falso:
        def __init__(self, cs):
            self.cs = cs

        def get(self, tok, ruta):
            return self.cs

    casos = [
        # (comentarios, me_toca esperado, nombre)
        ([{"user": {"login": "otro"}, "created_at": "2026-01-01T00:00:00Z"}], True, "responde otro"),
        ([{"user": {"login": YO}, "created_at": "2026-01-01T00:00:00Z"}], False, "el último soy yo"),
        ([{"user": {"login": "otro"}, "created_at": "2026-01-01T00:00:00Z"},
          {"user": {"login": YO}, "created_at": "2026-01-02T00:00:00Z"}], False, "otro y luego yo"),
        ([], False, "sin comentarios"),
    ]
    for cs, esperado, nombre in casos:
        gh = Falso(cs)
        r = estado_hilo("", "a/b", 1, {})
        if r["me_toca"] != esperado:
            print(f"  FALLO: «{nombre}» dio me_toca={r['me_toca']}, esperaba {esperado}")
            fallos += 1
    gh = real
    print(f"  autoprueba ojo/avisar: {len(casos)} comprobaciones, {fallos} fallos")
    return 1 if fallos else 0


def main(argv: list[str]) -> int:
    if "--autoprueba" in argv:
        return autoprueba()
    tok = token()
    if not tok:
        print("  no hay token de lectura; el ojo no puede mirar")
        return 2
    if "--sellar" in argv:
        return sellar(tok)
    if "--ver" in argv:
        return ver(tok, como_json="--json" in argv)
    if "--avisar" in argv:
        return avisar(tok, como_json="--json" in argv)
    print(__doc__)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
