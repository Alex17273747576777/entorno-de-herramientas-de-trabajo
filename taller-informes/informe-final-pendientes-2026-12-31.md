# Informe final de pendientes — 2026-12-31

**Verificación de esta ejecución:** 2026-12-31 (America/Santo_Domingo). Repositorio `main`, HEAD inicial `e88e9209200725fcead21e5d112449e6c9fe6647`; árbol limpio. `git ls-remote origin refs/heads/main` y `git ls-remote gitlab refs/heads/main` devolvieron ambos `e88e9209200725fcead21e5d112449e6c9fe6647` antes de crear este informe.

Este informe concilia las 98 filas de `taller-informes/pendientes-maestro-2026-12-29.md` contra la verificación del contexto, el CHECKPOINT, SEGUIMIENTO y los cuatro cierres de hoy. “Cerrado antes de hoy” conserva el estado previo HECHO del maestro; no implica que se haya repetido hoy cada prueba externa. Los pendientes sin nueva evidencia se mantienen abiertos, limitados o sujetos a decisión. No se eleva ningún estado a cerrado sin ruta/commit verificable.

## Panel fila a fila M01–M98

Las filas mantienen el identificador y el título del maestro. La última columna resume el fundamento registrado; la fuente maestra contiene el detalle, acción siguiente y referencia de origen por fila.

