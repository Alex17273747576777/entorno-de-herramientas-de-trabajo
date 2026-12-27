#!/usr/bin/env python3
"""Genera el censo filtrado de Appteka en Markdown a partir de la cosecha de Orion,
el enriquecimiento puntual de GitHub y la información de repos ya auditada."""
import collections
import datetime
import json
import os
import pathlib

T = pathlib.Path(os.environ["TMPDIR"])
HOY = datetime.date.today()
CATEGORIAS = ["Comics", "Books & Reference", "TV", "Entertainment", "Video Players & Editors"]

filas = json.loads((T / "appteka-filtrado.json").read_text(encoding="utf-8"))
info = json.loads((T / "info-repos.json").read_text(encoding="utf-8"))
enri = json.loads((T / "enriquecido.json").read_text(encoding="utf-8")) if (T / "enriquecido.json").exists() else {}

# Lenguajes: se declaran solo las equivalencias que unifican variantes de nombre.
LENGUAJES = {
    "Jupyter Notebook": "Python (Jupyter)",
    "Objective-C++": "Objective-C++",
    "C Sharp": "C#",
    "Csharp": "C#",
    "Shell/Bash": "Shell",
    "Bash": "Shell",
}


def normaliza_lenguaje(x):
    if not x:
        return "sin dato"
    return LENGUAJES.get(x.strip(), x.strip())


def datos_repo(repo):
    """(lenguaje, descripción, última fecha de GitHub o None, estrellas, archivado)."""
    if repo in enri and "error" not in enri[repo]:
        d = enri[repo]
        fecha = (d.get("pushed_at") or "")[:10] or None
        return d.get("language"), d.get("description"), fecha, d.get("stars") or 0, bool(d.get("archived"))
    if repo in info:
        d = info[repo]
        return (d.get("primaryLanguage") or {}).get("name"), d.get("description"), None, d.get("stargazerCount") or 0, False
    return None, None, None, 0, False


def actividad(fecha_iso):
    if not fecha_iso:
        return "sin dato"
    f = datetime.date.fromisoformat(fecha_iso)
    dias = (HOY - f).days
    if dias <= 90:
        return "alto"
    if dias <= 365:
        return "medio"
    return "bajo"


def celda(x, tope=140):
    x = "" if x is None else str(x)
    x = " ".join(x.split()).replace("|", "\\|")
    return x[:tope] + ("…" if len(x) > tope else "")


tabla = []
for f in filas:
    repo = f["repo"]
    lenguaje, descripcion, fecha_gh, estrellas, archivado = datos_repo(repo)
    fecha_tienda = (
        datetime.datetime.fromtimestamp(f["time"], datetime.UTC).date().isoformat() if f.get("time") else None
    )
    fecha = fecha_gh or fecha_tienda
    origen = "GitHub" if fecha_gh else ("tienda" if fecha_tienda else "sin dato")
    tabla.append({
        "nombre": f["nombre"],
        "categoria": f["categoria"],
        "lenguaje": normaliza_lenguaje(lenguaje),
        "actividad": actividad(fecha),
        "fecha": fecha or "sin dato",
        "origen": origen,
        "descripcion": descripcion or "sin dato",
        "repo": repo,
        "source_url": f["source_url"],
        "estrellas": estrellas,
        "archivado": archivado,
    })

# Sin filas duplicadas: por nombre normalizado + repositorio (los paquetes ya eran únicos).
vistos = set()
unicas = []
for r in tabla:
    clave = (r["nombre"].strip().lower(), r["repo"] or r["source_url"])
    if clave in vistos:
        continue
    vistos.add(clave)
    unicas.append(r)
tabla = unicas

orden_act = {"alto": 0, "medio": 1, "bajo": 2, "sin dato": 3}
# por nivel de actividad y, dentro de cada nivel, lo más reciente primero
tabla.sort(key=lambda r: (orden_act[r["actividad"]], "".join(chr(0x10FFFF - ord(c)) for c in r["fecha"])))

por_cat = collections.Counter(r["categoria"] for r in tabla)
por_act = collections.Counter(r["actividad"] for r in tabla)
por_leng = collections.Counter(r["lenguaje"] for r in tabla)
con_desc = sum(1 for r in tabla if r["descripcion"] != "sin dato")
con_leng = sum(1 for r in tabla if r["lenguaje"] != "sin dato")
con_gh = sum(1 for r in tabla if r["origen"] == "GitHub")

