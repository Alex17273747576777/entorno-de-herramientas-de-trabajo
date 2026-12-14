# Auditoría · kisara (fork)

**Fecha:** 2026-12-12 · **Licencia:** Apache-2.0 · **67 MB · 4.098 archivos**

## Qué es

Fork de Komikku ("A fork of Komikku with your desired & unique. It's still WIP..."). Lector de
manga Android. Repositorio del dueño: `Alex17273747576777/kisara`.

## Estructura

- Kotlin (2.847 `.kt`), XML (709), PNG (167), SQLDelight (111 `.sqm`, 70 `.sq`), KTS (26).
- Módulos: `app` (2.444), `domain`, `data`, `flagkit`, `i18n`, `source-api`,
  `presentation-core`, `core`.
- `docs/`: `r8_extension_breakage_analysis.md`, `research/`.

## Observaciones

1. `MATRIZ-VERSIONES.json` lo deja **sin medir** a propósito: no se rellena por analogía con
   AniZen. Para medirlo hay que leer su `gradle-wrapper.properties`, su catálogo de versiones y
   su `build.gradle`.
2. Comparte el ADN de Komikku/Mihon con ShinKu: mismas convenciones de extensiones y SQLDelight.
3. Sin SDK Android aquí: no se compila.
4. **Dicho por el dueño (12-dic), y verificado en parte:** el README nunca se actualizó y es en esencia
   el de Komikku, aunque la app tiene muchas más operaciones y características que Komikku. Y el APK es
   totalmente inestable, con desarrollo insuficiente.
   - *Verificado:* el README cita Komikku **16 veces** y su primera línea enlaza a `komikku-app.github.io`.
   - *Identidad real medida:* `applicationId = com.raen.kisara` (+ sufijo `.dev`), `namespace eu.kanade.tachiyomi`, versión **1.21.20 (12120)**.
   - *Causa de la inestabilidad, documentada en el propio repo:* `docs/r8_extension_breakage_analysis.md`
     mide que en Alpha (`isMinifyEnabled = false`) todo funciona, y en Beta/Stable con R8
     (`proguard-android-optimize.txt`) el stripping agresivo rompe la carga de extensiones, la
     ejecución nativa de QuickJS y la detección de fuentes multimedia. Es una causa raíz medida,
     no una queja.
   - *Consecuencia para la casa:* antes de proponer nada a kisara hay que leer ese informe entero y
     distinguir «inestable por R8» de «inestable por otra cosa». Un APK inestable no se arregla con
     un README bonito.

## Cobertura

Inventario completo (4.098 archivos), README, licencia y `docs/` listados. Auditoría estructural.