| ID | Pendiente del maestro | Estado verificado al cierre | Evidencia / motivo |
|---|---|---|---|
| M01 | Lote A · Reporte de Estado de Lotes (plazo 24-dic) | CERRADO ANTES DE HOY | `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` existe (4.549 B); commit `f62f8cd` citado en SEG:39 |
| M02 | Lote B · 9 censos `censo_<app>.md` + `censos_resumen.csv` | CERRADO ANTES DE HOY | los 9 + resumen existen en `taller-informes/censos-2026-12-29/` (commit `632c341`); Appteka 1.065 filas, Miyomi 191 API viva; Wotaku/EverythingMoe/AniPirate declarados 0 filas «sin cosecha» |
| M03 | Lote B · Descargas (verificación parcial) | CERRADO ANTES DE HOY | suma `download_count` API: Kototoro 137.462, ShinKu 6.785, AniZen 366 (suelo, sin canales F-Droid/Izzy), Miyomi 0; commit `bbbfe24` |
| M04 | Lote B · Verificaciones restantes: dispositivo y reproducción de reportes | LIMITADO POR ENTORNO | Kotlin retirado de este entorno (SEG:38) y sin dispositivo/emulador aquí |
| M05 | Lote C · `registro_errores.csv/.md` 10 campos | CERRADO ANTES DE HOY | 16 filas × 10 campos re-medido hoy (resuelto 8 · abierto 6 · documentado 2); en git desde `0a04fb4`; vocabulario aprobado por el dueño 17:33 (H borrador:11-14) |
| M06 | Lote D · Matriz cobertura 12×9 | CERRADO ANTES DE HOY | 108 celdas re-medido hoy (SI 28 · PARCIAL 11 · NO 7 · SD 62, `#N` ya no es valor); en git desde `0a04fb4` |
| M07 | Lote E · Arquitectura feed híbrido v1.0 (plazo 24-dic noche) | CERRADO ANTES DE HOY | `taller-informes/feed-arquitectura-E-2026-12-29.md` (460 líneas) existe; en git desde `b373450`; antes «no existía» (LCH:401) quedó superado |
| M08 | Lote F · Piloto feed + `feed_antigem.xml` + SQLite (plazo 27-dic) | CERRADO ANTES DE HOY | XML OPML 11.471 outlines (11.467 hojas), SQLite 11.113 únicos `integrity_check=ok`, 3 excluidos por 404; en git desde `b373450`; revisión en `feed-piloto-F-revision-2026-12-29.md` |
| M09 | Lote F · Feed consumible tipos A/B/C en las 4 apps destino | LIMITADO POR ENTORNO | el piloto sirve como registro de índices deduplicado, no como feed de novedades consumible por ShinKu/AniZen/Yugen/Kototoro |
| M10 | Lote G · Informe optimización ≥3 antes/después (plazo 29-dic) | DECISIÓN DEL DUEÑO | Retirado por orden del dueño al retirar Kotlin; nada fabricado (correcto) |
| M11 | Orden v2.1 oficial (formato de C/D/E/F vivía solo ahí) | DECISIÓN DEL DUEÑO | La Orden reconstruida provisional existe en `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` (`0a04fb4`); la oficial sigue ausente. |
| M12 | Lote H · Informe de cierre del ciclo (plazo 31-dic) | SIGUE ABIERTO | Borrador integrado de 617 líneas en disco (`lote-h-informe-cierre-…-BORRADOR.md`, en `0a04fb4`); plazo futuro, no vencido |
| M13 | P1 · Clasificación 416 candidatos Appteka | CERRADO ANTES DE HOY | HECHO 416/416 en disco (inactivo 166, propio 124, revisar 115, sin acceso 6, personal 5); el «320/416 + 96» era la foto de la mañana del 24-dic |
| M14 | P2 · Pieza 06 deduplicación (~4.200–4.600 car.) | CERRADO ANTES DE HOY | los repetidos son etiquetas estructurales de atribución; las 3 variantes ya VERDE; premisa superada por `f090a42` |
| M15 | Pieza 06 · Unificación desde todas las copias (decisión 29-dic) | CERRADO ANTES DE HOY | trío canónico único 78.825 / 78.698 / 47.576 car. (re-medido hoy en `~/projects/guia-bandita/publicaciones/`), commit local `3076d77` |
| M16 | Pieza 06 · Push de `guia-bandita` a su remoto | SIGUE ABIERTO | `guia-bandita` está `ahead 18` de `origin/fork/14-brujula`, árbol limpio, sin push |
| M17 | Pieza 06 · Borrados de copias en `la-bandita-archivo` | SIGUE ABIERTO | 4 ` D` de `06-canserbero*`), coherente con «eliminar duplicados anteriores» (doc:3), pero **sin commitear** en ese repo |
| M18 | Cosecha real Wotaku / EverythingMoe / AniPirate (Lote B vacío declarado) | SIGUE ABIERTO | los 3 `censo_*.md` declaran «sin datos cosechados» |
| M19 | Matriz D · 62 celdas `SD` sin evidencia (36 = M18; 12 dispersas; fila Accesibilidad 9/9 SD) | SIGUE ABIERTO | SD 62 de 108 |
| M20 | Publicaciones 13–120 (#44; la 13 iniciada, resto pendiente) | SIGUE ABIERTO | no constan las piezas 13–120 completas en las fuentes leídas |
| M21 | Pieza `05` Meta (enlaces `dispatchers.io`, listas atrasadas) | CERRADO ANTES DE HOY | 0 tokens de ese dominio en base y META, base VERDE 51.857 car. (medido 28-dic); META roja solo por mínimo C14 como todas las recortadas |
| M22 | Piezas `08` terminar; `09`/`10` confirmar | CERRADO ANTES DE HOY | 08 = 51.094, 09 = 51.626, 10 = 51.393, las tres VERDE (medido 28-dic) |
| M23 | Regenerar variantes META/PRIVADA de listas restantes | SIGUE ABIERTO | Pendiente en las listas no rehechas tras la migración de la casa |
| M24 | Lote C · Alcance de las 16 filas (¿barrido exhaustivo?) | DECISIÓN DEL DUEÑO | las 16 filas cubren sobre todo errores de esta sesión |
| M25 | Lotes E/F · Validación del alcance corregido y de la interpretación del piloto (§5.3: feed de repos vs series seguidas) | DECISIÓN DEL DUEÑO | E generado (M07) y F válido como registro (M08), pero sin validación del dueño de que «feed de repos por índices» satisface el §5.3 original |
| M26 | Adaptar tonos (`B7`) | DECISIÓN DEL DUEÑO | Sin ejecutar; criterio editorial sin definir en las fuentes |
| M27 | Mover 11 comentarios dentro de su carpeta en `publicaciones/` | SIGUE ABIERTO | Pendiente (movimiento de ficheros en la casa) |
| M28 | Restaurar/catalogar las 362–367 piezas viejas (#45) | SIGUE ABIERTO | Pendiente de catálogo |
| M29 | Guía pública completa La Bandita 65k+ (#47) / H1 | SIGUE ABIERTO | piezas 01–14 existen y la 06 quedó unificada (M15), pero la guía completa 65.000+ no consta cerrada como unidad |
| M30 | Organización general de repos (#48) | DECISIÓN DEL DUEÑO | Sin decidir en las fuentes |
| M31 | Índice `01–120` (#49) | SIGUE ABIERTO | Pendiente como índice completo (depende de M20 para cerrar los huecos) |
| M32 | Cierre anterior: 3 lecciones, pieza `01`, lote `01–70` — lista auténtica 15/18 | DECISIÓN DEL DUEÑO | Bloqueado por la lista auténtica de 18 lecciones del dueño (15/18 sin resolver; no sustituir por la candidata de 17) |
| M33 | Fuente `la-bandita-archivo` como canónica en tres forjas | CERRADO ANTES DE HOY | casa en GitHub (446 commits reconstruidos) + GitLab + Codeberg tras respaldo; clon local presente (§3) |
| M34 | `red_bindings` C/Python: terminar y probar | CERRADO ANTES DE HOY | `make -C taller-rust/red-bindings pruebas` en verde (6 Rust + demo C + demo Python) |
| M35 | Integración binarios Rust en `retomar.sh`/`portero-taller.py` (fase 5) | CERRADO ANTES DE HOY | portero y validador usan binarios Rust con fallback; paridad byte a byte verificada |
| M36 | Benchmarks comparativos completos Rust vs Python, todas las herramientas (fase 4) | SIGUE ABIERTO | comparativo de 12 casos medido 28-dic (media geométrica 6,15×; HIPER:256) y 20 tandas en el plan del set; no hay benchmark individual para cada herramienta |
| M37 | Revisar trabajo interrumpido [A4]–[A13] (`TOOL-UNCLOSED-AT-TURN-END`): políticas Facebook, `clasificar_enlaces.rs`, copia en proot, lectura `Miyomi-original`, pet `whale_gen.py`/`pet_big.png` | SIGUE ABIERTO | `whale_gen.py` y `pet_big.png` **no existen** en este repo |
| M38 | Documentar medición de memoria por petición (~1.150 B/petición) | SIGUE ABIERTO | No retomado |
| M39 | Documentación técnica completa (diagramas, despliegue, panel de seguimiento, revisiones cada 2 semanas) | SIGUE ABIERTO | hay README/CHANGELOG y docs de auditoría; sin panel ni revisiones programadas |
| M40 | Regresión automatizada periódica (`orquestar` corrió una vez; sin cron) + verificar la trimestral | SIGUE ABIERTO | 00) pero nunca ha disparado; sin regresión periódica |
| M41 | Aclarar «15/16/17»: ¿publicaciones o herramientas? | DECISIÓN DEL DUEÑO | Nunca aclarado en las fuentes |
| M42 | `normas-de-diseno` #1 (procedimiento auditar) y #2 (histórico censo): ¿cerrados cumplen criterio o reabrir? | DECISIÓN DEL DUEÑO | #1 y #2 están **CLOSED**; el #3 ya no existe (es el duplicado borrado) |
| M43 | Comentario adicional en `ShinKu#75`/`AniZen#113` por los 4 duplicados borrados sin constancia | SIGUE ABIERTO | Sin constancia de comentario previo al borrado |
| M44 | ShinKu `C1/C2`: medir motor (#75, bloqueado por memoria sandbox) y SDK al 100 % | LIMITADO POR ENTORNO | Bloqueado por memoria en el sandbox según [A14] |
| M45 | `C6/C7`: `Miyomi#96` (modo claro ilegible, esperando a Mikio) y `Miyomi#97` (4 apps ausentes) | LIMITADO POR ENTORNO | #96 en espera del mantenedor; sin respuesta en las fuentes |
| M46 | `C3/C4/C5/C8/C9` + `E1–E12` (residual ShinKu/Miyomi/AniZen: escaneos sobre clones, anti-patrones en originales, responder `ShinKu#68`, lecturas profundas, espejo por repo, etc.) | SIGUE ABIERTO | Sin ejecutar en bloque; clones y herramientas de escaneo sí existen localmente |
| M47 | Comprobar actividad real de `kisara` y licencia `NOASSERTION` de `Miyomi` antes de nuevas propuestas | SIGUE ABIERTO | Sin comprobar en las fuentes |
| M48 | 7 tickets de propuestas en repos de terceros (el token fino daba 403) | CERRADO ANTES DE HOY | con la cuenta conectada se publicaron decenas de issues (SEG:72, «60+»); hoy verificados los 7 de Kototoro #1337–#1343 OPEN (M49) |
| M49 | Issues Kototoro #1337–#1343 (7 títulos aprobados si descriptivos) | CERRADO ANTES DE HOY | los 7 re-verificados hoy con `gh` — #1337 OPDS (siempre separado), #1338, #1339, #1340, #1341, #1342, #1343, todos OPEN; registro en `kototoro-issues-publicados-2026-12-29.md`, en `0a04fb4` |
| M50 | Re-prueba física en Tecno Spark 20 Pro+ (`ShinKu#46`, revisión límite 2026-12-09) y seguimiento #43/#44/#48/#49 | LIMITADO POR ENTORNO | 53) |
| M51 | Auditar AniZen, orion-catalogo-audit, Orion-Data, ruta, extensiones, edit, Project Nox (G3) + revisar cada issue abierto (G4) + probar cada herramienta con cada issue (G5) | SIGUE ABIERTO | Parcial con auditorías 20–23-dic; G4/G5 sin cerrar en bloque |
| M52 | G7: adaptar propuestas a ShinKu y AniZen «probadas en vivo» | LIMITADO POR ENTORNO | Las propuestas estáticas existen (issues ya abiertos); la prueba en vivo exige builds/dispositivos |
| M53 | Fase posterior (orden 28-dic): responder cada comentario en todos los repos en su idioma, análisis tipo CodeQL/ESLint/Sonar, equilibrar forks (nomenclatura, locks, CI, logs, CLI) | DECISIÓN DEL DUEÑO | Registrada pero no ejecutada por orden («no hasta acabar esta lista»); contiene un conflicto explícito kebab/camelCase vs snake_case de Rust/Python |
| M54 | SonarQube (subparte de M53: sin instancia propia no hay cobertura) | LIMITADO POR ENTORNO | No desplegado en este entorno |
| M55 | Flutter nativo en Termux (ABI glibc vs Bionic) | LIMITADO POR ENTORNO | Sigue bloqueado en nativo y reportado (`antigem#365`, previo `#305`, sin respuesta); vía proot operativa y verificada el 25-dic (`flutter doctor -v` OK salvo «sin dispositivos») |
| M56 | `ojo_indices` contra el wiki real `edit/docs/misc.md` | CERRADO HOY | Fix de ojo + corrida real archivada; 8ef6017/699e33c y generador-indice-y-ojo-2026-12-31.md. |
| M57 | CVE/advisories (NVD/GitHub Advisory DB) + métricas FP/FN + distinguir falsos positivos propios en `secretos` (10) y `vulnerabilidades` (3 altos) | SIGUE ABIERTO | Sin conectar en las fuentes; los FP propios están contados pero no separados en la herramienta |
| M58 | `manifiesto` con paquete PNG (FFmpeg 9.1 ya instalado) y aplicar `anotar_emojis --revisar` a los índices | SIGUE ABIERTO | FFmpeg sí; paquete PNG y la aplicación automática constan «no mencionados/no aplicados» |
| M59 | Coordinar/limpiar `whisper.cpp`: modelos `base`/`small`, WAV, `transcripcion*.txt`, vídeo original | DECISIÓN DEL DUEÑO | modelos en `models/` (base 147.951.465 B, small 487.601.967 B), logs sin seguimiento, transcripciones en `$TMPDIR`, `FB_VID_20261220_102035.mp4` intacto en `/sdcard/Movies/Facebook/` |
| M60 | `~/projects/migracion-issues/*.json` solo en disco local (5 JSON: kisara ×2, ShinKu, Kototoro, AniZen) | SIGUE ABIERTO | existen los 5 en disco; sin constancia de copia al remoto (no están en este repo) |
| M61 | ¿`PLAN-SINCRONIZAR-RETOMAR-2026-12-18.md` quedó commiteado/limpio? | CERRADO ANTES DE HOY | el fichero existe versionado (`git log`: `2212fa3`, `4713667`, `19b3cd4`) |
| M62 | Destino de `lib/*.py` (arnés antiguo) y los 94 Python de `metricas`; meta «100 % Rust» | DECISIÓN DEL DUEÑO | El set principal ya es 0 SIN PAR (M63), pero `lib/` y copias vendoreadas siguen en disco |
| M63 | Set de herramientas fases 0–4 (inventario, paridad Python↔Rust, 0 SIN PAR) | CERRADO ANTES DE HOY | fases 0–4 cerradas, inventario 122–126 filas con 0 SIN PAR, arnés de paridad 16/16, CI como puerta |
| M64 | `armeria/herramientas/ojo.py` (373 líneas): ¿crear su par `ojo.rs`? | DECISIÓN DEL DUEÑO | 256), así que es una copia histórica sin cotejar |
| M65 | Escanear los 7 repos externos (vulnerabilidades + `escanear_linaje`) y auditoría humana/métricas Android | SIGUE ABIERTO | Sin ejecutar el escaneo completo en bloque sobre clones reales |
| M66 | Lenguaje natural «GitSearchAI» / proyectos «Courier» | DECISIÓN DEL DUEÑO | Sin modelo/API ni repo concreto; no verificado en red |
| M67 | CI real: job Rust en `pruebas.yml`, `taller-cargo --locked`, release `v0.3.0`, `guard-tests`, métricas/regresión frescas | CERRADO ANTES DE HOY | run `52092124712` success en ambos jobs (27-dic); release `v0.3.0` con tarball+SHA256; `guard-tests` 9 passed; METRICAS/REGRESION refrescados 27-dic con 0 regresiones |
| M68 | Espejos F3/F4: proponer correcciones al original, `plano.py` contra clones, restaurar sistema de espejos + workflow diario | CERRADO ANTES DE HOY | `espejo.py` (12/12), `plano.py` (11/11), `vigia_issues.py` (4/4) reconstruidos y desplegados; workflow `espejo-diario.yml` creado (token solo vía entorno CI) |
| M69 | `docs/CHECKPOINT-ACTUAL.md` desfasado desde 2026-11-27 | CERRADO HOY | CHECKPOINT alineado por 7b2b918; estado 699e33c/16a9c62 citado en docs/CHECKPOINT-ACTUAL.md. |
| M70 | README «Lo que viene»: `bin/medir-repo`, `bin/traer-piezas`, `bin/comparar-piezas` no existen | DECISIÓN DEL DUEÑO | Declarado a propósito en el propio README; siguen sin existir como binarios con ese nombre |
| M71 | `B7/B9/J2` imposibles declarados (ruff sin wheel Android, platform-tools x86_64, push https Termux) | LIMITADO POR ENTORNO | hoy `ruff` sí está presente y fija versión en CI (HIPER:66), así que B7 merece solo re-medición barata, no reapertura |
| M72 | Registrar nombre Marea en Linear/Drive/Dropbox y acta (I1); bitácora `ronda2` de 0 bytes | LIMITADO POR ENTORNO | Sin cuentas de esos servicios aquí; existe tracker local versionado en su lugar; la bitácora sigue en disco (verificado hoy) |
| M73 | Yugen fases 1+2: restauración git desde `Project-DeepSync/Yugen` | CERRADO ANTES DE HOY | el clon ya tiene `.git` con commit baseline local `e3f608e` (parches fase 1+2 aplicados, 57 ficheros), árbol limpio; antes «sin `.git`» (P24:58) quedó superado |
| M74 | Yugen: build verificado, subida a fork, cablear fase 2 (Y1) y corregir Y2–Y7, tests Y5/Y6 | LIMITADO POR ENTORNO | `signInWithToken` presente en el código (re-verificado hoy en 2 `.kt`), pero el propio commit declara «build no verificado» y «sin remote» (§3) |
| M75 | P3/P4 · Mega-censo: discrepancia 404 (`cranci1/Sora`, `kodjodevf/mangayomi` vs `kodjodevf/mihon`) | SIGUE ABIERTO | el piloto F excluyó los 3 por 404 verificado el 29-dic; el re-sondeo puntual sigue siendo barato |
| M76 | P5 · MusicBrainz monitor endurecido: re-verificar en la próxima pasada | SIGUE ABIERTO | Hecho según resumen, sin re-verificación posterior registrada |
| M77 | P6 · Clave OpenRouter filtrada en un chat anterior: revocar | CERRADO HOY · DECISIÓN DEL DUEÑO | Decisión expresa de no revocar; 7b2b918 y docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md. No es pendiente. |
| M78 | Resto de credenciales expuestas en chats/mensajes: revocar y rotar en cada plataforma | DECISIÓN DEL DUEÑO | 61); lo expuesto en chats se trata como comprometido hasta rotar |
| M79 | Verificar que la llave no se imprime/copia/pega y permisos 700/600; token con escritura sin imprimir valores | SIGUE ABIERTO | 169) |
| M80 | Claves en `docs/CLAVES-IDENTIFICADAS-2026-12-23.md`: 0 largas en disco | CERRADO ANTES DE HOY | HECHO como comprobación de disco; la revocación es M77/M78 |
| M81 | Pieza 06 y transcripción `small`: verificación escuchando el audio / subtítulo oficial | LIMITADO POR ENTORNO | No verificada por escucha humana ni contra subtítulo oficial en las fuentes |
| M82 | Validación en vivo de operaciones destructivas (`duplicados --borrar`, `permisos --corregir`, `texto --aplicar`, `indice --insertar`, pushes en vivo) | DECISIÓN DEL DUEÑO | Validadas con unitarias/mocks, no en vivo sobre repos reales (salvo lecturas y traslados de issues) |
| M83 | Contenido de las 49 «Salida truncada» + última respuesta perdida por límite del proveedor (export VC) | LIMITADO POR ENTORNO | Irrecuperable desde el export; declarado, no inventado |
| M84 | ID de sesión `ses_d4270a4d0ffe…` sin forma completa | LIMITADO POR ENTORNO | Sin cabecera completa en los exports revisados |
| M85 | Kotlin: «retirado» (alcance) vs binarios presentes con warning de librería nativa | DECISIÓN DEL DUEÑO | Hoy `d8` funciona y `kotlinc` imprime versión con warning (jansi/glibc) y cuelgue observado; «retirado» fue decisión de alcance del 29-dic |
| M86 | Foto vigente de publicaciones: «46/47 VERDE» (export) vs «49/51» (`publicaciones-ultimo.txt`) vs pieza 06 ya >50.000 | CERRADO HOY | Foto de publicaciones verificada; 699e33c y taller-informes/foto-publicaciones-2026-12-31.md. |
| M87 | Appteka: cerrar censo en 9 dimensiones y conciliar cifras (1.065 vs 1.093 filas / 851 repos del Plan Q1) | SIGUE ABIERTO | El censo generado hoy tiene 1.065 filas (M02); la cifra del Plan no está conciliada contra ese fichero |
| M88 | Versiones resueltas sin reabrir (SDK/JDK/ruff 0 hallazgos, `aspell`/`ffmpeg`, `comparar` remoto, deduplicaciones `lib.rs`/`recorrer`, ficheros paralelos, carrera de temporales, bugs `http://`/TLD C22, meta ≥55 herramientas, traslado `kisara` y duplicados, transcripciones `base`/`small`, automatización trimestral creada) | CERRADO ANTES DE HOY | HECHO con evidencia en las fuentes citadas |
| M89 | Kit-base `E4` (`Movimiento.kt` con `package ui`) | CERRADO ANTES DE HOY | HECHO y empujado (`3219b846`) |
| M90 | Misión «Verificar al 100 % el contexto» (acta de cierre) | CERRADO ANTES DE HOY | HECHO y cerrada 29-dic, 5/5, aceptada por el dueño en su alcance estructural (no línea-por-línea) |
| M91 | Q1-2027 (`#88` perfil MVP 12-ene, `#89` filtros 19-ene, `#96` interoperable, P1 `#90/#94/#95/#97`) | DECISIÓN DEL DUEÑO | 442-445) |
| M92 | Preguntas abiertas de la Orden §12 (borrador Appteka previo, fuentes del piloto, OPML de series, dispositivos) | DECISIÓN DEL DUEÑO | 47); quedan dispositivo y OPML de series como insumos no entregados |
| M93 | `scripts` fuera del repo en riesgo (P7): `clasificar_candidatos.py` en `$TMPDIR` y scripts de sincronización históricos | SIGUE ABIERTO | 0 rutas versionadas con ese nombre) |
| M94 | Mascota Marea (`F1/F2`): ajuste final y registro en servicios externos | LIMITADO POR ENTORNO | Sin constancia de cierre en las fuentes; los servicios externos no están conectados aquí |
| M95 | Índice maestro `_informes/00-INDICE.md`, rastro CORAZON/acta/resello por cierre, verificación ×3, compartir con honestidad (Bloque I) | SIGUE ABIERTO | Son reglas adoptadas y aplicadas por cierre en la casa (resellos `lote-2026-12-…`); el índice citado en PC A2 es de otra ruta (`_informes/`) |
| M96 | «AURA 02/05», «6 hilos», «17 hilos»; sesión e identidad entre exports | DECISIÓN DEL DUEÑO | Hueco declarado sin contexto en todas las fuentes; no mapeado a ningún pendiente concreto |
| M97 | Precisión de métricas/versiones citadas solo en texto de digest (velocidades, conteos de tests, hash de `verificar_enlaces.rs`) | LIMITADO POR ENTORNO | No re-comprobables desde el texto; las cifras vivas ya se re-midieron hoy donde importaban (C/D, pieza 06, issues) |
| M98 | Publicaciones de Facebook: revisar políticas y enlaces de `01` y `05` | SIGUE ABIERTO | La 05 quedó corregida en la casa (M21); la revisión de políticas como tal no consta cerrada |

