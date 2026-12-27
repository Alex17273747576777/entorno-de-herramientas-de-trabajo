#!/usr/bin/env python3
"""generar-mega-censo.py · compone el informe legible del censo a partir de su JSON."""
import json
import pathlib
import subprocess

RAIZ = pathlib.Path.home() / "projects/entorno-de-herramientas-de-trabajo/taller-informes/mega-censo-2026-12-22"
CENSO = RAIZ / "censo.json"

CALIDAD = {
    "Harrys-HQ/ShinKu": "12 módulos · 1.562 .kt · 213.115 líneas · 407 @Test · 56 vuln. medias · 35 posibles secretos",
    "Kototoro-app/Kototoro": "16 módulos · 5.139 .kt · 826.973 líneas · 7.340 @Test · 315 vuln. medias · 108 posibles secretos",
    "salmanbappi/AniZen": "21 módulos · 1.601 .kt · 203.629 líneas · 154 @Test · 130 vuln. medias · 29 posibles secretos",
    "hazptr/neiro": "1.210 .kt · 154.643 líneas · 17 vuln. medias · 5 posibles secretos",
    "miyomiorg/Miyomi": "370 .ts/.tsx · 51.779 líneas · 3 vuln. medias · 26 posibles secretos",
}
DEPS = {
    "Harrys-HQ/ShinKu": "76 declaradas (Gradle)",
    "Kototoro-app/Kototoro": "153 declaradas (Gradle)",
    "salmanbappi/AniZen": "35 declaradas (Gradle)",
    "hazptr/neiro": "120 declaradas (Gradle)",
    "miyomiorg/Miyomi": "92 npm",
}


def readme(repo: str) -> str:
    r = subprocess.run(["gh", "api", f"repos/{repo}/readme", "--jq", ".size"], capture_output=True, text=True, check=False)
    if r.returncode != 0:
        return "sin README"
    return f"README presente ({int(r.stdout.strip()):,} bytes)"


d = json.loads(CENSO.read_text(encoding="utf-8"))
for r in d["repositorios"]:
    if "404" in r.get("estado", ""):
        continue
    r["documentacion"] = readme(r["recurso"])
    r["calidad_codigo"] = CALIDAD.get(r["recurso"], "no medido en esta app (requiere clonar)")
    r["dependencias_externas"] = DEPS.get(r["recurso"], "no medido")
