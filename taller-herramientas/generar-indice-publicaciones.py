#!/usr/bin/env python3
"""Índice único de las publicaciones de La Bandita: una fila por pieza, con sus variantes,
sus caracteres y su estado medido por el validador del molde."""
import collections
import datetime
import pathlib
import re
import subprocess

G = pathlib.Path.home() / "projects/guia-bandita/publicaciones"
B = pathlib.Path.home() / "projects/entorno-de-herramientas-de-trabajo/taller-rust/bin/validar_publicacion"
HOY = datetime.date.today().isoformat()

def parsear_nombre(nombre: str) -> tuple[int, str, str] | None:
    """Extrae (numero, slug, tipo) de un fichero de publicación."""
    m = re.match(r"(\d+)-(.+)\.md$", nombre)
    if not m:
        return None
    n = int(m.group(1))
    resto = m.group(2)
    if resto.endswith("-META"):
        return n, resto[:-len("-META")], "META"
    if resto.endswith("-PRIVADA"):
        return n, resto[:-len("-PRIVADA")], "PRIVADA"
    return n, resto, "PUBLICA"


def generar_indice(carpeta: pathlib.Path = G, validador: pathlib.Path = B, hoy: str = HOY) -> tuple[str, dict]:
    """Construye el markdown del índice agrupando por (numero, slug) para no pisar duplicados."""
    piezas = collections.defaultdict(dict)
    comentarios = 0
    for f in sorted(carpeta.glob("*.md")):
        if "comentario" in f.name:
            comentarios += 1
            continue
        parsed = parsear_nombre(f.name)
        if not parsed:
            continue
        n, slug, tipo = parsed
        texto = f.read_text(encoding="utf-8")
        titulo = next((l[2:].strip() for l in texto.splitlines() if l.startswith("# ")), f.name)
        args = ["--minimo", "0", "--maximo", "48000"] if tipo == "META" else ["--minimo", "50000", "--maximo", "84000"]
        r = subprocess.run([str(validador), str(f), *args], capture_output=True, text=True, check=False)
        primer_fallo = ""
        if r.returncode != 0:
            primer_fallo = next((l.strip().replace("ROJO", "", 1).strip() for l in r.stdout.splitlines() if "ROJO" in l), "fallo")
        piezas[(n, slug)][tipo] = {
            "fichero": f.name,
            "caracteres": len(texto),
            "estado": "VERDE" if r.returncode == 0 else "ROJO",
            "fallo": primer_fallo,
            "titulo": titulo,
        }

    por_numero = collections.Counter(n for n, _ in piezas)
    duplicados = sorted(n for n, c in por_numero.items() if c > 1)
    total_ficheros = sum(len(v) for v in piezas.values())

    lineas = [
        "# Índice único de publicaciones · La Bandita",
        "",
        (f"**Fecha de la medición:** {hoy} · **Carpeta:** `~/projects/guia-bandita/publicaciones` · "
        f"**Validador:** `validar_publicacion` (Rust) con los topes de cada variante (Meta 0–48.000; pública y privada 50.000–84.000)."),
        "",
        f"**{len(piezas)} piezas** · {total_ficheros} ficheros de publicación · {comentarios} comentarios fijados (fuera del índice).",
    ]
    if duplicados:
        aviso = ", ".join(f"{n:02d} ({por_numero[n]} tríos)" for n in duplicados)
        lineas.append(f"> **Aviso de numeración duplicada:** {aviso}.")
    lineas += [
        "",
        "## Estado por pieza",
        "",
        "| # | Título | Pública | Privada | Meta | Veredicto |",
        "|---:|---|---|---|---|---|",
    ]
    tot = collections.Counter()
    for n, slug in sorted(piezas):
        v = piezas[(n, slug)]
        celdas = []
        for tipo in ("PUBLICA", "PRIVADA", "META"):
            x = v.get(tipo)
            if not x:
                celdas.append("—")
                continue
            tot[x["estado"]] += 1
            celdas.append(f"{x['caracteres']:,} {x['estado']}")
        estados = [x["estado"] for x in v.values()]
        veredicto = "VERDE" if all(e == "VERDE" for e in estados) else "ROJO"
        tot[veredicto + "-pieza"] += 1
        titulo = next(iter(v.values()))["titulo"]
        titulo = re.sub(r"^Publicación \d+ · ", "", titulo)[:64]
        etiqueta = f"{n:02d} ({slug})" if por_numero[n] > 1 else f"{n:02d}"
        lineas.append(f"| {etiqueta} | {titulo} | " + " | ".join(celdas) + f" | **{veredicto}** |")

    lineas += ["", "## Resumen", "", "| Dato | Valor |", "|---|---:|"]
    for k, etiqueta in (("VERDE", "Variantes VERDE"), ("ROJO", "Variantes ROJO")):
        lineas.append(f"| {etiqueta} | {tot[k]} |")
    lineas.append(f"| Piezas todas VERDE | {tot['VERDE-pieza']} |")
    lineas.append(f"| Piezas con alguna variante ROJO | {tot['ROJO-pieza']} |")

    lineas += ["", "## Detalle de lo que falla", ""]
    hay = False
    for n, slug in sorted(piezas):
        for tipo, x in piezas[(n, slug)].items():
            if x["estado"] == "ROJO":
                hay = True
                lineas.append(f"- **{n:02d} {tipo}** (`{x['fichero']}`, {x['caracteres']:,} car.): {x['fallo'][:120]}")
    if not hay:
        lineas.append("- Nada: todas las variantes medidas pasan el molde.")

    lineas += [
        "",
        "## Cómo se regenera",
        "",
        "```bash",
        "python3 <este script>   # vuelve a medir todas las piezas con el validador actual",
        "```",
        "",
        "El índice se genera del contenido real: si una pieza cambia, se vuelve a ejecutar y cambia con ella.",
    ]

    resumen = {
        "piezas": len(piezas),
        "ficheros": total_ficheros,
        "comentarios": comentarios,
        "duplicados": duplicados,
        "verde": tot["VERDE"],
        "rojo": tot["ROJO"],
        "piezas_verde": tot["VERDE-pieza"],
        "piezas_rojo": tot["ROJO-pieza"],
    }
    return "\n".join(lineas) + "\n", resumen


def main():
    contenido, resumen = generar_indice()
    salida = pathlib.Path.home() / "projects/entorno-de-herramientas-de-trabajo/docs" / f"INDICE-PUBLICACIONES-{HOY}.md"
    salida.write_text(contenido, encoding="utf-8")
    print(f"escrito {salida}")
    print("  piezas:", resumen["piezas"], "· ficheros:", resumen["ficheros"],
          "· variantes VERDE:", resumen["verde"], "· ROJO:", resumen["rojo"],
          "· piezas todas VERDE:", resumen["piezas_verde"])


if __name__ == "__main__":
    main()