## Residuales fuera de M01–M98

| Residual | Estado al 31-dic | Evidencia y acción siguiente |
|---|---|---|
| **P-01 — Orden v2.1 oficial ausente** | **DECISIÓN DEL DUEÑO** | `docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md` y `0a04fb4` contienen la reconstrucción provisional; el vocabulario provisional fue aprobado el 29-dic. Falta que el dueño aporte la Orden oficial o confirme la reconstrucción como definitiva. No se da por resuelta la ausencia del original. |
| **P-02 — 50 celdas SD de matriz D** | **SIGUE ABIERTO** | Reconciliado en `fb5e420`, `docs/CHECKPOINT-ACTUAL.md` y `taller-informes/verificacion-contexto-chat-anterior-2026-12-31.md`: 29 sin cosecha estructurada + 21 censadas = **50**. La matriz mantiene 108 celdas: SI 28, PARCIAL 23, NO 7, SD 50. Siguiente acción: cosechar con evidencia las 29 y revisar/documentar las 21 censadas; luego actualizar la matriz sin convertir SD por inferencia. |

**OpenRouter (M77):** cerrada por decisión del dueño: no revocar y no volver a incluir como pendiente. No se recomienda ni se ejecuta rotación en este informe.

## Resumen de conteos del maestro

| Clase | Al corte previo (98 filas) | Al cierre de hoy | Cambio comprobado |
|---|---:|---:|---|
| Ya cerradas antes de hoy (`HECHO`) | 26 | 26 | Sin cambio; son cierres que ya constaban en el maestro. |
| Cerradas hoy | 0 | 4 | M56, M69, M77 (decisión cerrada) y M86. |
| Siguen abiertas y ejecutables (`COMPLETABLE AHORA`) | 34 | 31 | M56, M69 y M86 pasaron a cerradas; el panel M39 queda parcial: el informe agrega el panel, pero no aporta por sí solo diagramas, despliegue ni calendario quincenal. |
| Limitadas por entorno | 16 | 16 | Sin cambio respaldado por un cierre local nuevo. |
| Decisión del dueño pendiente | 22 | 21 | M77 deja de estar pendiente por decisión explícita; las otras 21 filas siguen esperando decisión/insumo. |
| **Total** | **98** | **98** | **30 cerradas (26 previas + 4 hoy), 68 siguen abiertas/limitadas/a decisión.** |

