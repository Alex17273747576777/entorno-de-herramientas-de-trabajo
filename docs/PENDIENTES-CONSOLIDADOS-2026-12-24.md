# PENDIENTES CONSOLIDADOS · 2026-12-24 (verificado hoy)

**Fuentes leídas en este chat:** las dos exportaciones adjuntas
(`Reconstruir_memorias_perdidas_y_resincro_20261224_115907.md`, 43.401 líneas, ses_d6ae9b04…;
`Revisi_n_de_memorias_perdidas_20261224_115903.md`, 76.849 líneas, ses_d6ae6d70…, que contiene a la
primera anidada). La orden vigente es la **Orden de Trabajo v2.1 del 24-dic-2026** (turno final del
segundo archivo), cruzada contra el repo hoy. Nada de lo siguiente se da por cerrado sin artefacto.

## 0 · Entorno verificado hoy (2026-12-24 12:32 AST)

| Comprobación | Resultado |
|---|---|
| `make prueba` | TODO BIEN · unittest 8/8 OK |
| `bin/preparar-espacio-trabajo.sh --solo-verificar` | `ESPACIO_DE_TRABAJO_LISTO` (python3 3.14.10, git, make, gcc/g++, node, curl, ruff, shellcheck, java) |
| Toolchain | rustc/cargo 1.100.1 · gh 2.108.0 · **flutter: NO está en PATH** (la afirmación «proot `/root/tools/flutter`» queda **no verificada** hoy) |
| Git (este repo) | `main` = `origin/main` (HEAD `3fe78af`), pero **sucio**: ver anomalías |
| Memoria AntiGem | **Falta la memoria de este proyecto** (`projects/entorno-…-2d892610/` no existe); solo hay 1 memoria bajo `projects-9c22b7c8/espacio-de-trabajo-repo.md` (2026-12-17) e INDEX desactualizado |

**Anomalías de working tree (no tocar sin decisión):**

1. `taller-informes/mega-censo-2026-12-22/clasificacion-candidatos-2026-12-23.json`:
   **320/416 en disco vs 160/416 en HEAD** (+2.682 líneas sin commitear; cierre: 117 inactivos,
   106 propios, 86 revisar, 6 sin acceso, 5 personal). El doc `CLASIFICACION-CANDIDATOS-2026-12-23.md`
   aún dice 120 → desfasado.
2. Sin seguimiento: `.coverage`, `taller-herramientas/vigilar-proceso.sh`,
   `taller-rust/comparar_arboles.rs` (este último ya declarado «ajeno y sin seguimiento» en
   `taller-rust/PLAN-MIGRACION-RUST.md:124`).
3. **Dos versiones divergentes de la pieza 06**: (a) `~/projects/guia-bandita` está en
   `fork/14-brujula` con `06-canserbero.md` modificado sin commitear (+89 líneas MusicBrainz
   del 20-dic; fichero 28.521 bytes); (b) `$TMPDIR/guia-06` en `fork/06-cierre` (`f090a42`, limpio,
   683 líneas / 52.868 bytes, 51.556 caracteres). El Plan Q1 (22-dic) dice que la 06 «la lleva el
   original». **No editar ninguna hasta reconciliar cuál manda.**

## 1 · Orden de Trabajo v2.1 — entregables A–H (plazos 24–31 dic)

Verificado hoy por búsqueda recursiva: **ninguno existe aún** (solo bases parciales, anotadas).

| ID | Entregable | Plazo orden | Estado verificado 24-dic |
|---|---|---|---|
| A | Reporte de Estado de Lotes | 24-dic 14:00 | NO EXISTE. Este documento hace de Fase 0 parcial |
| B | 9 censos `censo_<app>.md` + `censos_resumen.csv` | 25-dic mediodía | NO EXISTEN. Base Appteka en §4.6 de la orden; faltan sus 3 verificaciones (dispositivo, descargas, reproducción de reportes) |
| C | `registro_errores.csv/.md` (10 campos) | 25-dic mediodía | NO EXISTE |
| D | Matriz cobertura 12×9 (`MATRIZ-VERSIONES.json` de `armeria/` NO vale: es de versiones) | 25-dic mediodía | NO EXISTE |
| E | Arquitectura feed híbrido v1.0 | 24-dic noche | NO EXISTE (sí hay `docs/ESPECIFICACION-FEED-SHINKU…` del 21-dic, insumo) |
| F | Piloto feed + `feed_antigem.xml` + SQLite | 27-dic | NO EXISTE |
| G | Informe optimización (≥3 antes/después) | 29-dic | NO EXISTE |
| H | Informe cierre ciclo | 31-dic | NO EXISTE |

