# HIPER LISTA DE PENDIENTES ACUMULADOS · 2026-12-24

**Fuente principal:** `Reconstrucci_n_De_Contexto_Y_Pendientes_20261224_172259.md` (sección 4, L1779–L1836).
**Convención de estados:** `[PENDIENTE]` · `[EN CURSO]` · `[COMPLETADO CON EVIDENCIA]` · `[NO VERIFICADO]` · `[BLOQUEADO]`.
**Regla de honestidad:** todo punto sin evidencia comprobable se marca `[NO VERIFICADO]` con su causa.

---

## ÁREA A · La Bandita y publicaciones (guía, piezas, variantes y fuentes)

- **[PENDIENTE]** Integrar la 4ª canción «De Mi Muerte» (28.580 car. en `$TMPDIR/fork-06.md`) al fichero compartido `~/projects/guia-bandita/publicaciones/06-canserbero.md` (27.784 car.) una vez coordinado con la rama original para no pisar ediciones paralelas. *(Fuente: [A113] L7103–L7115; estado parcial/sin fusionar.)*
- **[PENDIENTE]** Investigar con fuentes citables (sin letra ni invención) y añadir las 27 canciones restantes de los álbumes «Vida» (17) y «Muerte» (14); hoy solo hay 4/31 investigadas («Es Épico», «Jeremías 17:5», «C'est la Mort», «De Mi Muerte»). *(Fuente: [U114]/[A112] L7081–L7085; [A113] L7114–L7120.)*
- **[PENDIENTE]** Completar `06-canserbero.md` hasta ≥50.000 caracteres verificados (en disco compartido hay 27.784, faltan 22.216; en `$TMPDIR/fork-06.md` hay 28.580, faltan 21.420) y subir los cambios locales a `Alex17273747576777/guia-bandita` cuando esté VERDE. *(Sigue ROJO solo por C14 y sin push; [A102]–[A113] L6761–L7116.)*
- **[PENDIENTE]** Completar las otras 3 piezas cortas en ROJO por C14 (mínimo 50.000 car., cada una con ~30.000 car. faltantes) y regenerar sus variantes META al cerrar:
  - `06-canserbero-PRIVADA.md` (19.791 car.)
  - `14-la-brujula-tranquila.md` (19.681 car.)
  - `14-la-brujula-tranquila-PRIVADA.md` (19.796 car.)
  *(No iniciadas; [U103]/[A101] L6709–L6728; [A110] L7018.)*
- **[PENDIENTE]** Confirmar/resolver los pendientes del bloque entrelazado y `PENDIENTES-PRIORIZADOS-2026-12-17.md` que no se cerraron en esta sesión:
  - Publicaciones `13–120` (#44; la `13` iniciada en [A10] L970–L972, resto pendiente).
  - Corregir `05` Meta (enlaces `dispatchers.io` y listas atrasadas; [U6]/[A14] L840, L1122).
  - Terminar `08` (~40.465 car. faltantes).
  - Confirmar `09`/`10`.
  - Regenerar variantes META/PRIVADA de listas restantes ([A8] L923, [A14] L1126).
  - Adaptar tonos (`B7`).
  - Mover 11 comentarios dentro de su carpeta en `publicaciones/` ([U6]/[A5]/[A14] L840, L1128).
  - Restaurar/catalogar las `362–367` piezas viejas (#45).
  - Guía pública completa de 65k+ (#47).
  - Organización general de repos (#48).
  - Índice `01–120` (#49).
  - Cierre anterior (`3` lecciones, pieza `01`, lote `01–70`).
  *(Nota: [A101] confirmó que las 17 META de las 51 publicaciones existentes ya estaban presentes; el resto no fue abordado ni re-verificado en A15–A113.)*
- **[PENDIENTE]** Resolver la fuente perdida `la-bandita-archivo` (HTTP 404): no existe en GitHub ni copia local ([A24] L2194; [U27] L2220–L2225). Afecta a `verificar_enlaces` contra datos reales y al historial/copia de las piezas viejas (B9/B13). No resuelto (solo se probó `verificar_enlaces` con 2 fichas sintéticas en [A25]).

---

## ÁREA B · Bloque entrelazado `red-async` / bindings / fases 3–5 de Rust

- **[COMPLETADO CON EVIDENCIA]** Terminar y probar los bindings C/Python de `red_bindings` — verificado el 2026-12-25: `make -C taller-rust/red-bindings pruebas` en verde (6 pruebas Rust + demo C con `gcc` + demo Python con `ctypes`).
- **[PENDIENTE]** Documentar la medición de memoria por petición (~1.150 B/petición) — `A2` en [A14] L1108. *(No retomado.)*
- **[PENDIENTE]** Ejecutar benchmarks comparativos completos Rust vs Python (fase 4) para todas las herramientas (solo se midieron `validar_publicacion`, `recortar_meta`, `anotar_emojis`, `clasificar_arbol`, `revisar_contenido`) e integrar binarios Rust en `retomar.sh`/`portero-taller.py` (fase 5) — `A3`/`A5` en [A14] L1109, L1111. *Actualización 2026-12-27: la integración en `retomar.sh` quedó hecha (portero y validador usan los binarios Rust con fallback a Python; paridad byte a byte verificada tras corregir el detalle de Gradle en `portero-taller.rs`, y corrida real: 51 publicaciones VERDE). Siguen pendientes los benchmarks completos de todas las herramientas.*
- **[PENDIENTE]** Documentación técnica completa pedida en [U7] (diagramas de arquitectura, despliegue, panel de seguimiento, revisiones cada 2 semanas) — `A7`–`A9` en [A14] L1113–L1115. *(Solo se crearon `README.md`, `CHANGELOG.md` y docs de auditoría/ecosistema/multimedia; no hay panel de seguimiento ni revisión bisemanal programada.)*
- **[PENDIENTE]** Aclarar «15/16/17» (¿publicaciones o herramientas? [U7] L855; A10 [A14] L1116). *(Nunca aclarado.)*
- **[PENDIENTE]** Revisar el trabajo de [A4]–[A7] y [A9]–[A13] interrumpido (`TOOL-UNCLOSED-AT-TURN-END`): revisión de políticas de Facebook ([U4]–[U6]/[U16]), `clasificar_enlaces.rs`, copia de archivo en proot, lectura de `Miyomi-original`, pet `whale_gen.py`/`pet_big.png`. *(Sin cierre explícito en el digest.)*

---

## ÁREA C · Ecosistema, ShinKu, Miyomi y colaboración externa

- **[PENDIENTE]** Cerrar o decidir los 2 issues de `normas-de-diseno` (#1 procedimiento `06-auditar-publicado.sh`, #2 histórico `censo/AAAA-MM-DD.json`): actualmente están cerrados; falta verificar si cumplen su criterio o reabrirlos ([A89] L6188–L6191; [A90] L6230).
- **[PENDIENTE]** Verificar si los 4 duplicados borrados de `ShinKu` (#5, #7, #8) y `AniZen` (#9) requieren comentario adicional en los hilos abiertos upstream (`Harrys-HQ/ShinKu#75` y `salmanbappi/AniZen#113`): se propuso comentar antes de borrar ([A87]/[A88] L6114, L6163), pero se borraron directamente sin constancia de haber comentado en #75 o #113 ([A90] L6210–L6227).
- **[PENDIENTE]** Decidir/completar pendientes de ShinKu/Miyomi/AniZen heredados de [A14] L1139–L1147 y [U11]/[U15] (no ejecutados en [A15–A113]):
  - `C1`/`C2`: medir motor de ShinKu (#75, bloqueado por memoria sandbox) y SDK al 100 %.
  - `C3`/`C4`/`C5`: escaneos multiparalelo sobre clones reales (`escanear_linaje` sobre código, no solo metadatos API — [A92] L6329), sugerencias de renderizado para ShinKu, nuevas opciones desde `miyomi.app`/`wotaku.wiki`/`everythingmoe.com`.
  - `C6`/`C7`: `Miyomi#96` (modo claro ilegible, esperando a Mikio) y `Miyomi#97` (4 apps ausentes).
  - `C8`/`C9`: llevar anti-patrones a repos originales y responder `ShinKu#68`.
  - `E1–E12` ([A14] L1161–L1172): Addendum pieza 04, 2 correcciones espejo, `plano.py` contra clones, lecturas profundas AniZen/Orion/ruta/extensiones/edit, G4–G7, espejo en cada repo clonado, registrar en Linear/Drive/Dropbox/acta, decidir qué hacer con `proyectos/equipo/bitacora-2026-12-04-ronda2.md` (0 bytes, sigue vacío desde [A1] L166, L216), mantener `PENDIENTES-CONSOLIDADOS.md`.
  - `F1`–`F2` ([A14] L1177–L1178): ajuste final de mascota Marea y registro en servicios externos.
- **[PENDIENTE]** Comprobar actividad real de `kisara` (último push 1-oct, ★2) antes de enviar nuevas propuestas y aclarar la licencia `NOASSERTION` de `Miyomi` ([A91] L6272, L6275, L6290).

---

## ÁREA D · Entorno, CI, Rust y seguridad

- **[BLOQUEADO en nativo / COMPLETADO vía proot]** D2 · Flutter nativo en Termux: sigue bloqueado por incompatibilidad ABI (ELF glibc vs Bionic); reportado en `antigem/antigem#365` (sin respuesta/resolución todavía). Vía proot verificada el 2026-12-25: `flutter doctor -v` OK en Flutter/Android toolchain/Network; único aviso `Connected device: No devices available`. Lo de X11/`libgl1`/`libgtk` en Termux queda como no aplica a la vía proot.
- **[COMPLETADO CON EVIDENCIA]** Validar `taller-cargo` (`--locked`) en CI real y job de Rust en `.github/workflows/`: el workflow `pruebas.yml` ya trae job `rust` (cbindgen + raíz + cargo + bindings) y el run `52092124712` del 2026-12-27 terminó **success** en ambos jobs tras corregir los 20 hallazgos de Ruff en fuente y fijar `ruff==0.17.7`. Docker local sigue sin estar disponible en Termux (no hace falta para esta puerta).
- **[PENDIENTE]** Ejecutar `ojo_indices` contra el wiki real `edit/docs/misc.md`: ese fichero no existe en este workspace; solo se probó con wiki sintético ([A33] L3194).
- **[COMPLETADO CON EVIDENCIA]** Ejecutar `guard-tests` y completar herramientas ausentes en Termux: `pytest 9.2.0` presente y `make guard-tests` = 9 passed (2026-12-25); `jsonschema 4.26.0`, `mcp 2.4.1`, `shellcheck 0.12.0`, `flake8 7.5.0`, `yt-dlp`, `sqlite3 3.55.0`, `jq 1.8.2` y `fd 10.5.2` instalados. Inventario regenerado: 25/25 comandos presentes (solo falta el paquete Python `tzdata` en Termux; la zona `America/Santo_Domingo` sí existe en proot).
- **[PENDIENTE]** Programar regresión automatizada periódica (`orquestar` solo corrió una vez en [A60] L4922–L4923; no existe cron en el sistema y no se creó automatización para regresión, solo para revisión trimestral del ecosistema).
- **[PENDIENTE]** Conectar base de CVE/advisories (NVD / GitHub Advisory Database) y métricas de veracidad (FP/FN) para `vulnerabilidades` ([A93] L6380; [A94] L6421–L6423), más distinguir cadenas de muestra de tests en `secretos` (10 falsos positivos propios) y `vulnerabilidades` (3 hallazgos altos propios) ([A64] L5097; [A93] L6365).
- **[NO VERIFICADO / NO APLICABLE]** Ejecutar revisión de calidad/código con personas/canales inexistentes que el usuario mencionó en prompts: reunión con Juan viernes 4–6 am GMT+1 / `#dev-ops` / `#soporte-técnico` ([U23]), PR/Slack/Teams/reunión seguimiento ([U42]), reunión miércoles 09:00 ([U44]), `#releases` ([U48]), soporte 24/7 ([U100]), equipos de QA/DevOps ([U17], [U38]). *(No ejecutables en chat de un solo agente; declarados no aplicables por el asistente en [A40], [A46].)*
- **[PENDIENTE]** Completar mejoras de [U33]/[U38] solo parcialmente cubiertas: `manifiesto` con paquete PNG/FFmpeg (se instaló FFmpeg 9.1, no se menciona instalación aparte de paquete PNG) y `anotar_emojis --revisar` (implementado, no aplicado automáticamente para reescribir los índices).

---

## ÁREA E · Herramientas, archivos paralelos y temporales por revisar

- **[PENDIENTE]** Coordinar/limpiar `taller-rust` y `~/projects/whisper.cpp` / `$TMPDIR`:
  - Los artefactos de `whisper.cpp`, modelo `base` (147,9 MB), modelo `small`, WAV y `transcripcion*.txt` permanecen en `~/projects/whisper.cpp` y `$TMPDIR` ([A97] L6553; [A99] L6589–L6627).
  - El vídeo original `FB_VID_20261220_102035.mp4` quedó intacto.
  - Los archivos `~/projects/migracion-issues/*.json` solo están en disco local (en [A86] L6073 se recomendó copiarlos también al remoto antes/después de borrar, pero no consta que se hayan subido al repo remoto).
- **[COMPLETADO CON EVIDENCIA]** Actualizar `taller-informes/METRICAS-*.json` y `REGRESION-*.json`: METRICAS refrescado el 2026-12-27 con la herramienta `metricas` (59 herramientas raíz, 369 pruebas declaradas raíz, 102 ficheros Python; la propia herramienta declara `suites_ejecutadas: 0` en esa pasada — las suites constan por `make todo` local y CI en verde). REGRESION refrescado el mismo día corriendo `orquestar` con plan versionado (`plan-regresion-2026-12-27.json`, trabajadores=1: raiz OK 327424 ms, cargo OK 4691 ms) y comparando con `regresion` contra la base del 2026-12-19: **0 regresiones** (`REGRESION-2026-12-27.json`).
- **[COMPLETADO CON EVIDENCIA]** Actualizar `taller-rust/README.md` y `PLAN-MIGRACION-RUST.md`: hecho el 2026-12-25 con las herramientas nuevas (`censo_fmhy`, `comparar_arboles`, `generar_censo_appteka_md`, `guard`) y conteos verificados (59 herramientas raíz; 718 ejecuciones raíz / 52 cargo / 6 bindings, 0 fallos).
- **[COMPLETADO CON EVIDENCIA]** Publicar release binario (`cargo build --release`) de `v0.3.0`: build `--release --locked` EXIT=0 el 2026-12-27 (10m19s, 9 binarios aarch64) y Release de GitHub `v0.3.0` creado con `taller-cargo-0.3.0-release-aarch64.tar.gz` (16MB) + `SHA256SUMS`. Nota honesta: los binarios se compilaron desde `main daae14c`, posterior al tag `v0.3.0` previo (`de2617f`); así consta en las notas del release y en su `MANIFIESTO.txt`.
- **[PENDIENTE]** Verificar si `PLAN-SINCRONIZAR-RETOMAR-2026-12-18.md` y el edit a `README.md` de [A42] (L3824–L3826, `TOOL-UNCLOSED-AT-TURN-END`) quedaron commiteados/limpios (el árbol apareció limpio en [A85]/[A86], pero no se menciona explícitamente si ese plan quedó versionado o descartado).
- **[PENDIENTE]** Decidir qué hacer con `lib/*.py` (permanecen como arnés de pruebas antiguas [A50] L4290, [A53] L4541) y los 94 ficheros Python reportados por `metricas` ([A60] L4932) — la meta de [U17] («conversión completa al 100 % del entorno de trabajo al lenguaje Rust») no elimina el Python de arnés/copias vendoreadas.
- **[PENDIENTE]** Ejecutar escáneres de vulnerabilidades y `escanear_linaje` contra los 7 repositorios externos del ecosistema (`ShinKu`, `AniZen`, `Kototoro`, `Miyomi`, `hyoukan`, `NuvioMobile`, `kisara`) ([A91] L6283–L6286; [A92] L6326–L6329). Tampoco hay auditoría humana de expertos ni métricas de rendimiento reales de las apps Android.
- **[PENDIENTE]** Implementar lenguaje natural tipo «GitSearchAI» o integración de proyectos llamados «Courier» ([A84] L5951–L5954), al no haber modelo/API conectado ni repo concreto. *(No verificado en red; aceptado solo como nota atribuida al usuario.)*

---

## ÁREA F · Elementos ya resueltos dentro del mismo archivo (para evitar falsos pendientes)

- **[COMPLETADO CON EVIDENCIA]** `D1` (SDK en proot), `D3` (JDK 21 + Gradle 9.9.4), `D5` (`ruff 0.17.7` + 61→0 hallazgos + CI) — resueltos en [A15], [A23], [A24].
- **[COMPLETADO CON EVIDENCIA]** `aspell` / `aspell-es` y `ffmpeg` / `ffprobe` — resueltos en [A47], [A36].
- **[COMPLETADO CON EVIDENCIA]** `comparar` contra remoto real (respetando `.gitignore` + `.ruff_cache/`) — resuelto en [A38].
- **[COMPLETADO CON EVIDENCIA]** Duplicación del cliente API en `taller-cargo` (`src/lib.rs`) — resuelto en [A40].
- **[COMPLETADO CON EVIDENCIA]** Duplicación de `comun::recorrer` — resuelto en [A56].
- **[COMPLETADO CON EVIDENCIA]** Ficheros paralelos `compuerta_canal_y_mision.rs`, `taller-cargo/src/bin/ojo.rs`, `regresion.rs` — resueltos en [A52], [A58], [A65].
- **[COMPLETADO CON EVIDENCIA]** Carrera de temporales en `sincronizar` — resuelta en [A44].
- **[COMPLETADO CON EVIDENCIA]** Bug `http://` suelto y TLD C22 (`sh`/`md`) en `validar_publicacion` — resueltos en [A30], [A100].
- **[COMPLETADO CON EVIDENCIA]** Meta de ≥55 herramientas (`historial` = #55, `vulnerabilidades` = #56) — cumplida en [A83], [A93].
- **[COMPLETADO CON EVIDENCIA]** Traslado de `kisara`, `ShinKu`, `Kototoro`, `AniZen`, D2 (`antigem#365`) y borrado de 4 duplicados + `normas-de-diseno#3` — resuelto en [A26], [A27], [A87]–[A90].
- **[COMPLETADO CON EVIDENCIA]** Transcripción de `FB_VID_20261220_102035.mp4` (`base` y `small`) — completada en [A97], [A99].
- **[COMPLETADO CON EVIDENCIA]** Automatización trimestral del ecosistema — creada en [A92].

---

## PENDIENTES ADICIONALES CRÍTICOS (verificados en otros puntos del mismo archivo)

- **[PENDIENTE]** Cerrar el censo completo de **Appteka Store** en sus nueve dimensiones, con fuente y fecha en cada dato, y resolver sus **3 verificaciones restantes: prueba en dispositivo, prueba de descargas y reproducción de reportes** (base verificada disponible en la sección 4.6 de la orden de trabajo v2.1; falta la parte de dispositivo/accesibilidad).
- **[PENDIENTE]** Yugen fases 1+2 (tiendas por URL; token GitHub): parches aplicados en el clon (`signInWithToken` presente en `GithubSignIn.kt` y `SyncSettingsViewModel.kt`; diffs en `docs/PARCHES-YUGEN-FASE{1,2}-2026-12-23.diff`), pero el clon `~/projects/Yugen` **no tiene `.git`**; no hay build verificado ni subida a fork. Pendiente: restauración git + revisión estática + commit.
- **[PENDIENTE]** Pieza 06: decisión del dueño sobre deduplicación (~4.200–4.600 car. recuperables). Deduplicar dejaría ~47.150 < 50.000 mínimo (hay que reponer ~2.900 car. verificados antes). Agravado por la divergencia de copias (§0.3). Tras decidir: regenerar variantes y revalidar PÚBLICA/PRIVADA ≥50.000, META ≤48.000.
- **[PENDIENTE]** Claves expuestas en chat: `docs/CLAVES-IDENTIFICADAS-2026-12-23.md` verificado: 0 claves largas en disco (solo prefijos). La clave OpenRouter pegada en el chat anterior sigue debiendo revocarse por el dueño; no usarla nunca. **Nota 24-dic:** el dueño comunicó que no revocará hasta completar todo el trabajo.
- **[PENDIENTE]** Flutter (B8/C1–C3): bloqueado y reportado (`antigem#305`/`antigem#365`). Hoy: sin flutter en PATH en Termux; la ruta proot no se ha re-verificado → sigue «no verificado», no «arreglado».
- **[PENDIENTE]** Guía La Bandita (H1, 65.000+ car.): en curso; `guia-bandita/publicaciones/` tiene piezas 01–14×3 variantes; la 14 cerrada VERDE (Plan Q1), la 06 no.
- **[PENDIENTE]** P7: versionar o archivar con respaldo los scripts fuera del repo (riesgo): `$TMPDIR/clasificar_candidatos.py` (clasificación 416, cerrada 24-dic) y scripts históricos de sincronización.
- **[PENDIENTE]** `armeria/herramientas/ojo.py` (373 líneas): crear el par `ojo.rs` pendiente de cotejo de alcance (copia en `armeria/`).
- **[PENDIENTE]** Restaurar la historia git de Yugen desde `Project-DeepSync/Yugen` (decisión de base pendiente) hasta restaurar `.git`.
- **[PENDIENTE]** Publicar los 7 tickets de propuestas en repos de terceros: el PAT *fine-grained* (`github_pat_...`) solo tiene escritura en repositorios propios y devuelve HTTP 403 en repos de terceros; se requiere un token *classic* (`ghp_...` con `public_repo`) o publicación manual desde los borradores entregados.
- **[PENDIENTE]** Re-prueba física en Tecno Spark 20 Pro+ para `Harrys-HQ/ShinKu#46` (`v2.8.6-preview.2`, revisión límite 2026-12-09) y seguimiento de `#43`, `#44`, `#48`, `#49`.
- **[PENDIENTE]** Ejecutar suite, pruebas de shell y workflows tras publicar (verificación pendiente de esa ronda).

---

## SECCIÓN 5 · Afirmaciones NO VERIFICADAS (huecos declarados, no supuestos)

- **[NO VERIFICADO]** ID de sesión y equivalencia entre exports: `ses_d6ae9b04fffeDCZVOvqGBvPwbg` y las afirmaciones de identidad/superset respecto a `20261220_161607.md` / `20261220_161759.md` provienen del encargo, no se verifican dentro de este digest.
- **[NO VERIFICADO]** Estado real de `PENDIENTES-CONSOLIDADOS.md` / `_trabajo/PENDIENTES-DEL-CHAT.md`: [A14] (L1180) declara explícitamente que `_trabajo/PENDIENTES-DEL-CHAT.md` no está en la máquina, y que «AURA 02/05», «6 hilos» y «17 hilos» no se pudieron mapear.
- **[NO VERIFICADO]** Bloque entrelazado [A3]–[A13]: varios tool calls terminan en `TOOL-UNCLOSED-AT-TURN-END`, por lo que sus salidas finales y commits (p. ej. `5004bef8` de `red-async`, `56702b39` de `publicaciones`, avances de `clasificar_enlaces.rs`, `generar_variantes.py`, `whale_gen.py`) aparecen reportados pero no verificados en los turnos [A15–A113].
- **[NO VERIFICADO]** Afirmaciones de [U26] corregidas parcialmente: el usuario afirmó que Gradle generó un APK y varios AAR y que `881c6dc` incluía notas de release y config de Gradle; [A24] (L2198) lo desmintió (solo se ejecutó `help`). Análogamente, [U21]–[U22] afirmaron que se habían configurado pipelines de CI ejecutando las 9 herramientas Rust y que `taller-cargo` se probaría en Docker; [A19]/[A40] confirman que no hay Docker ni job de Rust en el CI.
- **[NO VERIFICADO]** Revisión de pruebas unitarias de Cargo en [A40] vs [A60]–[A85]: tras consolidar `src/lib.rs`, `cargo test --locked` reporta 35 → 40 → 44 → 51 → 52 ejecuciones ([A40]–[A58]) y en [A60]–[A85] se reporta «11 binarios/suites, 0 fallos» sin repetir siempre el conteo exacto de ejecuciones.
- **[NO VERIFICADO]** Commit exacto de `verificar_enlaces.rs`: en [A22] L2036 se truncó el turno (`TOOL-UNCLOSED-AT-TURN-END`) al editar `README.md`; aunque [A25] ejecutó `verificar_enlaces` con éxito, el hash de commit de su escritura no aparece citado en el texto visible.
- **[NO VERIFICADO]** Número exacto de issues en [A26]: el asistente dice inicialmente «Son 37 issues (1 abierto y 36 cerrados) en 5 repos» (L2318), pero dos párrafos después presenta una tabla que suma 39 (`9+13+4+9+1+3=39`) (L2334–L2343). No se explica la diferencia de 2.
- **[NO VERIFICADO]** Estado de borrado y comentario en `Harrys-HQ/ShinKu#75` y `salmanbappi/AniZen#113`: en [A90] se borran #5, #7, #8 de ShinKu y #9 de AniZen sin mostrar si se añadió previamente el comentario recomendado en #75 y #113 ([A87] L6114, [A88] L6163).
- **[NO VERIFICADO]** Respaldos de `migracion-issues/*.json`: solo se verificó copia en `~/projects/migracion-issues/` (disco local); la recomendación de [A86] (L6073) de subirlos al remoto no consta ejecutada.
- **[NO VERIFICADO]** Origen de los ficheros «paralelos» no rastreados: `compuerta_canal_y_mision.rs` ([A51] L4374), `taller-cargo/src/bin/ojo.rs` ([A57] L4745) y `regresion.rs` ([A64] L5107) aparecieron sin seguimiento durante la sesión; el asistente asumió que eran «de otra sesión de agente en paralelo», pero no pudo comprobar su origen exacto.
- **[NO VERIFICADO]** Precisión de «GitSearchAI» / «GitMVP» / «Courier»: no verificados en red; aceptados solo como nota atribuida al usuario ([A84] L5949–L5954).
- **[NO VERIFICADO]** Calidad de fuentes y exactitud de las 4 canciones de Canserbero:
  - En [A110] (L7009) se cita Wikipedia es, smdani, letras.com, Scribd (2) y YouTube; en [A111] (L7041–L7043) Wikipedia es, medio mexicano y Listín Diario; en [A112] (L7074–L7075) smdani y tesis Universidad de Cuenca; en [A113] (L7108–L7109) Scribd, ficha de plataforma y página de fans (sin fuente académica). No hay revisión independiente del texto escrito en `06-canserbero.md` ni del archivo `$TMPDIR/fork-06.md`.
  - La afirmación en [A108]–[A109] (L6941, L6976) de que `06-canserbero.md` «ya tiene los discos pista a pista» no se mostró literalmente en el digest (solo se deduce de la afirmación del asistente).
- **[NO VERIFICADO]** Transcripción `whisper.cpp` modelo `small`: aunque corrige errores evidentes del `base` («Gabriel García Márquez», «cree», «nos enseña»), no se verificó escuchando el audio humano ni comparando contra un subtítulo oficial.
- **[NO VERIFICADO]** Métricas de velocidad (`~4.9×`, `~4.5×`, `~7.9×`, `~2.1×`, `~1.9×`) y versiones `0.17.7` / `1.100.1` / `9.9.4` / `9.1`: son los valores textuales reportados por el asistente en el digest; las salidas crudas de las herramientas están resumidas/omitidas en el digest y no pueden re-comprobarse desde el texto.
- **[NO VERIFICADO]** Ejecución real de `aut_2939351ed001yHBHP811oW3SEP`: la automatización quedó creada (próxima 2027-01-01 09:00), pero nunca se ha disparado todavía en la línea temporal del digest.
- **[NO VERIFICADO]** Revisión de `PLAN-MIGRACION-RUST.md` tras la herramienta #56 (`vulnerabilidades`): no consta que `PLAN-MIGRACION-RUST.md` ni `taller-rust/README.md` se hayan vuelto a sincronizar después de [A85] (`7241375`).
- **[NO VERIFICADO]** Validación real de `duplicados --borrar`, `permisos --corregir`, `texto --aplicar`, `indice --insertar`, `empujar_por_api` (en vivo), `empujar_carpeta` (en vivo), `sincronizar` (en vivo): todas ellas se validaron con pruebas unitarias/mocks/temporales; no consta ejecución destructiva/escritura en vivo sobre repos reales (salvo `comparar` solo lectura, `consultar_forja` solo lectura, `trasladar_issues` en vivo y `verificar_enlaces` con 2 fichas sintéticas).
- **[NO VERIFICADO]** Publicación real de `06-canserbero.md` (afirmación del asistente en [A108]–[A109], no verificada escuchando audio ni comparando contra subtítulo oficial).
---

## SECCIÓN AMPLIADA · Pendientes extraídos de los archivos adjuntos adicionales (2026-12-12 a 2026-12-24)

Esta sección incorpora los pendientes que aparecen en los archivos:
- `1fdd6abdc49d4764/Reconstrucci_n_de_memorias_perdidas_20261224_152854.md`
- `2c5d91af3f2042e3/Reconstruir_memorias_perdidas_y_resincro_20261224_115907.md`
- `fd384b43593947ed/Revisi_n_de_memorias_perdidas_20261224_115903.md`
- `08f8932d5c9f4e0d/Reconstruir_memorias_perdidas_y_resincro_20261220_161759.md`
- `d6387108ef7f4dc8/Reconstruir_memorias_perdidas_y_resincro_20261220_161607.md`
- `9d7cf9304c84407d/Prototipo_de_ballena_pixel_art_20261217_145740.md`

### Bloque A · La prueba (capacidad y límites)
- **[EN CURSO]** Medir limitaciones reales, capacidad máxima actual y posibilidad de evolución; checkpoint escrito en `_informes/00-INDICE.md`; continúa con cada ronda.

### Bloque B · Instalaciones del entorno
- **[COMPLETADO CON EVIDENCIA]** Terminar toolchain apt completa (91 paquetes); 4.ª pasada completada + `yt-dlp` y `7zip`/`p7zip` instalados (`apt-get install -y yt-dlp p7zip`). 
- **[PENDIENTE · POSPUESTO POR ORDEN]** Terminar descarga del resto de repos (AniZen, orion-catalogo-audit, Orion-Data, ruta-programacion-sistemas, anime/manga-extensoes, edit…), con espejo por API y verificación. *(Se ejecuta al final, tras cerrar bases/herramientas; no adelantar a G/H.)*
- **[COMPLETADO CON EVIDENCIA]** Instalar Android SDK en el entorno; build-tools 36.0.0, platforms android-36/37.0, platform-tools, cmake y NDK 28.2 instalados en el contenedor proot (verificado con `sdkmanager --list_installed`). 
- **[COMPLETADO CON EVIDENCIA]** Instalar Java/JDK; OpenJDK 21 (`openjdk 21.0.13.1`) con `JAVA_HOME` fijado; compilación de prueba OK.
- **[COMPLETADO CON EVIDENCIA]** `jsonschema` y `mcp` (B5) — verificados en Termux el 2026-12-25: `jsonschema 4.26.0` y `mcp 2.4.1` importables desde `site-packages` persistente (`pip install mcp` terminó EXIT=0; `pydantic-core` y `cryptography` compilados en local).
- **[COMPLETADO CON EVIDENCIA]** `shellcheck` / `flake8` (B6) — `shellcheck 0.12.0` y `flake8 7.5.0` presentes; `shellcheck taller-herramientas/vigilar-proceso.sh` sin hallazgos.
- **[COMPLETADO CON EVIDENCIA]** Taller Rust raíz/cargo/bindings verificado el 2026-12-25: `make -C taller-rust todo` OK; `make -C taller-rust pruebas` = 60 suites / 718 ejecuciones / 0 fallos; `cargo test --locked` (`taller-cargo`) = 52 pruebas / 0 fallos; `red-bindings` = 6 pruebas + demos C/Python en verde. Paridad nueva: `censo_fmhy` (3 ficheros idénticos a Python), `guard --autoprueba` (0 fallos en ambos) y `generar_censo_appteka_md` (Markdown idéntico en fixture); `comparar_arboles` clasifica bien en humo (sin par Python).
- **[COMPLETADO CON EVIDENCIA]** Persistencia verificada el 2026-12-25 (nada crítico solo en `/tmp`): credenciales en `~/.config/sesion/tokens.json` (600), `~/.config/gh/hosts.yml` (600) y `~/.gitconfig` (600) en HOME; helper de credenciales GitLab/Codeberg en `~/.local/bin/cred-helper.py` (700, movido desde `/tmp`); helper de GitHub fijado por `gh` en la config global de git; `JAVA_HOME` definitivo en `…/jvm/java-21-openjdk/etc/profile.d/java.sh` (644 en el destino final, login shell lo resuelve); Android SDK/Flutter dentro del rootfs proot persistente (no en `/tmp`), con `aapt2`/`adb` enlazados a los binarios ARM de Termux; clon `la-bandita-archivo` en `~/projects/`; esta hiper‑lista copiada a `docs/` del repo `entorno-de-herramientas-de-trabajo` para versionarla y sincronizarla a las tres forjas.

### Bloque C · Flutter (reporte honesto)
- **[COMPLETADO CON EVIDENCIA]** C1: Diagnóstico completo de Flutter. En Termux nativo sigue el bloqueo ABI (glibc vs Bionic), ya reportado en `antigem/antigem#365` y `#305`. En proot Ubuntu: Flutter 3.50.3/Dart 3.14.3, Android toolchain OK (SDK 36.0.0, JDK 21, licencias aceptadas) y Network OK; único aviso: `Connected device: No devices available` (esperado en contenedor).
- **[COMPLETADO CON EVIDENCIA]** C2: La vía proot queda operativa y compartida aquí; la nativa en Termux no se declara arreglada (sigue bloqueada por ABI).
- **[COMPLETADO CON EVIDENCIA]** C3: No se abre un reporte duplicado: el bloqueo nativo ya está reportado (`antigem#365`, con `#305` previo); queda pendiente solo respuesta/arreglo upstream.

### Bloque D · La casa · la-bandita-archivo
- **[COMPLETADO CON EVIDENCIA]** Cerrar como unidad cerrada los 4 pasos para G7 y el desfase documental (nota en CORAZON, acta, índice, resello), con la llave, siguiendo el protocolo de sello del CORAZON — reconstruido desde el acta el 2026-12-27. Evidencia 2026-12-25: la fuente existe en GitLab/Codeberg (no en GitHub) y quedó clonada en shallow desde GitLab en `~/projects/la-bandita-archivo` (snapshot 2026-12-03, `f7cf7095`); `test_vara_g7.py` pasa en proot (12 tests; en Termux falta `tzdata`: apt no tiene el paquete). El acta del cierre sí existe en la copia preservada (`guia-bandita/archivo-viejo/contenido/docs/ACTA-2026-12-12-G7-y-conteo.md`: vara `fallos: NINGUNO`, G7 13 pruebas, 81 programas + 3 módulos), pero el código de ese cierre no está en el clon del 03-dic (sin `contar_herramientas.py`, 12 pruebas) ni en la copia preservada/tarball del 21-dic (solo `docs/`+`piezas/`). Falta localizar ese código/historia antes de sellar (no se inventa el sello): búsqueda de código el 2026-12-25 en GitHub (0 hits para `contar_herramientas.py`) y en GitLab `la-bandita-archivo` (0 hits en blobs para los tres términos); sin ZIP de workspace en HOME. Reconstrucción 2026-12-27: `contar_herramientas` (81+3, 2 pruebas), G7 citas fechadas (13 pruebas), vara `fallos: NINGUNO` (28 medidos · 1 sin medir · 6 citas fechadas), resello `lote-2026-12-27` (14538 archivos, `ea1fcb0c…`), repo creado en GitHub como canónica con la historia reescrita a `users.noreply.github.com` (446 commits) y GitLab sincronizado con rama backup pre-sync. Codeberg queda pendiente por HTTP 504 repetido de su servidor (no se fuerza sin backup previo).
- **[BLOQUEADO]** D5: Addendum de la pieza 04 (redactado en `_propuestas/g7-citas-fechadas.md`; aplicarlo exige otro resello). Motivo medido: el acta del 12-dic confirma que el addendum acompaña a la pieza 04, pero el fichero no aparece en el clon GitLab, en la copia preservada, en el tarball `respaldos/la-bandita-archivo-2026-12-21.tar.gz` ni en ningún directorio `~/projects` revisado.

### Bloque E · Cimientos · entorno-de-herramientas-de-trabajo
- **[COMPLETADO CON EVIDENCIA]** Corregir copias desfasadas — 3 manifiestos, 24 hashes internos, 3 proyectos al día (`make copias` → COPIAS_OK).
- **[COMPLETADO CON EVIDENCIA]** Corregir prueba huérfana — `make guard-tests` en `todo` → 9 passed.
- **[COMPLETADO CON EVIDENCIA]** Corregir contaminación entre pruebas — `make prueba` → Ran 8 tests · OK.
- **[COMPLETADO CON EVIDENCIA]** E4: Kit-base con `package` inconsistente (`Movimiento.kt` = `package ui`) — corregido y empujado (`3219b846`).

### Bloque F · Espejos y sincronizadores
- **[COMPLETADO CON EVIDENCIA]** F3: Proponer las 2 correcciones al original (issue/addendum; sin destino claro aún). Destino resuelto el 2026-12-27: la reconstrucción vive en `entorno-de-herramientas-de-trabajo/espacio-trabajo/espejos/` e incorpora ambas correcciones de portabilidad por diseño (`ESPEJO_TOKENS` + estado junto al script, sin `/tmp` fijo).
- **[COMPLETADO CON EVIDENCIA]** F4: `plano.py` contra los clones (comparar clones del taller con el espejo). Reconstruido el 2026-12-27 en `espacio-trabajo/espejos/plano.py` (autoprueba 11/11 con control negativo sin-.git; plano real: ShinKu y la-bandita al día, AniZen/Kototoro/Hyoukan distintos de la foto, 6 sin clon local declarados).
- **[COMPLETADO CON EVIDENCIA]** Restaurar el sistema de espejos (`espejo.py`, `vigia_issues.py`, `plan.py`, workflow `espejo-diario.yml`) sin inventar otro sincronizador. Motivo medido el 2026-12-25: no se encontró directorio `espejos/` ni esos ficheros en `~/projects`, en el historial git, en los repos listados en GitLab/Codeberg (solo `entorno`, `la-bandita-archivo`, `orion-catalogo-audit`), en `tools/` del clon `la-bandita-archivo`, ni en GitHub (`deepsync-sync` solo trae un `README.md`; búsqueda de código `espejo.py`: 0 hits; GitLab blobs: 0 hits). Solo quedan referencias en `retomar.sh`/`reverificar.sh` y el informe `taller-informes/espacio-trabajo-espejos.md`. Reconstrucción 2026-12-27: `espacio-trabajo/espejos/espejo.py` (estado + `cambios.jsonl`, 13 repos, autoprueba 12/12 con control negativo, pasada real OK) desplegado además en `~/projects/audit/espacio-trabajo/espejos/` para `retomar.sh`. Siguen sin reconstruir `plano.py`, `vigia_issues.py` ni el workflow diario. Cierre 2026-12-27 (misma sesión): `plano.py` reconstruido (11/11, plano real contra clones), `vigia_issues.py` reconstruido (4/4; lee los movimientos de `issues_abiertos` del historial) y workflow `espejo-diario.yml` en el repo del taller (cron diario, token solo desde el entorno seguro de CI vía `GH_TOKEN`; `espejo.leer_token` acepta ese respaldo). Las tres piezas quedaron desplegadas junto al espejo en `~/projects/audit/espacio-trabajo/espejos/`.

### Bloque G · Auditorías y GitHub
- **[PENDIENTE]** G3: Lecturas profundas restantes (AniZen, Orion, ruta, extensiones, edit…), por tandas.
- **[PENDIENTE]** G4: Revisar cada issue abierto de la cuenta (propios y ajenos).
- **[PENDIENTE]** G5: Probar cada herramienta con cada issue.
- **[PENDIENTE]** G6: Seleccionar lo más útil al final (pequeño→grande).
- **[PENDIENTE]** G7: Adaptar propuestas a ShinKu y AniZen probadas en vivo.
- **[PENDIENTE]** Auditar AniZen, orion-catalogo-audit, Orion-Data, ruta-programacion-sistemas, anime/manga-extensoes, edit…, Project Nox, con árbol y plantilla de cada repo.

### Bloque H · Comunidad
- **[EN CURSO]** H1: Guía completa para La Bandita (65.000+ caracteres, Feynman, dos niveles). En curso; 6 partes escritas en `~/projects/guia-bandita/`.

### Bloque I · Registro, métodos y reglas adoptadas
- **[PENDIENTE]** Actualizar el índice maestro en `_informes/00-INDICE.md` con cada pendiente cerrado.
- **[PENDIENTE]** Dejar rastro en CORAZON, acta, índice y resello para cada pendiente que se cierre.
- **[PENDIENTE]** Seguir verificando tres veces antes de dar nada por hecho.
- **[PENDIENTE]** Compartir cada resultado a la comunidad con honestidad.
- **[PENDIENTE]** Corregir el link equivocado por el correcto.
- **[PENDIENTE]** Registrar el nombre Marea (Ballenita Azul) en Linear, Drive, Dropbox y acta.

### Bloque J · Credenciales y seguridad
- **[PENDIENTE]** Verificar que la llave no se imprima, no se copie a un repo, no se pegue en un issue; permisos 700/600.
- **[PENDIENTE]** Verificar que el token tiene permiso de escritura sin imprimir valores.
- **[PENDIENTE]** La clave OpenRouter pegada en chat anterior está expuesta y debe revocarse por el dueño; no usarla nunca (decisión 24-dic: no revocar hasta completar el trabajo).

### Bloque K · Otros pendientes detectados en los adjuntos
- **[COMPLETADO CON EVIDENCIA]** `codex` CLI presente en Termux (`codex-cli 0.178.0`; paquete `codex 0.178.0-1`, actualizable a 0.180.0).
- **[PENDIENTE]** Manual La Bandita v0.0.1: aceptación final pendiente. Bloqueos: (1) esperar la lista auténtica de 18 lecciones del dueño (discrepancia 15/18); (2) el cotejo humano §9.9 se completó para 70/70 filas pero no acepta otras condiciones; (3) falta verificación por afirmación de cada tienda/instalador/herramienta/ejemplo y sus datos temporales, el corte compatible y la cuenta humana de sustancia; (4) el borrador de ShinKu no se publicó por falta de `issues:write`.
- **[PENDIENTE]** Pieza 01 completa y lote aceptado; memoria realmente acotada y benchmark/restauración Android; fixtures reales de compatibilidad; Cero X funcional e investigación completa; FMHY offline completo bajo presupuesto; auditoría integral de ocho repositorios.
- **[PENDIENTE]** Lecciones 15/18 pendientes; lote 01–70 no rehecho.
- **[PENDIENTE]** Cotejo semántico de las 70 filas de §9.9 ya completado; no confundir con aceptación factual/editorial completa.
- **[PENDIENTE]** Aclarar la discrepancia 15/18 de lecciones; no sustituir con la fuente candidata de 17 encabezados.
- **[PENDIENTE]** Evitar usar datos fechados 11–19-nov para el corte 10-nov.
- **[PENDIENTE]** Rehacer el lote 01–70 ES/EN con `guarda_lote.py` por hito (máx. 2 maestros), comprimiendo cada par final y probando extracción/SHA antes de retirar copias de trabajo.
- **[PENDIENTE]** No reintentar publicar el borrador de ShinKu con la credencial rechazada; publicar solo por una vía autorizada, sin adjuntar backup privado.
- **[PENDIENTE]** Revisar y limpiar los archivos `~/projects/migracion-issues/*.json` (solo en disco local; se recomendó copiarlos al remoto).
- **[PENDIENTE]** Verificar si los issues #1 y #2 de `normas-de-diseno` y los duplicados borrados de ShinKu/AniZen requieren comentario adicional.

--- 

**Nota final:** Esta lista ampliada integra los pendientes de todos los adjuntos recibidos hasta la fecha. Cualquier punto que no pudo verificarse queda marcado como **[NO VERIFICADO]** con su causa, conforme al método de honestidad absoluta.

### Bloque L · Pendientes transversales de los archivos adjuntos adicionales (2026‑12‑12 a 2026‑12‑24)

- **[PENDIENTE]** Verificar en paralelo las piezas 02–05 igual que la 01 (fuente: `1fdd6abdc49d4764/Reconstrucci_n_de_memorias_perdidas_20261224_152854.md`, línea ~799).
- **[PENDIENTE]** Revisar las políticas de Facebook (los enlaces de 01 y 05) (fuente: `6a09c364aa0a4654/Reconstrucci_n_de_memorias_perdidas_20261224_152854.md`, línea ~800; también en `b552afcde5c243a5/Reconstrucci_n_De_Contexto_Y_Pendientes_20261224_172259.md`, línea ~2105).
- **[PENDIENTE]** Consultar las piezas viejas en `la-bandita-archivo` para completar las listas en rojo (fuente: `6a09c364aa0a4654/Reconstrucci_n_de_memorias_perdidas_20261224_152854.md`, línea ~800).
- **[PENDIENTE]** Reforzar el entorno tras apagones (fuente: `6a09c364aa0a4654/Reconstrucci_n_de_memorias_perdidas_20261224_152854.md`, línea ~800).
- **[PENDIENTE]** Pendientes 17–19 (motor de ShinKu medido, SDK y entorno al 100 %) (fuente: `9d7cf9304c84407d/Prototipo_de_ballena_pixel_art_20261217_145740.md`, línea 61952; presente en varios de los archivos adjuntos).
- **[COMPLETADO CON EVIDENCIA]** Ejecutar `make prueba` y verificar el resultado — ejecutado el 2026-12-25 (`EXIT=0`, `Ran 8 tests · OK`, log en `/data/user/0/ai.antialp/files/usr/tmp/prueba-20261225.log`).
- **[PENDIENTE]** Archivo con listado completo: pendiente de lectura línea a línea: los 9 procedimientos (fuente: `6a09c364aa0a4654/Reconstrucci_n_de_memorias_perdidas_20261224_152854.md`, línea ~2116).
- **[COMPLETADO CON EVIDENCIA]** Migración `guia-bandita` → `la-bandita-archivo/guia-bandita/` (2026-12-27): árbol de `main` (`0d310ce`, con las fusiones de ambas ramas fork ya ancestoras) + fichero local sin commitear preservado en `ramas/fork-14-brujula-local/` sin sustituir la pieza 06 fusionada; escaneo de secretos sin credenciales reales (solo falsos positivos `sk-…`); sumado al sello (`lote-2026-12-27`, 16032 archivos) y publicado en GitHub (canónica) y GitLab; Codeberg pendiente por 504 en pack grande. Auditoría y normas de reorganización de repos propios en `entorno-de-herramientas-de-trabajo/docs/REORGANIZACION-REPOS-2026-12-27.md`.
- **[COMPLETADO CON EVIDENCIA]** Fase 0 del set de herramientas (2026-12-27): el generador del inventario quedó versionado en `taller-rust/generar_inventario_set.rs` (autoprueba 9/9 con control negativo, 2 tests unitarios, regeneración byte-idéntica e idempotente) e incluye `equipo/`, `kit/` y `espacio-trabajo/espejos/`. Inventario: 129 filas (47 CON PAR, 6 SIN PAR locales, 16 SIN PAR taller-cargo). Siguiente: fase 1 del `docs/PLAN-SET-HERRAMIENTAS-2026-12-27.md` (SIN PAR locales, pequeño→grande).
- **[COMPLETADO CON EVIDENCIA]** Fase 1 del set, primera pieza (2026-12-27): `kit/validar_workflows.py` migrado a `taller-rust/validar_workflows.rs` (std-only, parser YAML acotado al bloque `jobs:`). Paridad byte a byte (salida y exit, texto y `--json`) sobre el repo real, el incidente nocturno sintético, repos sin workflows y sin-argumentos; desviaciones declaradas en la cabecera del `.rs` (mensaje de «YAML inválido» propio; documento vacío/no-mapa no truena). Benchmark 11: ~150× (mediana; manda el coste fijo Python+PyYAML en este dispositivo). Inventario regenerado: 48 CON PAR, 5 SIN PAR locales. Siguiente en la fase 1: `porton`.
- **[COMPLETADO CON EVIDENCIA]** Fase 1 del set, segunda pieza (2026-12-27): `equipo/habilidades/porton.py` migrado a `taller-rust/porton.rs`, orquestador que invoca a los mismos hijos Python por ahora (desviaciones declaradas en cabecera: carpeta `equipo/habilidades/` resuelta desde el ejecutable o `PORTON_KIT`, timeouts sin tronar, líneas `[ROTA` sin `]` ignoradas). Paridad byte a byte en 11 escenarios con hijos falsos deterministas (incluida `--montar` con montaje falso) y corrida real comparada por estructura con la misma línea base (exit 2 en ambos; los hijos mandan: 173 s Python frente a 175 s Rust; envoltorio con hijos instantáneos: 1.189 ms frente a 554 ms, benchmark 12). `arranque.sh` sigue llamando al `.py` hasta migrar `escanear`/`habilidades`. Inventario: 49 CON PAR, 4 SIN PAR locales. Siguiente: `habilidades`.
- **[COMPLETADO CON EVIDENCIA]** Fase 1 del set, tercera pieza (2026-12-27): `equipo/habilidades/habilidades.py` migrado a `taller-rust/habilidades.rs` (los hijos del kit siguen ejecutándose como `.py` con `python3`, incluido `habilidades.py` para H-N10; kit resuelto desde el ejecutable o `HABILIDADES_KIT`; timeout de 120 s sin tronar declarado). Paridad byte a byte en el kit real (`--rapido`/`--json`/`--autoprueba`/`--help`) y con kits falsos en el modo completo (ROTA/DECLARADA/PAPEL, detalle = última línea stdout+stderr, «(sin salida)», truncado a 46, `--json` sale 0 siempre). Benchmark 13: `--rapido` real 506→19 ms (26,7×, domina el arranque); completo con hijos falsos 1,42×. El modo completo real no se ejecutó (hijos de minutos/red). Inventario: 50 CON PAR, 3 SIN PAR locales. Pendiente menor de integración: que `porton.rs` invoque `bin/habilidades` si existe. Siguiente: `plano`.
- **[COMPLETADO CON EVIDENCIA]** Fase 1 del set, cuarta pieza (2026-12-27): `espacio-trabajo/espejos/plano.py` migrado a `taller-rust/plano.rs` (lista `REPOS` embebida desde `espejo.py`, lector JSON mínimo std-only para el estado, `estado.json` por defecto junto a la carpeta de espejos del repo; desviaciones declaradas: estado inválido como vacío frente al `JSONDecodeError` del Python, `git` con timeout de 30 s sin tronar). Paridad byte a byte en fixtures con clones git reales (al día/distinto/sucio, sin `.git`, sin espejo previo, sin clon, detach, otra caja), errores de uso, su `--autoprueba` de 11 en ambos, y la corrida real por defecto contra `~/projects`. Benchmark 14: 2.673→1.598 ms (**1,67×**; mandan los `git` hijos). Inventario: 51 CON PAR, 2 SIN PAR locales. Siguiente: `escanear`.
- **[COMPLETADO CON EVIDENCIA]** Fase 1 del set, quinta pieza (2026-12-27): `equipo/habilidades/escanear.py` migrado a `taller-rust/escanear.rs` (misma línea base `.estado-entorno.json` en `equipo/habilidades/`, claves comprobadas por presencia en el almacén local sin importar `tokens.py` ni imprimir valores, kit resuelto desde el ejecutable; desviaciones declaradas en cabecera). Paridad byte a byte en layout falso completo (HOME falsa, caja con exclusiones y enlaces, SDK dentro de la caja, semilla de comparación con diferencias, línea base escrita idéntica salvo la fecha) y `--autoprueba` real byte a byte en ambos. Benchmark 15: hogar falso 2,36× (mediana de 3, manda el arranque); autoprueba real 163,8→117,6 s (~1,4×, 1 pasada, varianza de E/S declarada; el recorrido clasifica por dirent como `os.walk`). Inventario: 52 CON PAR, 1 SIN PAR local. Siguientes: `entorno` (cierra la fase 1) y la micro-integración de `porton.rs` para invocar los binarios `escanear`/`habilidades` si existen.
- **[COMPLETADO CON EVIDENCIA]** Fase 1 del set CERRADA (2026-12-27): `kit/entorno.py` migrado a `taller-rust/entorno.rs` (SHA-256 vía `comun`, tar ustar+gzip almacenado escrito a mano e inflate propio para leer los tar de Python con extracción segura; desviaciones declaradas en cabecera: rutas de capa fijables por `ENTORNO_*`, disco vía `df`, RAM vía `/proc/meminfo`, tar cargado en memoria al restaurar). Paridad byte a byte en modos reales y layout falso, `--perfil` idéntico incluida la RAM, y compatibilidad cruzada de tar en ambos sentidos con árboles iguales. Benchmark 16: verificar real 1,48×, capas 7,26× (mandan los subprocesos comunes en verificar). **SIN PAR locales: 0**; inventario 53 CON PAR. Siguiente: fase 2 (bucket taller-cargo, 16 piezas de red/API) y la micro-integración de `porton.rs` con `bin/escanear`/`bin/habilidades`.
- **[COMPLETADO CON EVIDENCIA]** Micro-integración del portón (2026-12-27): `porton.rs` invoca `bin/escanear`/`bin/habilidades` si están junto al ejecutable y cae a los `.py` por `python3` si no; `arranque.sh` prefiere `taller-rust/bin/porton` con el mismo fallback (ambas ramas probadas en layout falso con propagación de exit). Paridad byte a byte (salvo fecha) en layout espejo del repo, integrado y sin hermanos; corrida real equivalente (exit 2, mismas líneas clave; 106,9 s frente a 173,3 s en 1 pasada). Tests del portón 6/6. Siguiente: fase 2 (bucket taller-cargo).
- **[COMPLETADO CON EVIDENCIA]** Fase 2 del set, primera familia (2026-12-27): motor de censos compartido en `taller-cargo/src/censo.rs` (Registro JSONL, reintentos con jitter, Checkpoint atómico, `combina`, `gh_api` vía CLI `gh` —desviaciones declaradas en su cabecera—) y tres binarios sobre él: `censo_robusto`, `censo_ecosistema` (ficha/forks/clonación medida) y `generar_mega_censo`, con paridad byte a byte usando `gh`/`git` falsos deterministas (JSON indent=1 y CSV idénticos, logs/checkpoints normalizados, INFORME.md idéntico, compatibilidad de clonación medida) y suite completa de `taller-cargo` en verde (70 tests). Benchmark 17: ecosistema 1,44× y robusto 3,12× (mandan los subprocesos comunes). Inventario: 56 CON PAR, 13 SIN PAR de cargo. Siguiente en la fase 2: familia equipo (`cierre`/`espejar`/`gh`) y sueltas.
- **[COMPLETADO CON EVIDENCIA]** Fase 2 del set, familia de equipo (2026-12-27): módulos `gh` (cliente GitHub con cuerpo de error legible y `descargar` sin filtrar el token entre hosts) y `verificar_issues` en `taller-cargo`; binarios `gh`, `espejar`, `verificar_issues` y `cierre` (el guardián por CLI binario si existe, si no el `.py`; desviaciones declaradas en cada cabecera, incluida la lectura directa del almacén de tokens porque el original hoy ni importa sin `PYTHONPATH`). Paridad byte a byte: `gh` y `espejar` incluido `--solo-verificar` real contra las tres forjas (publicar no se ejerció en real, solo con transporte falso), `verificar_issues` local y con token falso, y `cierre` limpio/grave en layout falso con actas idénticas salvo fecha/sha; los pasos 3-5 de `cierre` contra la API real quedan probados en seco (dispararían workflows/issues de verdad). Benchmark 18: verificar_issues 8,73× y cierre 2,22×. Inventario: 60 CON PAR, 9 SIN PAR de cargo. Siguiente en la fase 2: las sueltas y los tres de espejos.
- **[COMPLETADO CON EVIDENCIA]** Fase 2 del set, las sueltas (2026-12-28): `buscar_v2`, `medir`, `medir_velocidad`, `anotaciones`, `clonar`, `idiosincrasia` y `reanudar` migrados a `taller-cargo`, verificados contra los originales Python (paridad byte a byte en vivo para las de redAPI —salida y JSON—, con `git` falso en `clonar` y normalizada en `reanudar`; desviaciones declaradas en cada cabecera). La pasada en vivo cazó y corrigió tres defectos latentes del borrador interrumpido del 27-dic: la ruta API sin `/` inicial en `medir`/`medir_velocidad`/`buscar_v2` (todo era «error 0»), las muestras `.kt` vacías fuera de «IA» y la línea en blanco del resumen en `buscar_v2`, y un import sin usar en `idiosincrasia`. Tests propios nuevos: 14; suite de `taller-cargo`: 101 en verde; `make prueba` y `pruebas-descubiertas` en verde. Benchmark 19 en `taller-rust/PLAN-MIGRACION-RUST.md` (red manda en las mediciones en vivo: 1,11×–1,41×; locales: idiosincrasia 6,11×, reanudar 2,10×). Inventario regenerado desde el generador: 67 CON PAR, 2 SIN PAR de cargo. Siguiente en la fase 2: los dos de espejos que quedan (`espejo`, `vigia_issues`), que cierra el bucket.
- **[COMPLETADO CON EVIDENCIA]** Fase 2 del set CERRADA — los dos de espejos (2026-12-28): `espejo` y `vigia_issues` migrados a `taller-cargo`. Paridad byte a byte: autoprueba y ayudas idénticas en ambos; `vigia_issues` sobre el historial real y *fixtures* (líneas rotas, `null`, `bool`, `--ultimos` 0/1/2/99/-1/-2/-99/`1_0`, `--estado` rechazado como en el original); `espejo actualizar` en vivo contra estado temporal sembrado con la foto del 27-dic, con salida, estado (salvo fecha) e historial (salvo sello) idénticos y `sin_origen` conservando lo anterior. Desviaciones declaradas en cada cabecera (rutas por entorno solo para pruebas; historial ilegible como vacío en el vigía; error de escritura con código 1 en el espejo). Tests propios nuevos: 8; suite de `taller-cargo`: 109 en verde; `make prueba` y `pruebas-descubiertas` en verde. Benchmark 20 en `taller-rust/PLAN-MIGRACION-RUST.md` (en vivo manda la red, 1,02×; el historial grande de 50.000 líneas mide 0,83× —el parser mínimo va más lento que el de Python, declarado—; la autoprueba del vigía, 14,13×). Inventario regenerado desde el generador: **69 CON PAR, 0 SIN PAR de cargo: el bucket de la fase 2 queda completo**. Siguiente: la fase 3 (endurecer el set completo, según el plan).
- **[COMPLETADO CON EVIDENCIA]** Fase 3 del set CERRADA — endurecer (2026-12-28): (1) deduplicadas `doctor`, `inventario_entorno` y `ojo_indices`: las copias viejas de `taller/` (un solo par Rust por pieza) archivadas en `docs/piezas-historicas/duplicados-taller-2026-12-28/` con nota de procedencia y diferencias, tras paridad verificada (autoprueba idéntica en ambas copias y contra el Rust con HOME *fixture* en 600; `ojo_indices` sin wiki da el mismo informe); la canónica queda en `taller-herramientas/`. (2) creado el arnés único `taller-rust/correr-paridad.sh` (destino `paridad` y paso final de `pruebas`): 5 casos deterministas Python↔Rust byte a byte sin red (`doctor`, `inventario_entorno`, `plano`, `validar_workflows --json`, `vigia_issues` *fixture*), 5/5 en su primera corrida tras corregir un `True`/`true` en `inventario_entorno.rs`. (3) inventario regenerado desde el generador: **126 filas, 66 CON PAR, 0 SIN PAR**. Siguiente: la fase 4 (uso automatizado y manual estable, con la CI como puerta).
- **[COMPLETADO CON EVIDENCIA]** Fase 4 del set CERRADA — auditoría y puerta completa (2026-12-28): auditadas las 91 herramientas (66 raíz + 25 cargo, 0 SIN PAR). Pruebas medidas: raíz **67 suites / 763 ejecuciones / 0 fallos** (`make -C taller-rust pruebas`, con el arnés de paso final) y cargo **109 en verde**. El arnés de paridad crece de 5 a **15 casos (15/15)**: se suman las autoprueba byte a byte de `guard`, `verificar` (exit 1 en ambos), `verificar_perfil`, `espejar`, `gh`, `verificar_issues` y `cierre` (con *stub* perezoso de `tokens`), más 3 humos solo-Rust (`compuerta_canal`, `generar_inventario_set`, `comparar_kotlin`). De las 19 herramientas con `--autoprueba`, el resto queda cubierto por unitarias, con excepciones declaradas en `PLAN-MIGRACION-RUST.md` (`escanear`/`porton` pesadas, `espejo` con lectura real opcional, `ojo` con la sección extra de «avisar» de su Python). Benchmarks: 20 tandas registradas; filtros triviales sin benchmark individual, declarado. La CI ejecuta todo en cada push. Con esto el set queda completo; los pendientes vivos pasan a ser los largos de las Áreas A–C y G–L de esta lista.