lineas = [
    "# Censo filtrado de Appteka · aplicaciones de código abierto",
    "",
    f"**Fecha:** {HOY.isoformat()} · **Fuente del censo:** cosecha de Appteka en `orion-catalogo-audit` (`datos/appteka-open-source.json`, 9.671 apps de código abierto, paquetes únicos) · **Enriquecimiento:** API de GitHub consultada hoy para los repositorios que faltaban.",
    "",
    "## Qué contiene y qué se filtró",
    "",
    "Del conjunto completo de código abierto (9.671 apps), se conservan las categorías de lectura y media:",
    "",
    "| Categoría | Filas |",
    "|---|---:|",
]
for c in CATEGORIAS:
    lineas.append(f"| {c} | {por_cat.get(c, 0)} |")
lineas += [
    f"| **Total** | **{len(tabla)}** |",
    "",
    "El resto de categorías (Tools con 4.314, Games, Music & Audio, etc.) se dejó fuera para que el fichero sea legible; el JSON completo sigue en la fuente.",
    "",
    "## Resumen medido",
    "",
    "| Dato | Valor |",
    "|---|---:|",
    f"| Filas finales (sin duplicados) | {len(tabla)} |",
    f"| Repetidas retiradas (mismo nombre y repositorio) | {len(filas) - len(tabla)} |",
    f"| Con lenguaje principal | {con_leng} |",
    f"| Con descripción | {con_desc} |",
    f"| Con fecha de GitHub | {con_gh} |",
]
for k in ("alto", "medio", "bajo", "sin dato"):
    lineas.append(f"| Actividad {k} | {por_act.get(k, 0)} |")
lineas += [
    "",
    "**Lenguajes más frecuentes:** " + " · ".join(f"{k} {v}" for k, v in por_leng.most_common(10)),
    "",
    "## Cómo se lee cada columna",
    "",
    "- **Tipo (categoría):** la categoría que declara Appteka, con su nombre en inglés (ya normalizado por la fuente).",
    "- **Lenguaje:** `primaryLanguage` de GitHub. Si el repositorio no se pudo consultar, `sin dato` (no se adivina).",
    "- **Actividad:** `alto` si la última actualización es de hace 90 días o menos; `medio` hasta 365; `bajo` más antigua; `sin dato` si no hay fecha.",
    "- **Última actualización y origen:** la fecha más reciente disponible; `GitHub` es el último push del repositorio, `tienda` es la fecha del fichero en Appteka.",
    "- **Descripción:** la del repositorio en GitHub; `sin dato` si no declara ninguna.",
    "- **Sin duplicados:** una fila por paquete (los 9.671 paquetes ya eran únicos) y por nombre+repositorio.",
    "",
    "## Tabla",
    "",
    "| # | Nombre | Tipo (categoría) | Lenguaje | Actividad | Última actualización | Origen | Descripción | Repositorio |",
    "|---:|---|---|---|---|---|---:|---|---|",
]
for i, r in enumerate(tabla, 1):
    repo = f"[{r['repo']}](https://github.com/{r['repo']})" if r["repo"] else f"[enlace]({r['source_url']})"
    if r["archivado"]:
        repo += " ⚠archivado"
    lineas.append(
        f"| {i} | {celda(r['nombre'], 60)} | {r['categoria']} | {r['lenguaje']} | {r['actividad']} | {r['fecha']} | {r['origen']} | {celda(r['descripcion'])} | {repo} |"
    )

lineas += [
    "",
    "## Huecos declarados",
    "",
    f"- **{len(tabla) - con_leng} filas sin lenguaje** y **{len(tabla) - con_desc} sin descripción**: son repositorios no consultables o sin esos datos en GitHub; se dejan vacíos, no se inventan.",
    "- **No es una medición en vivo**: el censo de Appteka es la cosecha guardada en `orion-catalogo-audit` (2026-11-30) y las fechas de GitHub son de hoy. Una app puede haber cambiado entre las dos.",
    "- **80 filas** cuyo origen no es GitHub (GitLab, Codeberg, SourceForge…) no tienen lenguaje ni descripción de GitHub; llevan su enlace directo.",
    "- No se midieron permisos, firmas ni comportamiento de las apps: esto es un censo, no una auditoría de seguridad.",
]
salida = pathlib.Path(os.environ["HOME"]) / f"projects/entorno-de-herramientas-de-trabajo/taller-informes/appteka-oss-filtrado-{HOY}.md"
salida.parent.mkdir(parents=True, exist_ok=True)
salida.write_text("\n".join(lineas) + "\n", encoding="utf-8")
print(f"escrito {salida} · {salida.stat().st_size} bytes · filas {len(tabla)}")
print(f"  con lenguaje {con_leng} · con descripción {con_desc} · con fecha GitHub {con_gh}")