Entidades (9, nombres canónicos corregidos): Anizen, Kototoro, ShinKu, Appteka Store, FMHY,
Wotaku, Miyomi, EverythingMoe (=«Everthynmoe»), AniPirate (=«Anipiracy.xy/Anipiracy»).

## 2 · Flujo permanente anterior (resumen turno 518 de la exportación) — reverificado

| # | Pendiente | Estado real hoy |
|---|---|---|
| P1 | Clasificación 416 candidatos Appteka | **HECHO 24-dic**: lotes 40+40+16 ejecutados (auditoría Lightning reverificada: dependencias `$TMPDIR/sync22/miyomi-*.json` existen —extensiones=113K, no 15.502 B como decía el informe—; script deduplica por repo). **416/416 únicos** (inactivo 166, propio 124, revisar 115, sin acceso 6, personal 5). Respaldo previo en `$TMPDIR/opencode/clasificacion-respaldo-320-20261224.json`. Doc regenerado y commit en este chat |
| P2 | Pieza 06: deduplicación (~4.200–4.600 car. recuperables) | **Decisión pendiente del dueño**: deduplicar dejaría ~47.150 < 50.000 mínimo (hay que reponer ~2.900 car. verificados antes). Agravado por la divergencia de copias (§0.3). Tras decidir: regenerar variantes y revalidar PÚBLICA/PRIVADA ≥50.000, META ≤48.000 |
| P3 | Yugen fases 1+2 (tiendas por URL; token GitHub) | **Parches aplicados en el clon** (`signInWithToken` presente en `GithubSignIn.kt` y `SyncSettingsViewModel.kt`; diffs en `docs/PARCHES-YUGEN-FASE{1,2}-2026-12-23.diff`), pero el clon `~/projects/Yugen` **no tiene `.git`**, no hay build verificado ni subida a fork. Pendiente: restauración git + revisión estática + commit |
| P4 | Mega-censo: 8 archivados + 2 404 | Registro de 19 peticiones commiteado (`dedf75d`, `registro-peticiones-2026-12-23.log`). **Discrepancia a resolver:** el log marca 404 en `cranci1/Sora` y `kodjodevf/mangayomi`; el resumen anterior decía `kodjodevf/mihon`. Re-sondar antes de proponer nada |
| P5 | MusicBrainz monitor | Endurecido (alerta tras 2 fallos seguidos; sano = 3/5) — HECHO según resumen; re-verificar en la próxima pasada |
| P6 | Claves expuestas en chat | `docs/CLAVES-IDENTIFICADAS-2026-12-23.md` verificado hoy: **0 claves largas en disco** (solo prefijos). **La clave OpenRouter pegada en el chat anterior sigue debiendo revocarse** por el dueño; no usarla nunca |

## 3 · Plan Q1-2027 (22-dic) — pendientes vivos no cubiertos por A–H

- Herramientas P0: **#88** perfil de contenido (MVP 12-ene), **#89** filtros honestos (19-ene),
  **#96** perfil interoperable ShinKu/Kototoro/AniZen (tras #88).
- Herramientas P1: **#90, #94, #95, #97**. Meta: 48 raíz + 9 Cargo → +6 herramientas.
- Publicaciones: cerrar 06 (ver P2) y preparar series con material Miyomi/Appteka/Orion/FMHY.
- Censo Appteka: el Plan (22-dic) habla de 1.093 filas / 851 repos enriqueciendo «en curso»; el
  resumen posterior dice 1.065 apps OSS commiteado (`8bbdb6e`). **Conciliar cifras.**
