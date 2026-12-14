# Auditoría · AniZen

**Fecha:** 2026-12-12 · **Licencia:** Apache-2.0 (fork) · **30 MB · 2.276 archivos** · Kotlin 1.306 · XML 720

## Qué es

Cliente anime/películas para Android (min SDK 26, Jetpack Compose + Material3, Voyager,
SQLDelight, Injekt). `namespace eu.kanade.tachiyomi`, `applicationId app.anizen`. Desciende de
Anikku/Aniyomi pero su **historial git está aplastado** (root snapshot + `refs/original/*` de un
`filter-branch`): comparte **cero commits** con Anikku.

## Reglas propias (leídas de su `AGENTS.md`, 198 líneas)

1. **Git**: se trabaja en rama de feature o `preview` (integración/CI); se publica fusionando
   `preview` en `master`. **Nunca reescribir historia** (invalida tags y el esquema `r<commitCount>`).
   **Nunca abrir un PR**: se integra empujando a `preview`.
2. **Marcadores de procedencia**: cada línea añadida va entre `// ANZ -->` y `// ANZ <--`; los
   heredados (`// ANK`, `// KMK`, `// SY`, `// AY`) se conservan. Realidad medida: ~1.058 archivos
   cambiados desde el snapshot y solo 84 con marcador (R3 lo reporta, no bloquea).
3. **Strings/i18n**: las nuevas van a `i18n-ank/` (`AMR`); los módulos upstream congelados no se
   tocan (Weblate posee las traducciones).
4. **Verificación**: `spotlessCheck`, `detekt`, `:app:compileDebugKotlin`; sin SDK local, la CI es
   la comprobación de compilación.
5. **Fusión upstream** con base de contenido registrada (`.anizen/upstream.json`) y
   `scripts/anz-upstream.sh report|merge`; nunca `git merge anikku/master` (663 conflictos) ni
   `filter-branch`/`rebase --root`.
6. **Guard de procedencia R1–R4** (`scripts/check-provenance.sh`): R1/R2 fallan, R3/R4 avisan.

## Relación con nuestra casa

- Es uno de los repos sobre los que ya trabajamos: #100 (cerrado, `launchIO` en `6f843eabf`),
  #110 (`UpdateQueue.kt`: 8 pruebas, 6/6 sabotajes), #99 (techo 8 MiB justificado).
- Su regla «nunca PR» debe respetarse si abrimos trabajo ahí: issue primero y sin pull request.
- Sin SDK Android en este entorno: cualquier afirmación de compilación queda SIN_VERIFICAR.

## Cobertura

Inventario completo (2.276 archivos), `README.md` completo (153 líneas), `CONTRIBUTING.md` (88), `AGENTS.md` (198) y `docs/` (ANIME4K_GUIDE, PRO_PLAYER_GUIDE, AUDIT_SUMMARY_MARCH_2026). Lectura línea a línea del código Kotlin fuera de alcance por tamaño: auditoría estructural.

## Datos recogidos del README y de su auditoría propia

- Motor multimedia: shaders Anime4K, interpolación de movimiento (hasta 120/144 fps), MPVFX, cambio
  dinámico de MediaCodec, AniSkip, PiP, editor de `mpv.conf`/`input.conf`, zoom por pinza, subtítulos
  externos, memoria de stream por anime, gestos de reproducción, corrección de tono, temporizador.
- Descargador 1DM-style con HLS/DASH nativos, reanudación por partes, pre-asignación de espacio
  (buffer de 200 MB), ensamblado atómico y prefetch del siguiente episodio.
- Feeds personalizables, 22 paletas, glassmorphism (Haze), estadísticas de comportamiento y
  diagnóstico de extensiones con mapeo al repositorio GitHub de origen.
- Auditoría propia (marzo 2026): `Precision.INEXACT` para escalado de imágenes, decodificación
  concurrente 12–16 hilos, descargas multi-hilo con `FileChannel.transferTo`, SAF con Mutex.
  Hoja de ruta propuesta: caché SAF, pre-asignación en disco, escalado térmico adaptativo, baselines.
