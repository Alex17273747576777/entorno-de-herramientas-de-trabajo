# Pendientes Maestro · 2026-12-29

Contraste de todo lo pendiente con el estado **real hoy (disco/git/gh, 2026-12-29)**.
Ámbito de esta tarea: **solo este archivo nuevo**. No se modificaron originales en
`~/.antigem/uploads` ni ningún otro repo (ver §3 para el estado observado, sin tocar).

**Clasificación usada** (columna «Clasificación» de la tabla):

- `HECHO` — ya cerrado y verificado hoy; se lista para que no se reabra por leer una foto vieja.
- `COMPLETABLE AHORA` — ejecutable ya en este entorno, sin decisión nueva del dueño ni dispositivo/servicio externo. «Ahora» = no bloqueado; esta tarea solo crea este maestro, la ejecución es la siguiente acción indicada.
- `LIMITADO POR ENTORNO` — causa medida entre paréntesis en la fila (sin Kotlin aquí, sin dispositivo, espera de tercero, contenido irrecuperable del export…).
- `DECISIÓN DEL DUEÑO` — solo el dueño puede desbloquearlo (aportar un texto, aceptar un alcance, revocar una clave en su plataforma…).

## 0. Fuentes leídas y abreviaturas de origen

| Sigla | Fichero |
|---|---|
| HIPER | `docs/HIPER-LISTA-PENDIENTES-2026-12-25.md` (257 líneas) |
| P24 | `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` (148 líneas) |
| PC | `taller-informes/PENDIENTES-CONSOLIDADOS.md` (123 líneas, foto 2026-12-12/13) |
| CHK | `docs/CHECKPOINT-ACTUAL.md` (desfasado desde 2026-11-27, ver fila M69) |
| SEG | `docs/SEGUIMIENTO-Y-CIERRE-2026-12-29.md` (75 líneas) |
| LCH | `taller-informes/lotes-C-H-exactos-2026-12-29.md` (446 líneas) |
| VC | `taller-informes/verificacion-contexto-2026-12-29.md` (215 líneas) |
| VC17 | `taller-informes/verificacion-contexto-20261229-1741.md` (248 líneas) |

Verificaciones nuevas de hoy (evidencia en §1/§3): `git log/status/ls-remote` de este repo;
conteos reales de `registro_errores.csv` (16 filas × 10) y `MATRIZ-COBERTURA-12x9.csv`
(108 celdas: SI 28 · PARCIAL 11 · NO 7 · SD 62); `gh issue view` de Kototoro #1337–#1343
(los 7 OPEN) y de `normas-de-diseno` #1/#2 (CLOSED); estado git de
`~/projects/{guia-bandita,la-bandita-archivo,Yugen,whisper.cpp}`.

## 1. Estado git de este repo, verificado hoy

