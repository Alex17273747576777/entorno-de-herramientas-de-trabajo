# Auditoría · Kototoro (fork)

**Fecha:** 2026-12-12 · **Licencia:** Apache-2.0 · **260 MB · 7.146 archivos**

## Qué es

Fork de Kototoro-app/Kototoro: lector Android de manga, novela y video, multiplataforma
(incluye `desktop-app` e `iosApp`).

## Estructura

- Kotlin (4.732 `.kt`), XML (1.086), cabeceras C (353 `.h`), Swift (125), Java (109), Python (55).
- Módulos: `app` (4.585), `desktop-app`, `core-ui`, `core-db`, `core-domain`, `parser-api`,
  `iosApp`.
- `docs/` (206 archivos): `architecture/`, `adr/`, `design/`, `compose_migration/`,
  `contributing.md`, `community.md`.

## Reglas propias (leídas de `AGENTS.md` 97 líneas, `CONTRIBUTING.md` 11 y `docs/`)

1. **AGENTS.md** remite a `CLAUDE.md` para la arquitectura; comandos Gradle acotados
   (`:app:assembleDebug`, `compileDebugKotlin`, `testDebugUnitTest --tests "…"`), ABI splits en
   release/nightly y usa la Android CLI oficial cuando dé mejor señal.
2. **CONTRIBUTING**: antes de trabajar, asignarse/comentar el issue; para una función nueva,
   abrir issue o discusión primero; traducciones solo por Weblate. Principios: el rendimiento
   manda sobre la belleza del código; no tocar README ni documentos informativos; evitar
   dependencias nuevas (el tamaño del APK importa).
3. **docs/contributing.md**: PRs acotados, verificar localmente, actualizar docs si cambia el
   comportamiento, explicar lo que se verificó y declarar los límites conocidos.
4. **docs/community.md**: sistema de comunidad descentralizado y sin servidor propio, basado en
   **relés públicos Nostr** + índices estáticos en GitHub Pages cada 6 h; privacidad local
   (el historial nunca se sube), opt-in y transparente. Es el modelo modular que la casa quiere
   para el «sistema de comentarios»: protocolo abierto + conectores, no un backend propietario.

## Observaciones

1. Es el repo más grande de los tres forks y el único con app de escritorio e iOS.
2. El #901 de Kototoro se cerró por el mantenedor `skepsun` en `426589df8` (verificado en
   `devel`): el fallo era la dirección, no Kototoro. Se cumple su plantilla (regla A11).
3. AGP 9.3.1 / Gradle 9.7.0 / JDK 17 según `MATRIZ-VERSIONES.json`; `jvmTarget 11` es bytecode,
   no la versión de Java que ejecuta Gradle.
4. Sin SDK Android aquí: no se compila ni se firma en este entorno.

## Cobertura

Inventario completo (7.146 archivos), README, licencia, `docs/` listados. Auditoría
estructural; lectura línea a línea del código en tandas posteriores si se piden mejoras concretas.
