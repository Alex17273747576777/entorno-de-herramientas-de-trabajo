# REORGANIZACIÓN DE REPOS PROPIOS · auditoría 2026-12-27 (fase 1)

**Qué es esto:** inventario real de la raíz de cada repo propio, normas de commits
propuestas para adoptar en todos, y backlog de reordenación por repo. Es la fase 1
(auditar y normar); los movimientos de carpetas van repo a repo, con su propia
verificación, sin mezclarlos en un solo cambio.

## Repos propios (los que mandamos nosotros)

| Repo | Visibilidad | Rama | Raíz (resumen) | Estado del orden |
|---|---|---|---|---|
| `entorno-de-herramientas-de-trabajo` | público | main | `Makefile README docs bin lib/tests taller* reglas proyectos equipo kits…` | disperso pero mapeado; es el taller |
| `la-bandita-archivo` | público (recién creada en GitHub 2026-12-27) | main | `CORAZON CIMIENTOS PROCESOS REGLAS SKILLS tools docs guia-maestra guia-bandita…` | casa de reglas; ordenada por capas y sellada |
| `guia-bandita` | privado | main (+ forks) | `00-* publicaciones partes archivo-viejo borradores…` | **migrada** el 2026-12-27 a `la-bandita-archivo/guia-bandita/`; el origen queda histórico |
| `normas-de-diseno` | público | main | `NORMAS REGLAS SKILLS procedimientos tests censo…` | ordenada; es la fuente de normas |
| `ruta-programacion-sistemas` | público | main | `etapas guias laboratorios tests cheatsheets…` | ordenada por etapas |
| `orion-catalogo-audit` | público | main | `datos herramientas informe infra pruebas…` | ordenada; datos + herramientas |
| `Orion-Data` | público | main | `apps.json client assets workers scripts…` | datos; JSON en raíz (su formato lo pide) |
| `deepsync-sync` | privado | main | solo `README.md` | vacío útil: decidir si se archiva, se le da contenido o se borra |

En GitLab/Codeberg existen además `entorno-de-herramientas-de-trabajo`,
`la-bandita-archivo` y `orion-catalogo-audit` como espejos (con `backup/pre-sync-*`
de sus historias previas). GitHub es la canónica de `entorno` y `la-bandita-archivo`.

## Repos ajenos / forks del ecosistema (no reestructurar)

`ShinKu`, `Kototoro`, `kisara`, `AniZen`, `anime-extensoes`, `manga-extensoes` y
`edit` (FMHY) son código de terceros: de ellos solo salen parches mínimos aguas
arriba (issues/PRs), nunca reordenaciones nuestras de su árbol.

## Normas de commits propuestas (a adoptar en todos los repos propios)

1. **Formato:** `tipo(alcance): resumen` en español, minúsculas, sin punto final.
   Tipos: `docs`, `rust`, `ci`, `fix`, `feat`, `chore`, `release`.
   Ejemplos reales: `ci: ruff en verde (…)` · `docs: benchmark 9 (…)` ·
   `portero: SDK y taller reales (…)` · `chore: versiona .coverage (…)` ·
   `G7 citas fechadas + contar_herramientas (…)` (estilo corto de la casa).
2. **Alcance corto y honesto:** qué cambió, no por qué en el título (el porqué va
   en el cuerpo del commit o en el documento que lo acompaña).
3. **Antes de empujar:** guardianes en verde (`guard` en el taller; la vara en la
   casa), CI del repo en verde, y nada de secretos: tokens/API keys jamás en el
   árbol (viven en el almacén local `600`); `.gitignore` debe excluirlos siempre.
4. **Qué sí se versiona:** código, scripts, configuración no sensible, tests,
   informes y artefactos de reproducibilidad (incl. `.coverage`, por decisión
   expresa del 2026-12-25). Los binarios regenerables (`target/`, `bin/`) no:
   se reproducen con el build versionado.
5. **Ramas:** `main` canónica; trabajo en rama `fork/<pieza>` o `tema/<slug>`;
   nada de force-push a una `main` protegida sin rama backup previa en el remoto.
6. **Sincronía de forjas:** tras cada cierre, `main` queda igual en GitHub (canónica),
   GitLab y Codeberg, verificado con `git ls-remote` en las tres. Si una forja no
   responde, se declara pendiente con su causa (p. ej. 504) y se reintenta; no se
   declara sincronizado.

## Estructura raíz esperada por tipo de repo

- **Casa (`la-bandita-archivo`):** ley en `CORAZON/CIMIENTOS/REGLAS`, proceso en
  `PROCESOS`, oficio en `SKILLS`, herramientas en `tools/`, contenido en `docs/`,
  `guia-maestra/` y `guia-bandita/`. Nada suelto en la raíz fuera de los documentos
  fundacionales y el `Makefile`.
- **Taller (`entorno-de-herramientas-de-trabajo`):** `Makefile` como puerta,
  `bin/` lanzadores, `taller-herramientas/` + `taller-rust/` (pares), `docs/`
  informes, `proyectos/` copias ajenas con manifiesto, `reglas/` normas duras.
- **Datos (`Orion-Data`, `orion-catalogo-audit`):** datos junto a su manifiesto y
  herramientas que los generan; JSON raíz solo si el formato publicado lo exige.
- **Forks ajenos:** intactos; nuestros cambios, como parches mínimos arriba.

## Backlog de reordenación (en orden, uno a uno)

1. `la-bandita-archivo`: terminar la sincronía de Codeberg cuando responda (backup +
   force desde la canónica GitHub). Hecho el resto el 2026-12-27.
2. `entorno-de-herramientas-de-trabajo`: mapa de carpetas raíz (`armeria`,
   `espacio-unico`, `nox`, `piezas`, `muestras`) con destino declarado en el README
   del repo; mover solo con enlaces/manifiestos actualizados y `make todo` en verde.
3. `deepsync-sync`: decidir destino (archivar con README que apunte a la canónica,
   darle el sistema de sincronización cuando se recupere, o borrarlo).
4. Resto de propios: ya ordenados por tipo; solo aplicar las normas de commits y
   verificar que su README diga qué es, dónde va cada cosa y cómo se verifica.

*Auditoría generada el 2026-12-27 desde la API de GitHub (raíces reales por repo).
Sin movimientos destructivos en esta fase.*
