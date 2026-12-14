# Auditoría · ShinKu (fork)

**Fecha:** 2026-12-12 · **Licencia:** Apache-2.0 · **71 MB · 2.245 archivos**

## Qué es

Fork de TachiyomiSY/Mihon ("modern, rebranded and enhanced fork"), app Android de lectura de
manga. Repositorio del dueño: `Alex17273747576777/ShinKu`.

## Estructura

- Kotlin (1.541 `.kt`), XML de recursos (368), 46 `.sqm`/26 `.sq` (SQLDelight), 59 `.md`.
- Módulos: `app` (1.300 archivos), `domain`, `data`, `presentation-core`, `core`, `source-api`,
  `i18n`.
- `docs/` (115 archivos) con `architecture.md`, `design/`, `benchmarks/`, `faq/`,
  `extension-safeguards.md`, changelog.

## Reglas propias (leídas de `AGENTS.md` 31 líneas y `CONTRIBUTING.md` 25)

1. **Memoria del proyecto**: leer `PROJECT_MEMORY.md` al empezar; `docs/project-review.md` es un
   backlog de observaciones en un commit concreto, no prueba del comportamiento de hoy.
2. **Construcción**: solo sabor `dev` (`assembleDevRelease`), builds incrementales
   (`compileDevDebugKotlin`); keystore desde `local.properties` no versionado o variables de
   entorno; nunca credenciales en el repo; R8 en release.
3. **Compatibilidad de extensiones («zona congelada»)**: no renombrar ni mover
   `eu.kanade.tachiyomi.source.*` ni `eu.kanade.tachiyomi.network.*`; conservar `@SerialName`
   heredados en respaldos y los intent-filters `tachiyomi://`/`mihon://`.
4. **Versionado atómico**: sincronizar `app/build.gradle.kts`, `docs/version.json`, aviso in-app
   (`changelog_release.xml`) y `docs/CHANGELOG.md`.
5. **Mandato de release completo**: no cerrar un issue ni declarar release sin el paquete entero
   (versión+changelogs → APK → push a `origin main` → release con 5 arquitecturas → cerrar
   issues citando el tag).

## Observaciones

1. Es un fork de un lector consolidado: la deuda real no está en el código base, sino en lo
   rebrandeado y en las extensiones.
2. En este repo abrimos el #74 (fusión de entradas duplicadas): la consulta actual acierta 2/8,
   la propuesta 8/8, 14 pruebas y 6/6 sabotajes.
3. La plantilla de issues de ShinKu se usó entera para el #74 (regla A11 del reglamento).
4. No se compila aquí (sin SDK Android); cualquier afirmación de compilación queda
   SIN_VERIFICAR hasta que el CI lo pruebe.

## Cobertura

Inventario completo (2.245 archivos), README, licencia y `docs/` listados. Lectura a fondo del
código Kotlin fuera de alcance por tamaño: auditoría estructural, como se acordó.
