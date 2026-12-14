# PENDIENTES CONSOLIDADOS · 2026-12-12

**Fuente:** este chat (todas las instrucciones recibidas) + memoria guardada (1: idioma español).
**No disponible:** el contenido de otras conversaciones de semanas anteriores; se declara hueco, no se inventa.
**Estados:** HECHO · EN CURSO · PENDIENTE · BLOQUEADO · IMPOSIBLE (con causa medida) · REGLA (adoptada).

## A · La prueba (capacidad y límites)

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| A1 | Medir limitaciones reales, capacidad máxima actual y posibilidad de evolución | EN CURSO | Checkpoint escrito en `_informes/00-INDICE.md`; continúa con cada ronda |
| A2 | Índice maestro al día | HECHO | `_informes/00-INDICE.md` (8 repos + lote 3 + limitaciones) |
| A3 | Checkpoints en vez de fuerza bruta | REGLA | Aplicado en cada ronda |

## B · Instalaciones del entorno

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| B1 | Toolchain apt completa (91 paquetes) | EN CURSO | 4.ª pasada; 22/90 de la lista ya instalados, 213 en total; el entorno termina las pasadas largas sin EXIT → relanzar (idempotente) |
| B2 | Descarga de todos los repos de la cuenta | HECHO | `repos_download.log` → `DONE2`; 14 repos en `audit/` |
| B3 | Android SDK completo (`build-tools`, `platforms`) | BLOQUEADO | Necesita Java (sdkmanager); `cmdline-tools` ya instaladas (172 MB, SHA-256) |
| B4 | Java/JDK | EN CURSO | Viene en la toolchain (openjdk-17) |
| B5 | `jsonschema` y `mcp` | PENDIENTE | Reintentar cuando `rust` esté instalado (`rpds-py` sin wheel) |
| B6 | `shellcheck` / `flake8` | PENDIENTE | Confirmar al terminar la toolchain |
| B7 | `ruff` | IMPOSIBLE | Sin wheel para Android (falla el build de Rust); se sustituye |
| B8 | Flutter | EN CURSO | El contenedor Ubuntu ya trae `/root/tools/flutter` + SDK + JDK 21; `flutter doctor -v` corriendo en segundo plano |
| B9 | `platform-tools` oficiales | IMPOSIBLE | Binarios x86_64 → «Exec format error» en aarch64; el adb válido es el de Termux |

## C · Flutter (reporte honesto)

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| C1 | Diagnóstico completo (`flutter doctor -v`, `file`, variables) | EN CURSO | Segundo intento en segundo plano con caché caliente |
| C2 | Si se puede: arreglar y compartir el resultado | PENDIENTE | Tras C1 |
| C3 | Si no se puede: reportar a `antigem/antigem` con su cuenta y plantilla | PENDIENTE | Tras C1; no se abre hasta tener diagnóstico |

## D · La casa · la-bandita-archivo

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| D1 | G7 distingue citas fechadas | HECHO | 13 pruebas; `vara.py` → `fallos: NINGUNO` |
| D2 | Cifra de herramientas desde un archivo | HECHO | `tools/contar_herramientas.py` + 2 pruebas; 81 programas + 3 módulos |
| D3 | Acta + índice + resello | HECHO | `lote-2026-12-12` · 14.538 archivos · `4c120685c9e6…` ← `aa13b6a2f624…` |
| D4 | Push al original | HECHO | commit `c008c88d…`; 9/9 ficheros idénticos por raw+sha256 |
| D5 | Addendum de la pieza 04 | PENDIENTE | Redactado en `_propuestas/g7-citas-fechadas.md`; aplicarlo exige otro resello |
| D6 | AURA 05 / AURA 02 | HUECO | Mencionados sin definición en el material que tengo: necesito una palabra más para reencontrarlos |

## E · Cimientos · entorno-de-herramientas-de-trabajo

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| E1 | Copias desfasadas | HECHO | 2 ficheros recopiados + manifiesto actualizado → 8/8 OK |
| E2 | Prueba huérfana | HECHO | `make guard-tests` en `todo` → 9 passed |
| E3 | Contaminación entre pruebas | HECHO | `make prueba` → Ran 8 tests · OK |
| E4 | Kit-base con `package` inconsistente | PENDIENTE | Identificado (`Movimiento.kt` = `package ui`); requiere decisión porque es material de copia |

## F · Espejos y sincronizadores

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| F1 | Restaurar el sistema de espejos (no inventar otro) | HECHO | Autoprueba 12/0 · pasada real 13 repos · 20,3 s · 10 cambios |
| F2 | Portabilidad (`ESPEJO_TOKENS`, `TMPDIR`) en copia | HECHO | Probado en este entorno |
| F3 | Proponer las 2 correcciones al original | PENDIENTE | Issue/addendum, no PR (Q4→B) |
| F4 | `plano.py` contra los clones | PENDIENTE | Comparar clones del taller con el espejo |