CENSO.write_text(json.dumps(d, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")

lineas = [
    "# Mega-censo del ecosistema · muestra validada (2026-12-22)",
    "",
    "**Qué es:** la primera pasada del censo de recursos de Miyomi con el árbol de forks, sobre una muestra de 15 recursos del linaje. Los datos completos están en `censo.json` y `censo.csv`; aquí va el resumen legible.",
    "**Método:** API de GitHub con `gh` (fichero `taller-herramientas/censo-ecosistema.py`). Forks ordenados por estrellas y **topados a 50 por recurso**; un fork más allá del tope no se lista (declarado).",
    "",
    "## 1 · Recursos censados",
    "",
    "| Recurso | URL | Rama | ★ | Forks (decl./listados) | Licencia | Último push | Estado | Documentación |",
    "|---|---|---|---:|---:|---|---|---|---|",
]
for r in d["repositorios"]:
    if "404" in r.get("estado", ""):
        lineas.append(f"| {r['recurso']} | {r['url']} | — | — | — | — | — | {r['estado']} | — |")
        continue
    n = len(r.get("forks_listados", []))
    lineas.append(
        f"| {r['recurso']} | {r['url']} | {r['rama_principal']} | {r['estrellas']} | {r['forks_declarados']}/{n} | {r['licencia']} | {r['ultimo_push']} | {r['estado']} | {r['documentacion']} |"
    )

lineas += [
    "",
    "## 2 · Calidad de código y dependencias (lo medido antes)",
    "",
    "| Recurso | Calidad (análisis estático) | Dependencias |",
    "|---|---|---|",
]
for r in d["repositorios"]:
    if "404" in r.get("estado", ""):
        continue
    lineas.append(f"| {r['recurso']} | {r['calidad_codigo']} | {r['dependencias_externas']} |")

lineas += [
    "",
    "## 3 · Forks: rama y estrellas (los tres primeros de cada recurso)",
    "",
]
for r in d["repositorios"]:
    if "404" in r.get("estado", "") or not r.get("forks_listados"):
        continue
    top = sorted(r["forks_listados"], key=lambda f: -(f.get("estrellas") or 0))[:3]
    lineas.append(f"- **{r['recurso']}** ({len(r['forks_listados'])} listados de {r['forks_declarados']} declarados):")
    for f in top:
        lineas.append(f"  - {f['recurso']} · rama `{f['rama_principal']}` · ★{f['estrellas']} · {f['licencia']} · push {f['ultimo_push']}")

lineas += [
    "",
    "## 4 · Correcciones y hallazgos de esta pasada",
    "",
    "- **Hyoukan se llamaba Houri**: lo confirman la descripción del repositorio y su README («Formerly known as Houri»). Hay que corregir el nombre anterior en la base de datos y revisar enlaces y metadatos.",
    "- **El repositorio de Kotatsu es `KotatsuApp/Kotatsu`**, no el que supuse: la primera consulta dio 404 y se corrigió con el catálogo. Y **está archivado** (★9.013), lo que explica que sus herederos (Usagi, Kototoro…) sigan vivos.",
    "- **Nessuki** (churchesyt) existe (★1) y su descripción dice «basado en AniZen», pero GitHub **no lo marca como fork** (`fork=false`): es un derivado declarado, no un fork formal.",
    "- **Nessu** (churchesyt) existe (★2) y **sí es fork** de `komikku-app/komikku`, como indicaba el usuario.",
    "- **Usagi** es fork de Kotatsu (`UsagiApp/Usagi`, ★323).",
    "",
    "## 5 · Lo que este censo NO cubre todavía",
    "",
    "- Los **186 apps y 67 extensiones** completos del catálogo: esta pasada es una muestra de 15.",
    "- **Todos los forks**: el tope de 50 por recurso deja fuera derivados de Mihon, Komikku, Kavita, etc.",
    "- **GitLab y Codeberg**: el script es de GitHub; esas plataformas se consultan con `consultar_forja` en la siguiente fase.",
    "- **Calidad de código y dependencias de los no clonados**: requieren clonar cada uno (`--clonar` lo hace, uno a uno).",
    "",
    "## 6 · Rutina semanal propuesta (la del usuario, con sus comandos)",
    "",
    "1. **Recopilación:** bajar `https://miyomi.app/api/apps` y `.../extensions` a JSON fechado; comparar con el anterior.",
    "2. **Escaneo:** `python3 taller-herramientas/censo-ecosistema.py --repos lista.txt --json censo.json --csv censo.csv --forks --max-forks 50`.",
    "3. **Clasificación:** revisar `censo.csv` (URL, rama, ★, forks, licencia, último push, estado).",
    "4. **Marcado:** anotar en el informe los que pidan actualización, issue o retirada, con justificación.",
    "5. **Reporte:** este mismo documento, regenerado con el nuevo JSON.",
    "6. **Envío a Mikio:** compartirlo con las prioridades ordenadas.",
    "",
    "## 7 · Huecos declarados",
    "",
    "- No se clonaron los 15 recursos en esta pasada: la calidad de código de los no auditados es «no medido».",
    "- El campo de documentación mide el README por la API, no su calidad.",
    "- Los forks se topan a 50; los datos completos de cada página quedan en GitHub.",
    "- No se han abierto issues en Miyomi: eso va después de acordar el mega-censo con Mikio.",
]
salida = RAIZ / "INFORME.md"
salida.write_text("\n".join(lineas) + "\n", encoding="utf-8")
print("escrito", salida, "·", salida.stat().st_size, "bytes")