Los residuales P-01 y P-02 se cuentan aparte y no se suman a las 98 filas. No se reclasificó como cerrado ningún otro pendiente únicamente por proximidad temática a una tarea de hoy.

## Trabajo de hoy, en secuencia

1. **Verificación del contexto al 100 %:** el informe `taller-informes/verificacion-contexto-chat-anterior-2026-12-31.md` registra lectura de 8.354/8.354 líneas y 884.883/884.883 bytes, mediciones contrastadas y límites del export. La reconstrucción es completa en estructura y hechos verificables; no puede recuperar literalidad truncada que nunca llegó al export.
2. **Regla de sesiones de agentes:** `16a9c62` añadió `reglas/REGLA-SESION-AGENTES-2026-12-31.md` y quedó sincronizado según el estado documentado. La regla exige verificar sesión antes de lanzar agentes.
3. **Generador de índice y `ojo_indices`:** `8ef6017` corrigió la clave de agrupación (número + slug) para los dos tríos nº 14, añadió `--wiki/--profundidad/--tope` al ojo y pruebas. `taller-informes/generador-indice-y-ojo-2026-12-31.md` registra 48 pruebas OK y la corrida real con profundidad 0: 127 semillas; 123 HTTP 200, un 401, un 429 y dos errores de red/respuesta. Los dos enlaces etiquetados como fuente `codeberg` son semillas externas halladas en una wiki ajena; **no** son acciones en Codeberg. La plataforma Codeberg fue abandonada por decisión del dueño, sin nuevos intentos allí.
4. **Auditoría U24:** `e88e920` añadió auditor, pruebas e informe. La reconciliación es **497 = 480 + 3×451 + 14×410**: 497 nodos GraphQL; 480 resultados REST accesibles; tres bloqueos 451; catorce issues en repositorios con Issues desactivado (410). El informe reporta 564 comentarios extraídos y reglas universales propuestas. Las reglas están en el informe, sin aplicarse a hilos externos.
5. **Conciliación de remotos:** antes de este informe, GitHub (`origin`) = GitLab (`gitlab`) = HEAD `e88e920`. Se volverá a comprobar tras el commit del informe.