- Automatización trimestral «activa, próxima 2027-01-01 09:00»: verificar que siga programada.

## 4 · Residual histórico (lista 12-dic A–J + actualización 13-dic) aún abierto

| # | Pendiente | Hoy |
|---|---|---|
| B8/C1–C3 | Flutter | BLOQUEADO y reportado (antigem#305). Hoy: sin flutter en PATH en Termux; la ruta proot no se ha re-verificado → sigue «no verificado», no «arreglado» |
| D5 | Addendum pieza 04 (exige resello) | Sin evidencia de cierre posterior |
| D6 | «AURA 05 / AURA 02» | HUECO declarado: sin contexto, no inventar |
| F3 | Proponer 2 correcciones de espejos al original | Sin destino claro (no hay repo con `espejos/`) |
| F4 | `plano.py` contra clones | Sin evidencia de cierre |
| G3–G7 | Auditorías profundas por tandas, issues→herramientas→selección→adaptación ShinKu/AniZen | Parcial (hay auditorías 20–23-dic: Hyoukan, ShinKu 2.8.13, Yakuyomi); no cerrar en bloque |
| H1 | Guía La Bandita (65.000+ car.) | EN CURSO: `guia-bandita/publicaciones/` tiene piezas 01–14×3 variantes; la 14 cerrada VERDE (Plan Q1), la 06 no |
| I1 | Registro en Linear/Drive/Dropbox | BLOQUEADO: cuentas no conectadas aquí; registro local + GitHub mientras |
| — | `docs/CHECKPOINT-ACTUAL.md` | **Desfasado desde 2026-11-27**: actualizar o sustituir por este documento |
| — | README «Lo que viene» | `bin/medir-repo`, `bin/traer-piezas`, `bin/comparar-piezas` siguen sin existir (declarado a propósito en el propio README) |
| B7, B9, J2 | ruff sin wheel Android / platform-tools x86_64 / push https Termux | IMPOSIBLE declarado con causa medida: **no reabrir sin evidencia nueva**. (`make prueba` usa el ruff presente hoy, así que B7 merece re-medición barata.) |

Hecho y **no reabrir** (misma fuente 13-dic): toolchain 88/90, Java/JDK 21, Android SDK parcial
(android.jar 37.2, build-tools 38rc1; d8 OK, aapt2/platform-tools oficiales x86_64), jsonschema/mcp,
shellcheck/flake8, G7+resello `lote-2026-12-12` empujado, kit-base E4, reglas E5, espejos F1/F2
(autoprueba 12/0), taller Rust: 49 `.rs` raíz + `taller-cargo`, 105 binarios en `taller-rust/bin`
(53 herramientas + 52 `test-*`), migración ≥55 herramientas ya superada en conteo de binarios.

## 5 · Preguntas abiertas de la orden (§12) — bloquean solo su parte

1. ¿Existe borrador previo del censo Appteka que fusionar con §4.6?
2. Fuentes aprobadas para el piloto del feed más allá de las ya verificadas.
3. Exportación de series seguidas (OPML/JSON) o lista de ejemplo anonimizada para el piloto.
4. Dispositivos/emuladores de prueba para escanear Kototoro/Anizen/ShinKu/Appteka.

Mientras tanto no se detiene: Fase 0/A, censos B, registro C, matriz D y arquitectura E.
**Orden de ejecución propuesto desde este chat:** (1) cerrar P1 (96 restantes) y commitear;
(2) decisión P2/06 + reconciliación de copias; (3) auditoría estática Yugen P3; (4) lote A+B
(Appteka primero); (5) resto de censos por tandas de 3; (6) C+D; (7) E→F→G→H por fechas de la orden.

## 6 · Auditoría Yugen recibida y reverificada (Pipeline 3, paso 2 — DeepSeek, 24-dic)

Verificación propia tras el informe: `git apply --check -p0 --reverse` de ambos diffs = exit 0
(aplicados exactos, sin desviaciones); sin llamadores de `GithubTokenDialog`/`signInWithGithubToken`
en `android/app/src`. Hallazgos confirmados:

| # | Hallazgo | Evidencia |
|---|---|---|
| Y1 | **Fase 2 huérfana**: diálogo y ViewModel sin llamadores; UI solo muestra `GithubCodeDialog` | `SyncProviderUi.kt:95`, `SyncSettingsViewModel.kt:152`; pantallas en `SyncSettingsFragment.kt:367`, `OnboardingScreen.kt:736` |
| Y2 | `sharingSigningKey` sin consumidor en UI y puede devolverse a sí misma (sin `it.id != store.id`) | `ExtensionStoreModels.kt:124-128` |
| Y3 | Ruta token no limpia `githubChallenge` (sí lo hace `cancelGithubSignIn`) | `SyncSettingsViewModel.kt:151-153` vs `:167-170` |
| Y4 | Token en `rememberSaveable` (Bundle en claro, fuera de `SecretStore`); falta `KeyboardType.Password` | `SyncProviderUi.kt:100` |
| Y5 | `mensajeDeTokenFallido` es `internal` dentro de `private companion`: efectivo privado, no testeable desde tests; fase 2 sin tests | `GithubSignIn.kt:102,107` |
| Y6 | Cobertura fase 1 incompleta (no prueba `editStore` con misma huella/distinta URL) | `ExtensionStoreRegistryTest.kt` |
| Y7 | Snapshot sin `.git` ni base conocida; artefactos a reconciliar: `yugen-update-after-reorg.patch`, `.github/workflows/apply-patch .yml` (con espacio); sin identidad git global | Raíz del clon |

Sin roturas estáticas de compilación evidentes (símbolos e imports verificados en el informe).
**Siguiente paso (Pipeline 3 paso 3, Flint):** copia de respaldo en `$TMPDIR`, corregir Y2–Y4,
cablear Y1 siguiendo el patrón de `GithubCodeDialog`, tests para Y5/Y6; sin `git init` ni commit
hasta restaurar la historia desde `Project-DeepSync/Yugen` (decisión de base pendiente).

## 7 · Contexto público consolidado del mensaje del dueño (24-dic) — sin secretos

Repos de colaboración (URLs públicas). Ya documentados en el workspace: Suwayomi-Tsumiru,
AniZen, Kototoro, hyoukan, Shinku, Miyorare, Yugen, NuvioMobile, katsuyori/Reikai y los índices
`manga-extensoes`/`anime-extensoes`/`novel-extensoes` de ProjectNox-org. **Nuevos para el
workspace** (no aparecían en `docs/`): `AnantPlay/android`, `RavenmireLAbs/Mikozora-anime`,
`anshdeepofficial1/AniDash`, `varunsalian/debrify` — quedan registrados como contexto para las
auditorías por tandas (G3), no como validados.

**No almacenado a propósito:** correos, teléfono, contraseñas y tokens (GitHub fine-grained y
clásico, GitLab, Codeberg) venían en el mensaje y en exportaciones anteriores. Por la política del
repo y de seguridad no se escriben en docs, memoria ni commits. Estado: **expuestos = comprometidos
hasta revocarlos y rotarlos** (ver §2-P6 para la clave OpenRouter, misma clase de problema).
Comprobación por tipos, sin valores: las exportaciones adjuntas ya contenían ≥1 token `ghp_` y
≥1 clave `sk-or-`. Acción del dueño: revocar/rotar cada uno en su plataforma y reemitir solo en
el almacén local de credenciales fuera del repo (`~/.config/credenciales/`, 0600, ya existente
según lista 12-dic J1), nunca en chats ni en git.
**Decisión del dueño (24-dic):** no revocar hasta completar todo el trabajo. Queda registrada
como riesgo aceptado por el dueño; la recomendación de revocar al cerrar se mantiene y ningún
valor se almacena aquí. La reconstrucción byte a byte de ambas exportaciones quedó en
`docs/CONTEXTO-RECONSTRUIDO-2026-12-24.md` (2.681 líneas, 0 secretos verificados).
