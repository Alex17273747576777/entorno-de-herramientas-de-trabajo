#!/usr/bin/env python3
"""recortar_meta.py · deja las versiones Meta por debajo del corte medido de la plataforma.

Medido el 2026-12-15: Meta cortó la publicación 01-META en el carácter 49.166 de 50.148.
Con margen se usa un tope de 48.000.

Qué hace : quita PARTES ENTERAS del cuerpo (desde la última hacia atrás) hasta caber,
           conserva siempre el cierre (firma, meme, notas y secciones obligatorias) y deja
           una nota declarando qué partes se omitieron.
Qué no hace: no corta a mitad de frase, no toca las versiones públicas ni privadas.
"""
import os
import pathlib
import re
import sys

CAP = int(os.environ.get("META_CAP", "48000"))
G = pathlib.Path.home() / "projects" / "guia-bandita" / "publicaciones"
INICIO_CIERRE = re.compile(r"^## .*(?:Compartir sin enlaces|Preguntas frecuentes|🔗 Enlaces|Cómo se verificó|Lo que se probó|Veredicto|Huecos declarados|Actualización)", re.MULTILINE)
PARTE = re.compile(r"^# La Bandita \d+ · .*$", re.MULTILINE)


def recortar(texto: str) -> tuple[str, list[str]]:
    if len(texto) <= CAP:
        return texto, []
    m = INICIO_CIERRE.search(texto)
    if not m:
        return texto, []
    cuerpo, cierre = texto[:m.start()], texto[m.start():]
    quitadas = []
    while len(cuerpo) + len(cierre) > CAP:
        partes = list(PARTE.finditer(cuerpo))
        if len(partes) > 1:
            ultima = partes[-1]
            quitadas.append(ultima.group(0)[:60])
            cuerpo = cuerpo[:ultima.start()].rstrip()
        else:
            # respaldo: piezas con encabezados «## …» (no «# La Bandita»).
            # NUNCA se toca lo anterior a la primera parte: la cabecera (mapa, en una página) se queda.
            primera_parte = cuerpo.find("\n# La Bandita")
            secciones = [m for m in re.finditer(r"^## .*$", cuerpo, re.MULTILINE)
                         if primera_parte == -1 or m.start() > primera_parte]
            if len(secciones) <= 1:
                break
            ultima = secciones[-1]
            quitadas.append(ultima.group(0)[:60])
            cuerpo = cuerpo[:ultima.start()].rstrip()
        if cuerpo.endswith("---"):
            cuerpo = cuerpo[:-3].rstrip()
    if len(cuerpo) + len(cierre) > CAP:
        # último recurso: corta en un borde de párrafo (nunca a mitad de frase)
        limite = CAP - len(cierre) - 1
        if 0 < limite < len(cuerpo):
            corte = cuerpo.rfind("\n\n", 0, limite)
            if corte > 0:
                quitadas.append("…" + cuerpo[corte:].strip()[:50])
                cuerpo = cuerpo[:corte].rstrip()
    nota = ("\n\n**Nota de recorte para Meta (15-dic):** esta versión se recortó al límite medido de la "
            "plataforma (~49.166 caracteres; Meta cortó la entrada ahí). Se omitieron partes del cuerpo: "
            + " · ".join(q.strip().rstrip(".:") for q in quitadas) +
            ". El cierre completo (firma, meme, notas) se conserva. La versión íntegra está en la pública "
            "y en la privada.\n") if quitadas else ""
    return cuerpo + "\n\n" + cierre.rstrip() + nota, quitadas


def main() -> int:
    for f in sorted(G.glob("*-META.md")):
        t = f.read_text(encoding="utf-8")
        nuevo, quitadas = recortar(t)
        if quitadas:
            f.write_text(nuevo, encoding="utf-8")
            print(f"  {f.name:44s} {len(t):6d} → {len(nuevo):6d}  (omitidas {len(quitadas)} partes)")
        else:
            print(f"  {f.name:44s} {len(t):6d}  ya cabe")
    return 0


if __name__ == "__main__":
    sys.exit(main())