## Siguiente acción propuesta (no ejecutada)

Orden recomendado para retomar el trabajo, dejando decisiones de alcance para el dueño cuando bloqueen:

1. Cerrar P-02 empezando por la cosecha estructurada de las 29 celdas, conservar evidencia por celda y recontar D; revisar después las 21 censadas.
2. Continuar los ejecutables prioritarios M18/M19 y M47/M75/M76/M79, sin confundir la observación del `ojo` con cierres ajenos ni repetir acciones en Codeberg.
3. Resolver decisiones que desbloquean lotes: P-01/M11, M24/M25, M32 y M92; luego atender los trabajos La Bandita (M16–M31) según esas decisiones.
4. Completar el alcance total de M39 (diagramas, despliegue y revisión quincenal) y actualizar los trackers en una tarea posterior; este encargo termina en este informe.
5. Tratar las limitaciones físicas/toolchain (M04/M09/M44/M50/M52/M54/M55/M71/M74/M81/M94) únicamente cuando exista el entorno requerido o el dueño redefina el alcance.

No se ejecuta ninguna de estas acciones aquí; solo se deja orden y próximo paso concretos.

## Limitaciones e incidencias

- **Export truncado:** hay salidas `Salida truncada`, fragmentos de tareas/respuestas cortados, IDs incompletos y cierre interrumpido por `Free usage limit reached`. La verificación de contexto documenta conteos y alcance; no se reconstruyen respuestas faltantes ni se asumen completadas tareas fallidas.
- **Red del `ojo`:** dos semillas fallaron transitoriamente durante la corrida (`privateers.wiki` y `adminforge.de`); el mismo informe advierte que habían respondido 200 en otra medición. No son cierres ni fallos permanentes probados. Además hubo resultados 401 (`cs.rin.ru`) y 429 (`xranks.com`).
- **U24:** tres resultados REST están restringidos por 451 y catorce por 410. Los comentarios correspondientes se incluyeron vía GraphQL cuando disponibles; no se afirma acceso REST a esos issues.
- **Automatizaciones:** M40 y menciones del CHECKPOINT describen automatizaciones, pero esta ejecución local no inspeccionó el backend de automatizaciones. Se conserva el estado citado por las fuentes locales, sin presentarlo como verificación independiente actual.
- **Alcance de la tabla:** las clases de M01–M98 se contrastaron con archivos versionados y commits locales. Las filas “cerrado antes de hoy” remiten al respaldo del maestro y no equivalen a repetir hoy todas las mediciones de upstream.

## Cierre de sincronización

Verificación previa a la redacción: `origin/main = gitlab/main = e88e9209200725fcead21e5d112449e6c9fe6647`. El commit de este informe se hará únicamente en este archivo y se empujará a ambos remotos. La comprobación final registrará el hash nuevo y confirmará que GitHub y GitLab apuntan al mismo `HEAD`.