- HEAD antes de este maestro: `b37345001c619ca6ffd0967d59e6221445f81f17` (`main`, en `origin/main`).
- `ls-remote origin main` = `ls-remote gitlab main` = `b373450…` (GitHub y GitLab alineados; re-verificado tras el push de este archivo, §6).
- Commits clave citados en el encargo: `0a04fb4` (pasos 8/9/10 + fase final: Orden reconstruida, C/D corregidos, borrador H, 7 issues Kototoro #1337–#1343, aprobación del vocabulario registrada) y `b373450` (respaldo nube: verificaciones de contexto, clasificación, diagnóstico Kotlin, feed E/F, piloto F, pieza 06 unificada, lotes C–H exactos). Ambos ya están en GitHub **y** GitLab.
- Sucio **ajeno a esta tarea** (no tocado, no incluido en el commit de este maestro):
  ` M taller-informes/lote-h-informe-cierre-2026-12-29-BORRADOR.md` (+1 línea) y sin seguimiento
  `taller-informes/auditoria-issues-2026-12-29.md`, `taller-informes/correcciones-cimientos-2026-12-29.md`.

## 2. Tabla maestra por pendiente

| # | Pendiente | Origen (archivo:línea) | Estado hoy verificado | Clasificación | Acción siguiente exacta |
|---|---|---|---|---|---|
| M01 | Lote A · Reporte de Estado de Lotes (plazo 24-dic) | P24:40 | HECHO: `docs/REPORTE-ESTADO-LOTES-2026-12-29.md` existe (4.549 B); commit `f62f8cd` citado en SEG:39 | HECHO | Ninguna; usarlo como inventario previo de H (M13) |
| M02 | Lote B · 9 censos `censo_<app>.md` + `censos_resumen.csv` | P24:41 | HECHO estructura: los 9 + resumen existen en `taller-informes/censos-2026-12-29/` (commit `632c341`); Appteka 1.065 filas, Miyomi 191 API viva; Wotaku/EverythingMoe/AniPirate declarados 0 filas «sin cosecha» | HECHO | Ninguna para la estructura; la cosecha vacía va en M18 |
| M03 | Lote B · Descargas (verificación parcial) | SEG:48 | HECHO parcial 29-dic: suma `download_count` API: Kototoro 137.462, ShinKu 6.785, AniZen 366 (suelo, sin canales F-Droid/Izzy), Miyomi 0; commit `bbbfe24` | HECHO | Ninguna; no presentarlo como total (AniZen es suelo declarado) |
| M04 | Lote B · Verificaciones restantes: dispositivo y reproducción de reportes | P24:41; LCH:305-306; SEG:46 | Sin hacer: Kotlin retirado de este entorno (SEG:38) y sin dispositivo/emulador aquí | LIMITADO POR ENTORNO | Ejecutarlas en un entorno con Kotlin+dispositivo, o que el dueño renuncie expresamente a ellas; registrar la renuncia en H si aplica |
| M05 | Lote C · `registro_errores.csv/.md` 10 campos | P24:42; LCH:63-119 | Generado y ya corregido: 16 filas × 10 campos re-medido hoy (resuelto 8 · abierto 6 · documentado 2); en git desde `0a04fb4`; vocabulario aprobado por el dueño 17:33 (H borrador:11-14) | HECHO | Solo queda el alcance, M24 |
| M06 | Lote D · Matriz cobertura 12×9 | P24:43; LCH:123-185 | Generada y corregida: 108 celdas re-medido hoy (SI 28 · PARCIAL 11 · NO 7 · SD 62, `#N` ya no es valor); en git desde `0a04fb4` | HECHO | Solo queda rellenar SD, M19 |
| M07 | Lote E · Arquitectura feed híbrido v1.0 (plazo 24-dic noche) | P24:44; LCH:189-241,414-446 | HECHO con alcance corregido: `taller-informes/feed-arquitectura-E-2026-12-29.md` (460 líneas) existe; en git desde `b373450`; antes «no existía» (LCH:401) quedó superado | HECHO | Solo queda validación del dueño, M25 |
| M08 | Lote F · Piloto feed + `feed_antigem.xml` + SQLite (plazo 27-dic) | P24:45; LCH:245-313 | HECHO generado válido: XML OPML 11.471 outlines (11.467 hojas), SQLite 11.113 únicos `integrity_check=ok`, 3 excluidos por 404; en git desde `b373450`; revisión en `feed-piloto-F-revision-2026-12-29.md` | HECHO | Solo quedan validación (M25) y verificaciones (M04/M09) |
| M09 | Lote F · Feed consumible tipos A/B/C en las 4 apps destino | LCH:437-441; SEG:37 | No implementado: el piloto sirve como registro de índices deduplicado, no como feed de novedades consumible por ShinKu/AniZen/Yugen/Kototoro | LIMITADO POR ENTORNO | Implementar/proponer en los repos destino con sus builds; aquí solo quedan los issues rectores ya abiertos (LCH:442-445) |
| M10 | Lote G · Informe optimización ≥3 antes/después (plazo 29-dic) | P24:46; LCH:317-355; SEG:38 | Retirado por orden del dueño al retirar Kotlin; nada fabricado (correcto) | DECISIÓN DEL DUEÑO | Dejar constancia «retirado» en H (M13); solo si el dueño lo reabre, medir en un entorno con toolchain |
| M11 | Orden v2.1 oficial (formato de C/D/E/F vivía solo ahí) | P24:6,95-105; LCH:19-59 | La oficial sigue ausente; la reconstruida provisional existe (`docs/ORDEN-V2.1-RECONSTRUIDA-2026-12-29.md`, 116 líneas, en `0a04fb4`) y el vocabulario quedó aprobado y registrado (borrador H:11-14) | DECISIÓN DEL DUEÑO | El dueño aporta el texto oficial si aparece, o confirma por escrito la reconstrucción como definitiva; hasta entonces rige lo provisional |
| M12 | Lote H · Informe de cierre del ciclo (plazo 31-dic) | P24:47; LCH:359-391; SEG:39 | Borrador integrado de 617 líneas en disco (`lote-h-informe-cierre-…-BORRADOR.md`, en `0a04fb4`); plazo futuro, no vencido | COMPLETABLE AHORA | El 31-dic, cerrar el borrador con el estado final de A–G a esa fecha (validaciones M24/M25, constancia M10, SD restantes M19) y publicar |
| M13 | P1 · Clasificación 416 candidatos Appteka | P24:56; VC:111-117 | HECHO 416/416 en disco (inactivo 166, propio 124, revisar 115, sin acceso 6, personal 5); el «320/416 + 96» era la foto de la mañana del 24-dic | HECHO | Ninguna; no reabrir por el `mission_brief` congelado (VC:117) |
| M14 | P2 · Pieza 06 deduplicación (~4.200–4.600 car.) | P24:57; SEG:29 | Resuelta sin edición el 29-dic: los repetidos son etiquetas estructurales de atribución; las 3 variantes ya VERDE; premisa superada por `f090a42` | HECHO | Ninguna; no deduplicar (rompería la atribución) |
| M15 | Pieza 06 · Unificación desde todas las copias (decisión 29-dic) | HIPER:11-15; `pieza06-unificada-2026-12-29.md:73-110` | HECHO en local: trío canónico único 78.825 / 78.698 / 47.576 car. (re-medido hoy en `~/projects/guia-bandita/publicaciones/`), commit local `3076d77` | HECHO | Solo queda publicar ese repo, M16 |
| M16 | Pieza 06 · Push de `guia-bandita` a su remoto | HIPER:15 (canónica en casa); §3 de este maestro | Pendiente: `guia-bandita` está `ahead 18` de `origin/fork/14-brujula`, árbol limpio, sin push | COMPLETABLE AHORA | En `~/projects/guia-bandita`: `git push origin fork/14-brujula` (sin force) y verificar con `git ls-remote` |
| M17 | Pieza 06 · Borrados de copias en `la-bandita-archivo` | `pieza06-unificada…:83-105,123`; §3 | Las 4 rutas ya están borradas en disco (`git status`: 4 ` D` de `06-canserbero*`), coherente con «eliminar duplicados anteriores» (doc:3), pero **sin commitear** en ese repo | COMPLETABLE AHORA | En `~/projects/la-bandita-archivo`: commitear los 4 borrados y re-sellar según su protocolo (CORAZON), o restaurarlos con `git checkout --` si no eran intencionados |
| M18 | Cosecha real Wotaku / EverythingMoe / AniPirate (Lote B vacío declarado) | SEG:47; LCH:177-178; censos hoy 0 filas | Sigue sin cosecha: los 3 `censo_*.md` declaran «sin datos cosechados» | COMPLETABLE AHORA | Cosechar desde fuentes públicas (sitios/API) guardando fuente+fecha por fila, sin inventar; regenerar D (M19) después |
| M19 | Matriz D · 62 celdas `SD` sin evidencia (36 = M18; 12 dispersas; fila Accesibilidad 9/9 SD) | LCH:163-168,176-181; VC17:243-244 | Re-medido hoy: SD 62 de 108 | COMPLETABLE AHORA | Rellenar celda a celda con evidencia estática/API desde clones y censos (empezando por Accesibilidad y Entorno); o aceptación expresa de mantener SD |
| M20 | Publicaciones 13–120 (#44; la 13 iniciada, resto pendiente) | HIPER:18 | Sin evidencia de cierre: no constan las piezas 13–120 completas en las fuentes leídas | COMPLETABLE AHORA | Producirlas por tandas con el validador (`validar_publicacion` VERDE) como se hizo con la 06 (M15) |
| M21 | Pieza `05` Meta (enlaces `dispatchers.io`, listas atrasadas) | HIPER:19 | HECHO en la casa: 0 tokens de ese dominio en base y META, base VERDE 51.857 car. (medido 28-dic); META roja solo por mínimo C14 como todas las recortadas | HECHO | Ninguna |
| M22 | Piezas `08` terminar; `09`/`10` confirmar | HIPER:20-21 | HECHO en la casa: 08 = 51.094, 09 = 51.626, 10 = 51.393, las tres VERDE (medido 28-dic) | HECHO | Ninguna |
| M23 | Regenerar variantes META/PRIVADA de listas restantes | HIPER:22 | Pendiente en las listas no rehechas tras la migración de la casa | COMPLETABLE AHORA | Regenerar con la herramienta de variantes y revalidar PÚBLICA/PRIVADA ≥50.000 y META ≤48.000, pieza a pieza |
| M24 | Lote C · Alcance de las 16 filas (¿barrido exhaustivo?) | LCH:113-115; VC17:243-246 | Sin confirmar: las 16 filas cubren sobre todo errores de esta sesión | DECISIÓN DEL DUEÑO | Confirmar «16 bastan» o pedir barrido completo del workspace; según eso, ampliar el CSV o cerrar C |
| M25 | Lotes E/F · Validación del alcance corregido y de la interpretación del piloto (§5.3: feed de repos vs series seguidas) | LCH:232-238,301-309,414-446; SEG:37 | E generado (M07) y F válido como registro (M08), pero sin validación del dueño de que «feed de repos por índices» satisface el §5.3 original | DECISIÓN DEL DUEÑO | El dueño confirma o corrige: (a) arquitectura E tal cual, (b) interpretación F; con OPML/JSON de series si la quiere de series |
| M26 | Adaptar tonos (`B7`) | HIPER:23 | Sin ejecutar; criterio editorial sin definir en las fuentes | DECISIÓN DEL DUEÑO | El dueño fija el criterio de tono por plataforma; después se aplica con el validador |
| M27 | Mover 11 comentarios dentro de su carpeta en `publicaciones/` | HIPER:24 | Pendiente (movimiento de ficheros en la casa) | COMPLETABLE AHORA | Moverlos en `~/projects/guia-bandita/publicaciones/` y commitear el movimiento con el sello que corresponda |
| M28 | Restaurar/catalogar las 362–367 piezas viejas (#45) | HIPER:25 | Pendiente de catálogo | COMPLETABLE AHORA | Catalogarlas desde `la-bandita-archivo` (archivo preservado) en un índice con procedencia por pieza |
| M29 | Guía pública completa La Bandita 65k+ (#47) / H1 | HIPER:26,114,200; PC:82 | En curso: piezas 01–14 existen y la 06 quedó unificada (M15), pero la guía completa 65.000+ no consta cerrada como unidad | COMPLETABLE AHORA | Completarla por piezas con `validar_publicacion` VERDE y medir el total; publicar al cerrar (con M16) |
| M30 | Organización general de repos (#48) | HIPER:27 | Sin decidir en las fuentes | DECISIÓN DEL DUEÑO | El dueño decide la estructura destino; hay insumo en `docs/REORGANIZACION-REPOS-2026-12-27.md` (citado en HIPER:241) |
| M31 | Índice `01–120` (#49) | HIPER:28 | Pendiente como índice completo (depende de M20 para cerrar los huecos) | COMPLETABLE AHORA | Generarlo ahora desde lo existente y completarlo al cerrar M20 |
| M32 | Cierre anterior: 3 lecciones, pieza `01`, lote `01–70` — lista auténtica 15/18 | HIPER:29,219-223; CHK:243-247 | Bloqueado por la lista auténtica de 18 lecciones del dueño (15/18 sin resolver; no sustituir por la candidata de 17) | DECISIÓN DEL DUEÑO | El dueño entrega la lista auténtica de 18; solo entonces rehacer pieza 01 y lote 01–70 con `guarda_lote.py` |
| M33 | Fuente `la-bandita-archivo` como canónica en tres forjas | HIPER:31,241 | HECHO: casa en GitHub (446 commits reconstruidos) + GitLab + Codeberg tras respaldo; clon local presente (§3) | HECHO | Ninguna (salvo el commit de M17 en ese clon) |
| M34 | `red_bindings` C/Python: terminar y probar | HIPER:37 | HECHO 25-dic: `make -C taller-rust/red-bindings pruebas` en verde (6 Rust + demo C + demo Python) | HECHO | Ninguna; solo queda documentar memoria, M38 |
| M35 | Integración binarios Rust en `retomar.sh`/`portero-taller.py` (fase 5) | HIPER:39 | HECHO 27-dic: portero y validador usan binarios Rust con fallback; paridad byte a byte verificada | HECHO | Ninguna |
| M36 | Benchmarks comparativos completos Rust vs Python, todas las herramientas (fase 4) | HIPER:39 | Parcial: comparativo de 12 casos medido 28-dic (media geométrica 6,15×; HIPER:256) y 20 tandas en el plan del set; no hay benchmark individual para cada herramienta | COMPLETABLE AHORA | Ejecutar el resto de comparaciones por herramienta (mediana de 3, salidas idénticas) y registrarlas en `PLAN-MIGRACION-RUST.md` |
| M37 | Revisar trabajo interrumpido [A4]–[A13] (`TOOL-UNCLOSED-AT-TURN-END`): políticas Facebook, `clasificar_enlaces.rs`, copia en proot, lectura `Miyomi-original`, pet `whale_gen.py`/`pet_big.png` | HIPER:42,235 | Sin cierre explícito; re-comprobado hoy: `whale_gen.py` y `pet_big.png` **no existen** en este repo | COMPLETABLE AHORA | Auditar el estado actual en disco de cada resto (enlaces 01/05 inclusive) y declarar por ítem: hecho, rehacer o descartar |
| M38 | Documentar medición de memoria por petición (~1.150 B/petición) | HIPER:38 | No retomado | COMPLETABLE AHORA | Medir `red_bindings` por petición y escribir el documento con el comando exacto |
| M39 | Documentación técnica completa (diagramas, despliegue, panel de seguimiento, revisiones cada 2 semanas) | HIPER:40 | Parcial: hay README/CHANGELOG y docs de auditoría; sin panel ni revisiones programadas | COMPLETABLE AHORA | Escribir diagramas + panel (este maestro + SEG como base) y programar la revisión quincenal con la herramienta de automatizaciones |
| M40 | Regresión automatizada periódica (`orquestar` corrió una vez; sin cron) + verificar la trimestral | HIPER:67,103,142; P24:71 | La trimestral quedó creada (`aut_2939351…`, próxima 2027-01-01 09:00) pero nunca ha disparado; sin regresión periódica | COMPLETABLE AHORA | Listar automatizaciones y confirmar la trimestral; crear la de regresión periódica (p. ej. semanal) con `orquestar` |
| M41 | Aclarar «15/16/17»: ¿publicaciones o herramientas? | HIPER:41 | Nunca aclarado en las fuentes | DECISIÓN DEL DUEÑO | El dueño dice a qué se refería; después se asienta en el índice maestro |
| M42 | `normas-de-diseno` #1 (procedimiento auditar) y #2 (histórico censo): ¿cerrados cumplen criterio o reabrir? | HIPER:48 | Verificado hoy con `gh`: #1 y #2 están **CLOSED**; el #3 ya no existe (es el duplicado borrado) | DECISIÓN DEL DUEÑO | El dueño acepta el cierre o pide reabrir; para decidir, auditar #2 contra un histórico `censo/AAAA-MM-DD.json` real y #1 contra un uso real del script |
| M43 | Comentario adicional en `ShinKu#75`/`AniZen#113` por los 4 duplicados borrados sin constancia | HIPER:49,133 | Sin constancia de comentario previo al borrado | COMPLETABLE AHORA | Publicar un comentario retrospectivo en ambos hilos enlazando los borrados (acción menor, sin valor funcional) |
| M44 | ShinKu `C1/C2`: medir motor (#75, bloqueado por memoria sandbox) y SDK al 100 % | HIPER:51 | Bloqueado por memoria en el sandbox según [A14] | LIMITADO POR ENTORNO | Medirlo en un entorno con más memoria; aquí solo cabe análisis estático |
| M45 | `C6/C7`: `Miyomi#96` (modo claro ilegible, esperando a Mikio) y `Miyomi#97` (4 apps ausentes) | HIPER:53 | #96 en espera del mantenedor; sin respuesta en las fuentes | LIMITADO POR ENTORNO | Solo seguimiento: re-sondar ambos hilos con `gh` cuando haya respuesta; no implementar en repo ajeno sin respuesta |
| M46 | `C3/C4/C5/C8/C9` + `E1–E12` (residual ShinKu/Miyomi/AniZen: escaneos sobre clones, anti-patrones en originales, responder `ShinKu#68`, lecturas profundas, espejo por repo, etc.) | HIPER:52-56 | Sin ejecutar en bloque; clones y herramientas de escaneo sí existen localmente | COMPLETABLE AHORA | Ejecutar por tandas sobre los clones reales (`escanear_linaje` sobre código) y registrar cada resultado con `archivo:línea` |
| M47 | Comprobar actividad real de `kisara` y licencia `NOASSERTION` de `Miyomi` antes de nuevas propuestas | HIPER:57 | Sin comprobar en las fuentes | COMPLETABLE AHORA | Consultar ambos repos con la API (`gh repo view`) y anotar fecha/licencia; condicionar cualquier propuesta a ese chequeo |
| M48 | 7 tickets de propuestas en repos de terceros (el token fino daba 403) | HIPER:118; CHK:128 | Superado: con la cuenta conectada se publicaron decenas de issues (SEG:72, «60+»); hoy verificados los 7 de Kototoro #1337–#1343 OPEN (M49) | HECHO | Ninguna; no reintentar el alta con la credencial fina antigua |
| M49 | Issues Kototoro #1337–#1343 (7 títulos aprobados si descriptivos) | VC17:90-95,237-246 | HECHO: los 7 re-verificados hoy con `gh` — #1337 OPDS (siempre separado), #1338, #1339, #1340, #1341, #1342, #1343, todos OPEN; registro en `kototoro-issues-publicados-2026-12-29.md`, en `0a04fb4` | HECHO | Ninguna; seguimiento normal en los hilos |
| M50 | Re-prueba física en Tecno Spark 20 Pro+ (`ShinKu#46`, revisión límite 2026-12-09) y seguimiento #43/#44/#48/#49 | HIPER:119; CHK:134 | Sin dispositivo físico en este entorno; la aclaración ya se publicó en los hilos (CHK:53) | LIMITADO POR ENTORNO | El dueño (con el teléfono) re-prueba y comenta el resultado en cada hilo |
| M51 | Auditar AniZen, orion-catalogo-audit, Orion-Data, ruta, extensiones, edit, Project Nox (G3) + revisar cada issue abierto (G4) + probar cada herramienta con cada issue (G5) | HIPER:192-197; PC:72-76 | Parcial con auditorías 20–23-dic; G4/G5 sin cerrar en bloque | COMPLETABLE AHORA | Por tandas: inventario de issues abiertos con `gh`, selección pequeño→grande (G6), y prueba herramienta×issue con salida registrada |
| M52 | G7: adaptar propuestas a ShinKu y AniZen «probadas en vivo» | HIPER:196; PC:76 | Las propuestas estáticas existen (issues ya abiertos); la prueba en vivo exige builds/dispositivos | LIMITADO POR ENTORNO | Probar los parches en las apps reales en un entorno con toolchain+dispositivo; aquí dejar el análisis estático con `archivo:línea` |
| M53 | Fase posterior (orden 28-dic): responder cada comentario en todos los repos en su idioma, análisis tipo CodeQL/ESLint/Sonar, equilibrar forks (nomenclatura, locks, CI, logs, CLI) | HIPER:257 | Registrada pero no ejecutada por orden («no hasta acabar esta lista»); contiene un conflicto explícito kebab/camelCase vs snake_case de Rust/Python | DECISIÓN DEL DUEÑO | El dueño secuencia la fase y resuelve antes el conflicto de nomenclatura y la vía SonarQube (exige instancia propia, M54) |
| M54 | SonarQube (subparte de M53: sin instancia propia no hay cobertura) | HIPER:257 | No desplegado en este entorno | LIMITADO POR ENTORNO | Desplegar instancia propia o declarar equivalentes por ecosistema (clippy/ruff/shellcheck/ktlint) antes de prometer cobertura |
| M55 | Flutter nativo en Termux (ABI glibc vs Bionic) | HIPER:63,113,171-174; P24:77 | Sigue bloqueado en nativo y reportado (`antigem#365`, previo `#305`, sin respuesta); vía proot operativa y verificada el 25-dic (`flutter doctor -v` OK salvo «sin dispositivos») | LIMITADO POR ENTORNO | Esperar arreglo upstream en nativo; usar proot para lo demás, re-verificando `flutter doctor` si se necesita hoy |
| M56 | `ojo_indices` contra el wiki real `edit/docs/misc.md` | HIPER:65 | Ejecutable hoy: el fichero ya existe en `~/projects/fmhy-edit/docs/misc.md` (verificado hoy); antes solo se probó con wiki sintético | COMPLETABLE AHORA | Correr `ojo_indices` contra esa ruta real y guardar el informe con fecha |
| M57 | CVE/advisories (NVD/GitHub Advisory DB) + métricas FP/FN + distinguir falsos positivos propios en `secretos` (10) y `vulnerabilidades` (3 altos) | HIPER:68 | Sin conectar en las fuentes; los FP propios están contados pero no separados en la herramienta | COMPLETABLE AHORA | Conectar la GitHub Advisory Database por API pública (sin clave privada) y fijar la línea base FP/FN con los fixtures actuales, declarando los 10+3 propios como conocidos |
| M58 | `manifiesto` con paquete PNG (FFmpeg 9.1 ya instalado) y aplicar `anotar_emojis --revisar` a los índices | HIPER:70 | Parcial: FFmpeg sí; paquete PNG y la aplicación automática constan «no mencionados/no aplicados» | COMPLETABLE AHORA | Verificar/instalar el paquete PNG en el manifiesto y correr `--revisar` sobre los índices reales |
| M59 | Coordinar/limpiar `whisper.cpp`: modelos `base`/`small`, WAV, `transcripcion*.txt`, vídeo original | HIPER:76-79,102 | Verificado hoy (§3): modelos en `models/` (base 147.951.465 B, small 487.601.967 B), logs sin seguimiento, transcripciones en `$TMPDIR`, `FB_VID_20261220_102035.mp4` intacto en `/sdcard/Movies/Facebook/` | DECISIÓN DEL DUEÑO | El dueño decide destino (conservar/mover fuera de `~/projects`/borrar) de modelos (635 MB) y logs; la transcripción en sí está hecha |
| M60 | `~/projects/migracion-issues/*.json` solo en disco local (5 JSON: kisara ×2, ShinKu, Kototoro, AniZen) | HIPER:79,225 | Verificado hoy: existen los 5 en disco; sin constancia de copia al remoto (no están en este repo) | COMPLETABLE AHORA | Tras escanearlos (0 secretos), versionar una copia en este repo (p. ej. `taller-informes/migracion-issues/`) o en el repo destino que decida el dueño |
| M61 | ¿`PLAN-SINCRONIZAR-RETOMAR-2026-12-18.md` quedó commiteado/limpio? | HIPER:83 | HECHO: el fichero existe versionado (`git log`: `2212fa3`, `4713667`, `19b3cd4`) | HECHO | Ninguna |
| M62 | Destino de `lib/*.py` (arnés antiguo) y los 94 Python de `metricas`; meta «100 % Rust» | HIPER:84 | El set principal ya es 0 SIN PAR (M63), pero `lib/` y copias vendoreadas siguen en disco | DECISIÓN DEL DUEÑO | El dueño decide: conservar `lib/` como arnés declarado o archivarla; no borrar sin esa decisión |
| M63 | Set de herramientas fases 0–4 (inventario, paridad Python↔Rust, 0 SIN PAR) | HIPER:242-256 | HECHO 28-dic: fases 0–4 cerradas, inventario 122–126 filas con 0 SIN PAR, arnés de paridad 16/16, CI como puerta | HECHO | Solo quedan los benchmarks individuales (M36) y las copias históricas (M62) |
| M64 | `armeria/herramientas/ojo.py` (373 líneas): ¿crear su par `ojo.rs`? | HIPER:116 | La copia existe hoy en `armeria/`; el `ojo` principal del set ya tiene paridad corregida (HIPER:256), así que es una copia histórica sin cotejar | DECISIÓN DEL DUEÑO | Cotejarla contra el `ojo` del set y archivarla como histórica, o crear el par específico en `armeria/` si se quiere viva |
| M65 | Escanear los 7 repos externos (vulnerabilidades + `escanear_linaje`) y auditoría humana/métricas Android | HIPER:85 | Sin ejecutar el escaneo completo en bloque sobre clones reales | COMPLETABLE AHORA | Correr ambos escáneres sobre los 7 clones y publicar el informe con conteos; las métricas de apps reales quedan «no medidas» declaradas |
| M66 | Lenguaje natural «GitSearchAI» / proyectos «Courier» | HIPER:86,136 | Sin modelo/API ni repo concreto; no verificado en red | DECISIÓN DEL DUEÑO | El dueño aporta repo/modelo concreto o se archiva como idea; no implementar sobre una cita sin verificar |
| M67 | CI real: job Rust en `pruebas.yml`, `taller-cargo --locked`, release `v0.3.0`, `guard-tests`, métricas/regresión frescas | HIPER:64,66,80-82 | HECHO: run `52092124712` success en ambos jobs (27-dic); release `v0.3.0` con tarball+SHA256; `guard-tests` 9 passed; METRICAS/REGRESION refrescados 27-dic con 0 regresiones | HECHO | Ninguna |
| M68 | Espejos F3/F4: proponer correcciones al original, `plano.py` contra clones, restaurar sistema de espejos + workflow diario | HIPER:187-189; P24:80-81 | HECHO 27-dic: `espejo.py` (12/12), `plano.py` (11/11), `vigia_issues.py` (4/4) reconstruidos y desplegados; workflow `espejo-diario.yml` creado (token solo vía entorno CI) | HECHO | Ninguna; el destino «original» quedó resuelto en `espacio-trabajo/espejos/` |
| M69 | `docs/CHECKPOINT-ACTUAL.md` desfasado desde 2026-11-27 | P24:85 | Sigue desfasado: su última actualización es 2026-11-27 | COMPLETABLE AHORA | Añadirle una actualización 2026-12-29 que apunte a SEG + este maestro, o sustituirlo por puntero |
| M70 | README «Lo que viene»: `bin/medir-repo`, `bin/traer-piezas`, `bin/comparar-piezas` no existen | P24:86 | Declarado a propósito en el propio README; siguen sin existir como binarios con ese nombre | DECISIÓN DEL DUEÑO | Implementarlos o retirar la promesa del README; no dejarlo en suspenso |
| M71 | `B7/B9/J2` imposibles declarados (ruff sin wheel Android, platform-tools x86_64, push https Termux) | P24:87; PC:25,27,99 | Causa medida entonces; nota: hoy `ruff` sí está presente y fija versión en CI (HIPER:66), así que B7 merece solo re-medición barata, no reapertura | LIMITADO POR ENTORNO | No reabrir sin evidencia nueva; como mucho, re-medir B7 en `make prueba` y anotar el resultado |
| M72 | Registrar nombre Marea en Linear/Drive/Dropbox y acta (I1); bitácora `ronda2` de 0 bytes | HIPER:55-56,208; P24:84; SEG:4-5 | Sin cuentas de esos servicios aquí; existe tracker local versionado en su lugar; la bitácora sigue en disco (verificado hoy) | LIMITADO POR ENTORNO | Mantener el tracker local (SEG) y decidir aparte el destino de la bitácora de 0 bytes (rellenar o borrar) |
| M73 | Yugen fases 1+2: restauración git desde `Project-DeepSync/Yugen` | HIPER:110,117; P24:58 | HECHO parcial: el clon ya tiene `.git` con commit baseline local `e3f608e` (parches fase 1+2 aplicados, 57 ficheros), árbol limpio; antes «sin `.git`» (P24:58) quedó superado | HECHO | Solo quedan build/hardening/fork, M74 |
| M74 | Yugen: build verificado, subida a fork, cablear fase 2 (Y1) y corregir Y2–Y7, tests Y5/Y6 | P24:58,115-126; HIPER:110 | Pendiente: `signInWithToken` presente en el código (re-verificado hoy en 2 `.kt`), pero el propio commit declara «build no verificado» y «sin remote» (§3) | LIMITADO POR ENTORNO | Compilar/probar en un entorno con Kotlin (retirado de este por orden del dueño, SEG:38) y crear el fork/remoto; sin `git init` adicional |
| M75 | P3/P4 · Mega-censo: discrepancia 404 (`cranci1/Sora`, `kodjodevf/mangayomi` vs `kodjodevf/mihon`) | P24:59; LCH:292-293 | Mitigado: el piloto F excluyó los 3 por 404 verificado el 29-dic; el re-sondeo puntual sigue siendo barato | COMPLETABLE AHORA | Re-sondar los 3 repos y asentar cuál 404 estaba mal citado; sin efecto sobre F (ya excluidos) |
| M76 | P5 · MusicBrainz monitor endurecido: re-verificar en la próxima pasada | P24:60 | Hecho según resumen, sin re-verificación posterior registrada | COMPLETABLE AHORA | Correr una pasada del monitor y anotar sano/alerta con fecha |
| M77 | P6 · Clave OpenRouter filtrada en un chat anterior: revocar | P24:61; HIPER:112; SEG:28,59-66 | **CERRADA por decisión del dueño (31-dic-2026): NO se revoca; deja de figurar como pendiente.** (Histórico 29-dic: diferida «primero terminar las demás sesiones» con procedimiento en SEG:59-66, hoy solo referencia.) | DECISIÓN DEL DUEÑO | Ninguna vigente; no volver a listar como pendiente ni insistir en revocarla |
| M78 | Resto de credenciales expuestas en chats/mensajes: revocar y rotar en cada plataforma | P24:137-147; HIPER:211-213 | 0 claves largas en disco (solo prefijos, P24:61); lo expuesto en chats se trata como comprometido hasta rotar | DECISIÓN DEL DUEÑO | El dueño rota cada credencial en su plataforma y reemite solo en el almacén local fuera del repo (0600); el agente nunca recibe valores |
| M79 | Verificar que la llave no se imprime/copia/pega y permisos 700/600; token con escritura sin imprimir valores | HIPER:211-212; PC:98 | Sin re-verificación registrada hoy (los almacenes existen según HIPER:169) | COMPLETABLE AHORA | Comprobar solo metadatos con `stat` (permisos 600/700) y rutas, sin leer ni imprimir ningún valor |
| M80 | Claves en `docs/CLAVES-IDENTIFICADAS-2026-12-23.md`: 0 largas en disco | HIPER:112; P24:61 | HECHO como comprobación de disco; la revocación es M77/M78 | HECHO | Ninguna en disco; no usar nunca la clave filtrada |
| M81 | Pieza 06 y transcripción `small`: verificación escuchando el audio / subtítulo oficial | HIPER:138-145 | No verificada por escucha humana ni contra subtítulo oficial en las fuentes | LIMITADO POR ENTORNO | Solo la puede cerrar una escucha humana del dueño o un subtítulo oficial; el texto queda «leído de Genius sin reproducirlo» como está declarado |
| M82 | Validación en vivo de operaciones destructivas (`duplicados --borrar`, `permisos --corregir`, `texto --aplicar`, `indice --insertar`, pushes en vivo) | HIPER:144 | Validadas con unitarias/mocks, no en vivo sobre repos reales (salvo lecturas y traslados de issues) | DECISIÓN DEL DUEÑO | Autorizar la primera corrida en vivo sobre un clon desechable, con revisión previa del plan, antes de tocar repos reales |
| M83 | Contenido de las 49 «Salida truncada» + última respuesta perdida por límite del proveedor (export VC) | VC:102-107,186-187 | Irrecuperable desde el export; declarado, no inventado | LIMITADO POR ENTORNO | Ninguna reconstrucción posible desde ese fichero; solo constancia (ya está en VC §5) |
| M84 | ID de sesión `ses_d4270a4d0ffe…` sin forma completa | VC:188; VC17:153-155 | Sin cabecera completa en los exports revisados | LIMITADO POR ENTORNO | Solo recuperable desde la sesión original o un registro externo; no adivinar el sufijo |
| M85 | Kotlin: «retirado» (alcance) vs binarios presentes con warning de librería nativa | VC:123-141,190 | Hoy `d8` funciona y `kotlinc` imprime versión con warning (jansi/glibc) y cuelgue observado; «retirado» fue decisión de alcance del 29-dic | DECISIÓN DEL DUEÑO | El dueño aclara si «retirado» era solo no-usar/descubrimiento aquí o desinstalar; si es lo segundo, desinstalar y re-verificar |
| M86 | Foto vigente de publicaciones: «46/47 VERDE» (export) vs «49/51» (`publicaciones-ultimo.txt`) vs pieza 06 ya >50.000 | VC:143-151,191 | Las tres fotos son de fechas distintas; ninguna es la medición de hoy | COMPLETABLE AHORA | Re-correr la medición de publicación completa y fijar la foto 2026-12-29 con conteo y denominador explícitos |
| M87 | Appteka: cerrar censo en 9 dimensiones y conciliar cifras (1.065 vs 1.093 filas / 851 repos del Plan Q1) | HIPER:109; P24:69-70 | El censo generado hoy tiene 1.065 filas (M02); la cifra del Plan no está conciliada contra ese fichero | COMPLETABLE AHORA | Re-contar desde `censo_appteka.md`/`appteka-oss-filtrado-2026-12-29.md` y asentar la cifra única con su fuente |
| M88 | Versiones resueltas sin reabrir (SDK/JDK/ruff 0 hallazgos, `aspell`/`ffmpeg`, `comparar` remoto, deduplicaciones `lib.rs`/`recorrer`, ficheros paralelos, carrera de temporales, bugs `http://`/TLD C22, meta ≥55 herramientas, traslado `kisara` y duplicados, transcripciones `base`/`small`, automatización trimestral creada) | HIPER:92-103 | HECHO con evidencia en las fuentes citadas | HECHO | Ninguna; se listan para no reabrirlos como pendientes |
| M89 | Kit-base `E4` (`Movimiento.kt` con `package ui`) | HIPER:184; PC:55 | HECHO y empujado (`3219b846`) | HECHO | Ninguna |
| M90 | Misión «Verificar al 100 % el contexto» (acta de cierre) | SEG:7-20 | HECHO y cerrada 29-dic, 5/5, aceptada por el dueño en su alcance estructural (no línea-por-línea) | HECHO | Ninguna |
| M91 | Q1-2027 (`#88` perfil MVP 12-ene, `#89` filtros 19-ene, `#96` interoperable, P1 `#90/#94/#95/#97`) | P24:65-67; SEG:54 (`ShinKu#88` ya existe) | Programado a futuro; los hilos rectores existen en ShinKu/AniZen/Kototoro/Yugen (LCH:442-445) | DECISIÓN DEL DUEÑO | Al cerrar A–H (M12), el dueño confirma orden y fechas Q1; no adelantar a esta lista |
| M92 | Preguntas abiertas de la Orden §12 (borrador Appteka previo, fuentes del piloto, OPML de series, dispositivos) | P24:97-100; SEG:33-39 | Parcialmente respondidas el 29-dic (fuentes amplias autorizadas, LCH:47); quedan dispositivo y OPML de series como insumos no entregados | DECISIÓN DEL DUEÑO | El dueño responde solo lo que falta (dispositivos y, si quiere feed de series, el OPML anonimizado); el resto ya no bloquea |
| M93 | `scripts` fuera del repo en riesgo (P7): `clasificar_candidatos.py` en `$TMPDIR` y scripts de sincronización históricos | HIPER:115; VC:179 | El script existe hoy en `$TMPDIR` (4.354 B, 23-dic) pero **no** como fichero en este repo (buscado hoy: 0 rutas versionadas con ese nombre) | COMPLETABLE AHORA | Copiarlo a este repo con cabecera de procedencia y fecha, escanearlo (0 secretos) y commitearlo; idem para cualquier script de sync que aún viva solo en `$TMPDIR` |
| M94 | Mascota Marea (`F1/F2`): ajuste final y registro en servicios externos | HIPER:56 | Sin constancia de cierre en las fuentes; los servicios externos no están conectados aquí | LIMITADO POR ENTORNO | Ajuste local con la herramienta de mascotas cuando se pida; el registro externo espera cuentas conectadas |
| M95 | Índice maestro `_informes/00-INDICE.md`, rastro CORAZON/acta/resello por cierre, verificación ×3, compartir con honestidad (Bloque I) | HIPER:203-208; PC:88-92 | Son reglas adoptadas y aplicadas por cierre en la casa (resellos `lote-2026-12-…`); el índice citado en PC A2 es de otra ruta (`_informes/`) | COMPLETABLE AHORA | Mantener la regla por cierre (este maestro es la aplicación en este repo) y reconciliar la ruta del índice citado con el real de la casa |
| M96 | «AURA 02/05», «6 hilos», «17 hilos»; sesión e identidad entre exports | HIPER:126-127; P24:79 | Hueco declarado sin contexto en todas las fuentes; no mapeado a ningún pendiente concreto | DECISIÓN DEL DUEÑO | El dueño aporta una palabra/contexto para reencontrarlos o se dejan como hueco histórico cerrado |
| M97 | Precisión de métricas/versiones citadas solo en texto de digest (velocidades, conteos de tests, hash de `verificar_enlaces.rs`) | HIPER:129-143 | No re-comprobables desde el texto; las cifras vivas ya se re-midieron hoy donde importaban (C/D, pieza 06, issues) | LIMITADO POR ENTORNO | No usar esas cifras como verdad vigente; re-medir lo que se necesite (como en M36/M86) antes de citarlo |
| M98 | Publicaciones de Facebook: revisar políticas y enlaces de `01` y `05` | HIPER:235 | La 05 quedó corregida en la casa (M21); la revisión de políticas como tal no consta cerrada | COMPLETABLE AHORA | Revisar ambos enlaces contra la política vigente y anotar el resultado por pieza (junto a M37) |

## 3. Estado git de `~/projects` (observado hoy, sin tocar nada)

| Repo (`~/projects/…`) | Rama / HEAD | Remotos | Estado |
|---|---|---|---|
| `guia-bandita` | `fork/14-brujula` @ `3076d77` (pieza 06 unificada) | `origin` GitHub ✓ | **Ahead 18** de `origin/fork/14-brujula`, árbol limpio → pendiente el push (M16) |
| `la-bandita-archivo` | `main` @ `7a45a0373` | `github` + `gitlab` + `codeberg` ✓ | **4 ficheros borrados sin commitear** (`D guia-bandita/publicaciones/06-canserbero{,-PRIVADA,-META}.md` y `D guia-bandita/ramas/fork-14-brujula-local/06-canserbero.md`) → M17. El directorio y el repo **no** están borrados |
| `Yugen` | `master` @ `e3f608e` (baseline local, parches fase 1+2) | **ninguno** | **Sin remoto**, árbol limpio, `.git` presente (ya no es el «sin `.git`» de P24:58) → M73/M74 |
| `whisper.cpp` | `master` @ `c331e9c` (= `origin/master`) | `origin` upstream ✓ | Limpio salvo **2 logs sin seguimiento**: `build.log` (7.371 B) y `build-config.log` (2.908 B); modelos `ggml-base.bin`/`ggml-small.bin` en disco (M59) |
| Otros presentes | `AniZen`, `ShinKu`, `Kototoro`, `hyoukan`, `Yakuyomi`, `fmhy-edit`, `audit`, `migracion-issues`, `neiro`, `respaldos` | — | Solo se constata presencia; su estado interno no era objeto de esta tarea (M46/M51/M60 los usan) |

Nota sobre «borrados» en `la-bandita-archivo`: son los borrados deliberados de las copias
duplicadas de la pieza 06 tras verificar el trío unificado (doc de unificación:83-105),
todavía sin commitear en ese repo. No es una pérdida: el contenido vive en el trío de
`guia-bandita` (M15) y en el HEAD de la casa.

## 4. Totales por clasificación

Sobre las 98 filas de la tabla (M01–M98):

| Clasificación | Filas |
|---|---:|
| HECHO (ya cerrado y verificado hoy) | 26 |
| COMPLETABLE AHORA | 34 |
| LIMITADO POR ENTORNO | 16 |
| DECISIÓN DEL DUEÑO | 22 |
| **Total** | **98** |

Totales solo de lo **aún abierto** (72 filas): completables ahora 34 ·
limitados por entorno 16 · decisión del dueño 22.

## 5. Completables prioritarios (lista corta)

En este orden (rápidos y con desbloqueo directo primero):

1. **M16** — Push de `guia-bandita` (`ahead 18`, sin force): publica la pieza 06 unificada.
2. **M17** — Commitear en `la-bandita-archivo` los 4 borrados de la 06 + re-sello, o restaurarlos si no eran intencionados.
3. **M27 + M23** — Mover los 11 comentarios y regenerar variantes META/PRIVADA restantes (cierre mecánico de la casa).
4. **M18 → M19** — Cosecha Wotaku/EverythingMoe/AniPirate y, con ella, rellenar las 62 celdas `SD` de la matriz D.
5. **M86 + M56** — Foto vigente de publicaciones (re-medición completa) y `ojo_indices` contra el wiki real de FMHY.
6. **M93 + M60** — Versionar `clasificar_candidatos.py` (hoy solo en `$TMPDIR`) y los 5 JSON de `migracion-issues` (hoy solo en disco), tras escanearlos.
7. **M69** — Actualizar `CHECKPOINT-ACTUAL.md` con corte 2026-12-29 (apunta a este maestro).
8. **M40 + M39** — Confirmar/crear automatizaciones (regresión periódica + trimestral) y asentar el panel de seguimiento sobre SEG + este maestro.
9. **M47 + M75 + M76** — Chequeos baratos por API: actividad de `kisara`, licencia de Miyomi, re-sondeo de los 3 `404`, pasada MusicBrainz.
10. **M12** — Cerrar el Lote H el 31-dic con el estado final (los insumos ya están; ver M04/M10/M19/M24/M25).

## 6. Cierre nube de este maestro

- Escaneo de secretos sobre este fichero antes de commitear: patrones de token/clave
  (tipos de credencial conocidos, sin escribir ningún valor) = **0 coincidencias**.
- Commit único y exclusivo de este archivo (sin tocar el sucio ajeno de §1) y push
  **sin force** a `origin` (GitHub) y `gitlab` (GitLab, credencial vía el helper
  configurado; ningún token en URLs ni en texto).
- Verificación tras el push: `git ls-remote origin main` = `git ls-remote gitlab main`
  = `HEAD` local. El valor concreto y la salida completa quedan en el informe de la
  sesión que creó este fichero (no se incrusta en el documento para no crear un
  segundo commit en cadena).

— Fin del maestro 2026-12-29. Próxima actualización: al cerrar el Lote H (31-dic) o
al resolver cualquiera de los `COMPLETABLE AHORA` prioritarios de §5.
