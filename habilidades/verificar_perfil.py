#!/usr/bin/env python3
"""verificar_perfil.py — ¿el baseline-prof.txt versionado apunta a clases que aún existen?

Cuidado aprendido a golpes: este medidor dio «100 % peso muerto» también en Komikku, que es imposible.
El fallo estaba en el propio medidor — comparaba `tachiyomi/core/preference/Preference` (ruta con
barras) contra FQN con puntos. Un medidor con ese defecto siempre encuentra el desastre que busca.
Por eso lleva autoprueba: un caso donde SÍ debe coincidir y otro donde NO.

Uso:  python3 verificar_perfil.py <repo> [--ejemplos N] [--autoprueba]
"""
from __future__ import annotations

import hashlib
import re
import sys
from pathlib import Path

PROPIOS = re.compile(r"^(eu\.kanade|tachiyomi|com\.shinku|xyz\.nulldev)")


# Las reglas reales NO empiezan por L: empiezan por banderas H/P/S y luego L.
#   HSPLtachiyomi/core/preference/Preference;-><init>(...)V
# Filtrar por startswith("L") leía solo un tercio del fichero. Lo cazó la autoprueba.
REGLA = re.compile(r"^[HPS]*L([^;]+);->")


def clases_del_perfil(ruta: Path) -> set[str]:
    """Devuelve FQN con puntos. Las internas se colapsan a la clase externa."""
    vistas: set[str] = set()
    for linea in ruta.read_text(errors="ignore").splitlines():
        m = REGLA.match(linea.strip())
        if not m:
            continue
        fqn = m.group(1).split("$")[0].replace("/", ".")   # sin esto nada coincide
        if fqn:
            vistas.add(fqn)
    return vistas


def clases_del_arbol(raiz: Path) -> set[str]:
    fuentes: set[str] = set()
    for f in raiz.rglob("*.kt"):
        if "build" in f.parts or ".git" in f.parts:
            continue
        try:
            texto = f.read_text(errors="ignore")
        except OSError:
            continue
        m = re.search(r"^\s*package\s+([\w.]+)", texto, re.M)
        pkg = m.group(1) if m else ""
        patron = (r"^\s*(?:@\w+\s*)*"
                  r"(?:(?:public|internal|private|protected|abstract|open|sealed|data|enum|"
                  r"annotation|inner|value|inline|expect|actual|external)\s+)*"
                  r"(?:class|interface|object|typealias)\s+([A-Za-z_]\w*)")
        for decl in re.finditer(patron, texto, re.M):
            fuentes.add(f"{pkg}.{decl.group(1)}" if pkg else decl.group(1))
    return fuentes


def desajustes_ruta_paquete(raiz: Path) -> list[tuple[str, str]]:
    """Ficheros cuya carpeta no termina en su propio `package`.

    Kotlin compila igual: la ruta es solo convención. Pero la carpeta miente sobre el paquete,
    y eso engaña a cualquiera que lea el árbol — y deja muertos los perfiles AOT y las reglas ProGuard
    escritas con el nombre viejo.
    """
    fuera: list[tuple[str, str]] = []
    for f in raiz.rglob("*.kt"):
        if "build" in f.parts or ".git" in f.parts:
            continue
        try:
            t = f.read_text(errors="ignore")
        except OSError:
            continue
        m = re.search(r"^\s*package\s+([\w.]+)", t, re.M)
        if not m:
            continue
        if not str(f.parent).replace("\\", "/").endswith(m.group(1).replace(".", "/")):
            fuera.append((str(f.relative_to(raiz)), m.group(1)))
    return fuera


def medir(raiz: Path, ejemplos: int = 8) -> int:
    perfiles = [p for p in raiz.rglob("baseline-prof.txt") if "build" not in p.parts]
    if not perfiles:
        print("  no hay baseline-prof.txt")
        return 2
    arbol = clases_del_arbol(raiz)
    print(f"  clases propias declaradas en el árbol: {len(arbol)}")
    desajustes = desajustes_ruta_paquete(raiz)
    print(f"  ficheros .kt cuya carpeta NO coincide con su package: {len(desajustes)}")
    for rel, pkg in desajustes[:ejemplos]:
        carpeta = str(Path(rel).parent).rsplit("/src/", 1)[-1].replace("/", ".")
        print(f"    {rel}")
        print(f"      package {pkg}   <-- carpeta dice {carpeta}")
    if len(desajustes) > ejemplos:
        print(f"    … y {len(desajustes)-ejemplos} más")
    for perfil in perfiles:
        refs = clases_del_perfil(perfil)
        propias = {c for c in refs if PROPIOS.match(c)}
        viven = propias & arbol
        muertas = propias - arbol
        print(f"\n=== {perfil.relative_to(raiz)}")
        print(f"  clases referenciadas (totales) : {len(refs)}")
        print(f"  del propio producto            : {len(propias)}")
        print(f"  que EXISTEN en el árbol        : {len(viven)}"
              + (f"  ({100*len(viven)/len(propias):.0f} %)" if propias else ""))
        print(f"  que NO existen (peso muerto)   : {len(muertas)}"
              + (f"  ({100*len(muertas)/len(propias):.0f} %)" if propias else ""))
        if muertas:
            print("  ejemplos de clases muertas:")
            for c in sorted(muertas)[:ejemplos]:
                print(f"    {c}")
        print(f"  sha256: {hashlib.sha256(perfil.read_bytes()).hexdigest()[:16]}")
    return 0


def autoprueba() -> int:
    import tempfile
    fallos = 0
    with tempfile.TemporaryDirectory() as tmp:
        raiz = Path(tmp)
        (raiz / "app/src/main/kotlin/tachiyomi/core/preference").mkdir(parents=True)
        (raiz / "app/src/main/kotlin/tachiyomi/core/preference/Preference.kt").write_text(
            "package tachiyomi.core.preference\n\ninternal class Preference<T>(val key: String)\n")
        perfil = raiz / "app/src/main/baseline-prof.txt"
        perfil.write_text(
            "HSPLtachiyomi/core/preference/Preference;-><init>(Ljava/lang/String;)V\n"   # existe
            "HSPLtachiyomi/core/preference/Preference$Companion;->get()V\n"             # existe (interna)
            "HSPLtachiyomi/core/preference/Fantasma;->get()V\n")                        # no existe
        refs = clases_del_perfil(perfil)
        if refs != {"tachiyomi.core.preference.Preference", "tachiyomi.core.preference.Fantasma"}:
            print(f"  FALLO: lectura del perfil -> {refs}"); fallos += 1
        arbol = clases_del_arbol(raiz)
        if "tachiyomi.core.preference.Preference" not in arbol:
            print(f"  FALLO: lectura del árbol -> {arbol}"); fallos += 1
        propias = {c for c in refs if PROPIOS.match(c)}
        viven = propias & arbol
        if len(viven) != 1 or len(propias - arbol) != 1:
            print(f"  FALLO: 1 viva y 1 muerta esperadas, salió {viven}"); fallos += 1
    print(f"\n  autoprueba verificar_perfil: 3 comprobaciones, {fallos} fallos")
    return 1 if fallos else 0


if __name__ == "__main__":
    if "--autoprueba" in sys.argv:
        raise SystemExit(autoprueba())
    if len(sys.argv) < 2:
        print(__doc__)
        raise SystemExit(2)
    ej = 8
    if "--ejemplos" in sys.argv:
        ej = int(sys.argv[sys.argv.index("--ejemplos") + 1])
    raise SystemExit(medir(Path(sys.argv[1]).resolve(), ej))