## G · Auditorías y GitHub

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| G1 | Inventariar todos los repos de la cuenta | HECHO | 14 repos + antigem, informes por repo |
| G2 | Auditar antigem | HECHO | `_informes/antigem.md` (plantilla, guías, AGENTS) |
| G3 | Lecturas profundas restantes (AniZen, Orion, ruta, extensiones, edit…) | PENDIENTE | Por tandas |
| G4 | Revisar cada issue abierto de la cuenta (propios y ajenos) | PENDIENTE | Necesita el ojo+API |
| G5 | Probar cada herramienta con cada issue | PENDIENTE | Depende de G4 |
| G6 | Seleccionar lo más útil al final (pequeño→grande) | PENDIENTE | Depende de G5 |
| G7 | Adaptar propuestas a ShinKu y AniZen probadas en vivo | PENDIENTE | Depende de G6 |

## H · Comunidad

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| H1 | Guía completa para la bandita (65 mil+ caracteres, Feynman, dos niveles) | PENDIENTE | La más grande; después de los pendientes técnicos |

## I · Registro, métodos y reglas adoptadas

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| I1 | Registrar en Linear/Drive/Dropbox/acta | BLOQUEADO | No tengo esas cuentas conectadas aquí; se registra en local y en GitHub mientras |
| I2 | Cuestionarios de opciones múltiples con sub-opciones | REGLA | Desde ahora, por instrucción |
| I3 | Verificación tres veces · rastro · no aprobar por silencio | REGLA | Aplicada en cada cierre |
| I4 | Compartir resultados, no guardarlos | REGLA | Push verificado a GitHub |
| I5 | A descrédito, luego a crédito (revocado), sin desperdicio | REGLA | Se sigue sin gastar sin registro |

## J · Credenciales y seguridad

| # | Pendiente | Estado | Evidencia / siguiente paso |
|---|---|---|---|
| J1 | Tokens guardados sin imprimir valores | HECHO | `~/.config/credenciales/tokens.env` (600) y `~/.config/llave-archivo/` (700) |
| J2 | Push por git https | IMPOSIBLE | Falta `remote-https` en Termux; vía API usada y verificada |
| J3 | ZIP original intacto | HECHO | Solo se extrajeron copias |

## ACTUALIZACIÓN 2026-12-13 · qué se cerró desde la lista anterior

| # | Antes | Ahora |
|---|---|---|
| B1 toolchain | EN CURSO | **HECHO**: EXIT=0, 88/90 (`p7zip`/`yt-dlp` ya presentes) |
| B3 SDK | BLOQUEADO | **PARCIAL HECHO**: `android.jar` 37.2 y `build-tools` 38.0.0rc1; `d8` funciona sobre Java; `aapt2` y `platform-tools` oficiales son x86-64 → se usan los de Termux |
| B4 Java | EN CURSO | **HECHO**: JDK 21 + `JAVA_HOME` fijado |
| B5 jsonschema/mcp | PENDIENTE | **HECHO** (rpds-py compilado con rust) |
| B6 shellcheck/flake8 | PENDIENTE | **HECHO** |
| B8 Flutter | EN CURSO | **BLOQUEADO Y REPORTADO**: se cuelga compilando su herramienta en proot → antigem#305 (con comentario de evidencia) |
| D1–D3 G7/desfase/sello | HECHO en clon | **HECHO Y EMPUJADO**: `c008c88d` + `lote-2026-12-12` |
| E4 kit package | PENDIENTE | **HECHO Y EMPUJADO**: `3219b846` |
| E5 reglas 13–24 | PROPUESTA | **HECHO Y EMPUJADO**: `80445369` (24 reglas obligatorias) |
| Gradle | — | Distribución OK (`--version`); el daemon no arranca en este entorno (límite medido) |
| G3 auditorías profundas | PENDIENTE | Estructural completo en los 14 repos; profundas por repo cuando se pida una mejora |
| H1 guía bandita | PENDIENTE | **EN CURSO**: 6 partes escritas en `~/projects/guia-bandita/` |
| F3 proponer espejo al original | PENDIENTE | **SIN DESTINO CLARO**: no hay repo que contenga `espejos/`; decisión del dueño dónde vivirlo |

## Huecos declarados (no inventados)
- Contenido de otros chats de semanas anteriores: no accesible desde esta sesión.
- «AURA 05», «AURA 02», «6 hilos», «17 hilos»: aparecen mencionados; sin su contexto no los puedo mapear a un pendiente concreto.
- `project-nox-app`, `Mikozora`, `Hyoukan`, `Debrify`, `Reikai`, `NuvioMobile`, `AniDash`, `Suwayomi-Tsumiru`: registrados en el espejo; su auditoría de código no se ha hecho.
