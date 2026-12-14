# Índice maestro de auditorías · checkpoint 2026-12-12

**Estado:** en curso. Este índice se actualiza al cerrar cada repo.
**Carpeta:** `~/projects/audit/` · informes en `_informes/` · propuestas en `_propuestas/`.

## Repositorios

| Repo | Tamaño | Auditoría | Informe |
|---|---|---|---|
| normas-de-diseno | 47 arch. · 3,4 MB | **profunda** · reglas + 9 skills + kit-base · 39 pruebas en verde | `_informes/normas-de-diseno.md` |
| entorno-de-herramientas-de-trabajo | 430 arch. · 22 MB | **profunda** · reglamento + armería + matriz · `make prueba` **OK** (copias resincronizadas + prueba huérfana con destino) | `_informes/entorno-de-herramientas-de-trabajo.md` |
| la-bandita-archivo | 18.714 arch. · 267 MB | **profunda** · ley + herramientas + compuertas · doctor LISTO · **unidad de cierre 12-dic empujada** (`c008c88d`, 9/9 ficheros verificados) | `_informes/la-bandita-archivo.md` |
| antigem | 1.428 arch. · 36 MB | **estructural** · plantilla + guías + AGENTS | `_informes/antigem.md` |
| ShinKu | 2.245 arch. · 71 MB | estructural (fork, Apache-2.0) | `_informes/ShinKu.md` |
| Kototoro | 7.146 arch. · 260 MB | estructural (fork, Apache-2.0) | `_informes/Kototoro.md` |
| kisara | 4.098 arch. · 67 MB | estructural (fork, Apache-2.0) | `_informes/kisara.md` |
| espacio-trabajo (espejos) | 7 programas restaurados | **ejecutado** · autoprueba 12/0 · pasada 13 repos | `_informes/espacio-trabajo-espejos.md` |
| AniZen · orion-catalogo-audit · Orion-Data · ruta-programacion-sistemas · anime-extensoes · manga-extensoes · edit | 7 repos · 138 MB | **estructural** · inventario completo de los 7 (2.276+83+33+86+556+10+349 archivos) | `_informes/lote-3-estructural.md` |

## Hallazgos consolidados

1. **la-bandita-archivo · G7 cerrada**: la pieza 04 (viva, tabla fechada del 27-nov) cita 6 repos hoy inexistentes y 1 con error 451. Propuesta A+C preparada: `_propuestas/g7-citas-fechadas.md` (13 pruebas, G7 real pasa).
2. **la-bandita-archivo · desfase documental**: CODIGO.md dice 31 herramientas, README/ARQUITECTURA 33, y `tools/` tiene 84 `.py` (81 programas + 3 módulos, 26.190 líneas). Propuesta C preparada: `_propuestas/desfase-herramientas.md` (herramienta de conteo + prueba que muerde).
3. **entorno-de-herramientas · 2 copias desfasadas** de normas-de-diseno (`06-auditar-reglas.sh`, `auditar_diseno_generico.py`): fieles a su commit registrado, pero el origen avanzó.
4. **entorno-de-herramientas · prueba huérfana** `equipo/habilidades/test_guard.py` sin destino que la ejecute + **contaminación entre pruebas** (un fixture se crea en el árbol real y otra prueba lo escanea).
5. **normas-de-diseno · kit-base**: `Movimiento.kt` declara `package ui` mientras `Tema.kt`/`Iconos.kt` usan `io.github.labandita.glreborn.ui`.
6. **espacio-trabajo · espejos**: 2 fallos de portabilidad (ruta fija `/home/user`, `/tmp`), corregidos en la copia con `ESPEJO_TOKENS` y `TMPDIR`.
7. **Entorno**: `git` no trae `remote-https` → clonado/push git https imposible; la API (espejo) sí funciona.

## Limitaciones medidas de esta sesión

- **No se compila Android**: no hay SDK; `:app` muere en 137. Todo lo que exige compilar queda SIN_VERIFICAR.
  - Avance del SDK: `~/android-sdk/cmdline-tools/latest` (sdkmanager descargado y verificado, 172 MB). `platform-tools` oficiales descargados pero **no ejecutan en aarch64** (`adb: cannot execute binary file: Exec format error`): el adb válido es el de Termux (`android-tools`). `platforms/android-37` instalado a mano desde el repositorio de Google (`android.jar` 37.2) y `build-tools/38.0.0rc1` (d8 funciona sobre Java; aapt2 oficial x86-64 sustituido por el de Termux).
  - **Gradle**: distribución 9.6.1 instalada y operativa (`gradlew --version` EXIT=0 sobre JVM 21 aarch64), pero el **daemon de un solo uso no completa** en este entorno: 4 intentos, se queda tras el fork incluso con heap reducido a 768m (RAM 3,8 GB total, ~750 MB libre). Es un límite del entorno, no del proyecto.
- **No se puede hacer push por git** (falta `remote-https`). Vía usada y verificada: API de GitHub con el token del dueño (commits `c008c88d` en la-bandita-archivo y `3219b846` en normas-de-diseno, leídos de vuelta).
- **Sellado**: la unidad de G7 y del desfase documental se cerró y empujó (`lote-2026-12-12`, 14.538 archivos, huella `4c120685c9e6…`).
- **Instalaciones**: toolchain Termux con EXIT=0 · `jsonschema`/`mcp` instalados · `ruff` sustituido por `shellcheck`/`flake8` (sin wheel para Android).
