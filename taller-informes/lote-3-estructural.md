# Auditoría estructural · lote 3 (los 7 repos restantes)

**Fecha:** 2026-12-12 · Descargados vía espejo por API. Lectura estructural completa (inventario de todos los archivos); lectura profunda por tandas cuando se pida una mejora concreta.

## AniZen · 30 MB · 2.276 archivos
Lector de manga Android (fork). Kotlin 1.306, XML 720, MD 47. Mantenedor medido en la armería: `salmanbappi/AniZen`.
Relación con lo ya trabajado: sus issues #100/#110/#99 y los 14 mudos están en el registro de la casa.

## orion-catalogo-audit · 41 MB · 83 archivos
Auditoría medible del catálogo de Orion Store: JSON 24, MD 20, Python 17. Repo propio de datos y compuertas, no un fork.

## Orion-Data · 2,9 MB · 33 archivos
Almacén de datos de Orion Store: YAML 9 (workflows), MD 6, Python 4.

## ruta-programacion-sistemas · 859 KB · 86 archivos
Ruta práctica de programación e ingeniería de sistemas en seis etapas. Python 46, MD 31. Material educativo propio.
**Auditoría profunda (12-dic):** `pytest laboratorios` fallaba al recolectar `test_sistema_experto.py` (`ModuleNotFoundError: sistema_experto`) porque nada añadía `laboratorios/` al path. Arreglo: `laboratorios/conftest.py` mínimo. Resultado: **13 pruebas en verde** (antes 9 + 1 error de colección). Empujado en `55fe2656` y leído de vuelta.

## anime-extensoes · 51 MB · 556 archivos
Catálogo compilado de extensiones de anime de Project Nox: 274 APK + 274 PNG + JSON. Fork/catálogo de binarios compilados; no se analizan APK uno a uno sin petición expresa (son artefactos de terceros).

## manga-extensoes · 3,4 MB · 10 archivos
Catálogo oficial de extensiones de manga de Project Nox: JSON 4 + PNG + miniaturas. Sin código fuente propio.

## edit · 11 MB · 349 archivos
Fork de FMHY (repositorio de referencia): MD 200, TS 46, Vue 33. Es un fork de documentación/código web ajeno: se audita estructura, no se reescribe.

## Cobertura y límites

- Inventario completo de los 7 (todo archivo contado y clasificado por extensión).
- No se leyeron línea a línea los binarios (APK, PNG) ni los forks de terceros completos: se declara como hueco, no se finge.
- Sin compilación en este entorno (no hay SDK Java aún): cualquier afirmación de build queda SIN_VERIFICAR.

## Identidad y licencia de cada uno (medida el 12-dic)

| Repo | Licencia medida | Reglas propias |
|---|---|---|
| orion-catalogo-audit | GPL (LICENSE) | sin AGENTS/CONTRIBUTING; README |
| Orion-Data | GPL + `LICENSE.md` propio | README |
| ruta-programacion-sistemas | **sin LICENSE visible** → sólo consulta hasta que declare una | README |
| anime-extensoes | AGPL-3.0 | README de Project Nox |
| manga-extensoes | AGPL-3.0 | README de Project Nox |
| edit | (fork FMHY) | `wiki.yml`; README |

**Hallazgo:** `ruta-programacion-sistemas` no declara licencia en el árbol. Conforme a la
práctica de la casa («sin licencia: sólo consulta»), no se copia nada de él hasta que su
dueño la declare.
