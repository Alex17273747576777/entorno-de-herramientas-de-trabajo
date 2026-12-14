# Estado vivo de la cuenta · verificado 2026-12-13

**Método:** API de GitHub en vivo (`users/…/repos`, `repos/…/commits/<rama>`), no memoria.
Datos guardados: `_trabajo/repos-vivo.json` y `_trabajo/estado-vivo-2026-12-13.json`.

## 13 repositorios vivos, con su cabeza verificada

| Repo | Cabeza (rama por defecto) | Fecha del commit |
|---|---|---|
| ruta-programacion-sistemas | `55fe2656` · *laboratorios: conftest.py…* | 2026-12-13 14:11 UTC |
| normas-de-diseno | `80445369` · *reglas: 13-24 nacidas de…* | 2026-12-13 14:01 UTC |
| la-bandita-archivo | `c008c88d` · *Reglas: G7 distingue cit…* | 2026-12-12 23:08 UTC |
| ShinKu | `6067eaa3` · *Release ShinKu 2.8.8* | 2026-12-09 03:30 UTC |
| entorno-de-herramientas-de-trabajo | `060a9294` · *ojo multi paralelo…* | 2026-12-08 01:14 UTC |
| Kototoro | `656f3ecd` · *ci: workflow filtrado…* | 2026-12-06 03:59 UTC |
| kisara | `58c62641` · *fix(player): los fichero…* | 2026-12-06 03:13 UTC |
| AniZen | `62cbfd94` · *chore: bump version…* | 2026-12-02 04:14 UTC |
| orion-catalogo-audit | `a8f78abd` | 2026-11-30 02:30 UTC |
| Orion-Data | `73381039` | 2026-11-29 19:21 UTC |
| anime-extensoes | `803b7394` | 2026-11-21 06:58 UTC |
| manga-extensoes | `6a0dcd14` | 2026-11-21 09:01 UTC |
| edit | `ce8fe1ba` | 2026-11-20 12:40 UTC |

## Lo que este chequeo en vivo corrige

1. **13 repos, no 14**: la cifra anterior contaba de más; la API dice 13.
2. **Nuestros tres pushes son las cabezas actuales**: `la-bandita-archivo`, `normas-de-diseno` y
   `ruta-programacion-sistemas`. La subida «correspondiente» de esos resultados está hecha y
   verificada en vivo.
3. **ShinKu**: la cabeza es la release 2.8.8 (`6067eaa3`), y su `PROJECT_MEMORY.md` dice que no
   quedan issues abiertos mientras la API muestra **6** (#43, #61, #68, #70, #72, #74). La
   memoria del proyecto va por detrás del mundo; se cree a la API, no a la memoria.
4. **Los forks de terceros** (Kototoro, kisara, AniZen, edit, etc.) no se modifican: son de otros
   dueños y nuestro deber es analizarlos, no tocarlos.

## Lo que falta para completar la lectura «en vivo»

- Commits y pushes: hecho (cabeza de cada rama por defecto).
- Issues: censo vivo (87 abiertos) y triaje inicial; falta el detalle de los repos no leídos.
- Subida: la de los tres repos propios, hecha. Los informes de auditoría quedan en el taller
  hasta que se decida su sitio público.
