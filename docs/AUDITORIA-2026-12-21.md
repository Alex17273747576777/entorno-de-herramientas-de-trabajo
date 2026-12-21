# Auditoría · 2026-12-21

**Objeto:** el taller en `~/projects/entorno-de-herramientas-de-trabajo` y sus proyectos asociados.
**Método:** cada dato viene de una salida de herramienta; lo no medido se declara.

## 1 · Entorno (verificado hoy)

| Comprobación | Resultado |
|---|---|
| Fecha y hora | 2026-12-21, 08:01 AST / 12:01 UTC |
| Workspace | `main` = `origin/main` · árbol limpio |
| `guia-bandita` | rama `fork/14-brujula` = `origin/fork/14-brujula`; `origin/main` sin cambios |
| Automatización trimestral | `aut_295d6060a001wZ6302L8l2LVOt` activa · próxima 2027-01-01 09:00 |

## 2 · Pieza 14 `14-la-brujula-tranquila` · COMPLETA

| Versión | Caracteres | Veredicto |
|---|---:|---|
| Pública | 50.648 | VERDE |
| Privada | 50.723 | VERDE |
| Meta | 47.341 | VERDE (tope 48.000) |

Persistida en la rama `fork/14-brujula` (`0f83643`), sin tocar `main`. Relevo: `docs/RELEVO-14-BRUJULA-2026-12-20.md`.

## 3 · `la-bandita-archivo`: repositorio perdido, contenido en parte localizado

- El repositorio remoto **ya no existe** (404, retirado por su dueño).
- **Contenido editorial preservado** en dos copias locales:
  - `~/projects/guia-bandita/archivo-viejo/contenido`: **1.086 ficheros · 95 MB · 427 piezas .md** más docs.
  - `~/projects/entorno-de-herramientas-de-trabajo/proyectos/la-bandita-archivo`: 54 ficheros · 17 MB (reglas, actas, sellos, idiomas).
- **No localizado**: el conjunto `guia-maestra/datos/apps/*.json` que usaba `verificar_enlaces`. Se buscó en ambas copias y en los ZIP/TAR de `/sdcard` y del home; no está. Conclusión: **no se puede restaurar desde esta máquina**; hace falta un respaldo externo o un nuevo conjunto de fichas.

## 4 · `normas-de-diseno`: los issues #1 y #2 ya tienen su criterio cumplido

Verificado contra el árbol real del remoto (`main`, último push 2026-12-13):

- **#1** · criterio `06-auditar-publicado.sh` → existe en `procedimientos/06-auditar-publicado.sh`.
- **#2** · criterio `censo/AAAA-MM-DD.json` + diff entre los dos últimos → existen `censo/censo-2026-11-08.json.gz`, `censo/censo-2026-11-17.json.gz` y `procedimientos/07-diff-de-censos.py`.

No hay que reabrirlos: el criterio está implementado en el repositorio.

## 5 · Lo que queda abierto

| Pendiente | Estado |
|---|---|
| Comentarios de duplicados en `ShinKu#75` y `AniZen#113` | Requiere tu visto bueno: es una acción pública |
| Pieza 06 y su PRIVADA | Las lleva la conversación original; no se tocan desde aquí |
| Fusión de la rama `fork/14-brujula` a `main` | Lista; la decide el dueño del repo |
| `la-bandita-archivo` | Sin respaldo accesible desde aquí (declarado) |

## 6 · Incidencias de esta ronda

- `generar_variantes` estaba compilado antes del arreglo de TLD y daba un ROJO falso para la META de la 14. Recompilado desde su fuente: VERDE. Declarado y corregido.
