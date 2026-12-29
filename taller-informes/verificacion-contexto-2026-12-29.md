# Verificación 100 % mecánica del contexto anterior — informe 2026-12-29

> Solo lectura sobre el original. El original **no** se modificó.
> Archivo verificado: `/data/user/0/ai.antialp/files/home/.antigem/uploads/7b2b8a534e194615/Verificaci_n_del_contexto_anterior_20261229_160749.md`
> Proyecto: `/data/user/0/ai.antialp/files/home/projects/entorno-de-herramientas-de-trabajo`
> Script reproducible (en `$TMPDIR`, no en el repo): `/data/user/0/ai.antialp/files/usr/tmp/verificar_contexto_34010.py`
> Salida del script: `/data/user/0/ai.antialp/files/usr/tmp/verificacion_34010_resultado.json` y `..._resumen.txt`

## 0. Cobertura exacta

| Medición | Valor |
|---|---|
| Líneas escaneadas | **34.010 / 34.010 (100 % mecánico)** |
| Bytes | 2.451.403 |
| Caracteres (texto decodificado UTF-8) | 2.434.012 |
| SHA-256 | `2791b7605ef16d207202cab82689d52dcd68f65b461f78b54a975a9c1337f2cd` |
| Turnos `### 👤 User` / `### 🤖 Assistant` | 63 / 61 = **124 turnos** |
| Bloques `<details>` de herramientas | 441 líneas de apertura `<details><summary>🔧 <b>` |
| `<antigem-expansion>` apertura / cierre | 67 / 66 (**desbalance +1**) |
| `jarvis_events` / `<task_reply>` | 104 / 92 |
| «Salida truncada» | **49 líneas** (lista en §5) |

Comandos base ejecutados:

```sh
wc -l -c Verificaci_n_del_contexto_anterior_20261229_160749.md   # 34010 2451403
sha256sum Verificaci_n_del_contexto_anterior_20261229_160749.md # 2791b760…
python3 /data/user/0/ai.antialp/files/usr/tmp/verificar_contexto_34010.py
```

> El script tardó en corregirse un error propio (`ctx_hits() got multiple values for argument 'maxn'`, primera corrida); corregido y re-ejecutado con éxito. No afectó al original.

## 1. Mapa estructural: exports anidados, rangos y duplicados

### 1.1 Cabeceras de export encontradas (3 únicas)

| Nivel | Líneas en este archivo | Título | Exported on | Conversation ID |
|---|---|---|---|---|
| 0 — exterior | L1–L34010 | `# Verificación del contexto anterior` (L1) | 2026-12-29 16:07:49 (L3) | `ses_d3e8459bcffebww5bVotOI6Y0D` (L4) |
| 1 — anidado en lecturas del Assistant | cabecera L1033–L1036, dentro de turnos L1040+ | `# Hola` | 2026-12-29 07:06:28 (L1035) | `ses_d40e0c8ceffe3oqDCbmEPFFUVT` (L1036) |
| 2 — anidado dentro del anterior | cabecera L1584–L1587 | `# Verificar contexto del chat anterior` | 2026-12-28 17:10:16 (L1586) | `ses_d4243b5a4ffezBuGLKM552xs7O` (L1587) |

Las cabeceras anidadas **no** son conversaciones separadas a nivel de archivo: aparecen dentro de bloques `<details>` de lecturas (`read` con «Salida truncada», p. ej. L1028–L1039 y L1579–L1590) y de contenido citado en turnos posteriores. Por eso el mismo texto reaparece varias veces (§1.3).

Adjuntos declarados dentro del propio export: `Hola_20261229_070628.md` (L11) y, en el nivel 2, `Verificaci_n_contexto_chat_anterior_20261228_130218.md` (L1594), más fotos en L30463–L30464, L30930, L31133–L31134.

Archivos originales en disco (verificados, sin tocar):

```text
9107 líneas, 639624 bytes  uploads/d8d7905c6cfb4c4a/Hola_20261229_070628.md
4315 líneas, 713534 bytes  uploads/b98982230ae942ea/Verificaci_n_contexto_chat_anterior_20261228_130218.md
12385 líneas              uploads/df99a80fbed441a1/Verificar_contexto_del_chat_anterior_20261228_171016.md
```

Esto explica «9107 líneas del export anterior vs 34010 de este»: son **dos archivos distintos** (el anterior Hola y este Verificación), no dos mediciones del mismo.

### 1.2 Rangos de turnos (resumen; el JSON del script trae los 124)

- L8–202 User (195 l., incluye guía Jarvis inyectada) → L203–1039 Assistant (837 l., primer intento de verificación que lee el Hola por trozos).
- L1040–1379 User anidado → L1380–1590 Assistant anidado → L1591–1899 User (adjunta el export del 28-dic 13:02).
- L1900–1911 User corto → L1912–2095 Assistant (preguntas pendientes L2085–L2092).
- L2096–4396 User (2301 l., diagnóstico en «/workspace /home/user vacío» con kotlinc/d8 ausentes, L2114–L2123) → L4397–5249 varios turnos cortos de misión/eventos.
- L5250–8740 Assistant (3491 l.) → L8741–8826 User con `jarvis_events`.
- De L8827 a L34002 se repite el patrón User ≈29–42 l. (casi siempre `mission_brief`, ver §1.3) seguido de Assistant de trabajo (issues ShinKu/AniZen/Yugen, lotes, inventario Miyomi…).

### 1.3 Duplicados

- **1.230 grupos** de líneas duplicadas exactas (normalizadas, ≥80 caracteres).
- Causa principal: el `mission_brief` de Jarvis se repite en cada mensaje. Ejemplos: línea de la misión «Verificar al 100 % … 9107 líneas» **×58** (primera en L4440, L4442, L4449…), pasos de la misión ×42/×38 (L21666, L21668–L21669…), `persona:` ×32 (L176…), instrucción de idioma ×32 (L177…).
- Causa secundaria: anidamiento/cita. El mismo párrafo de auditoría («But there's a discrepancy: the file name says Hola_…») aparece en L598 y L4053.
- **Consecuencia práctica:** cualquier conteo por `grep -c` sin descontar duplicados infla hechos «congelados» de la misión (p. ej. «96 pendientes», §6.2) y debe leerse con su fecha de snapshot.

## 2. Fechas

- **Inválidas de calendario: 0.** Toda fecha `AAAA-MM-DD` con hora opcional parsea como fecha real.
- **Futuras respecto al corte del export (2026-12-29 16:07:49): 0.**
- Días más frecuentes: 2026-12-29 (717 menciones), 2026-12-28 (621), 2026-12-24 (143), 2026-12-23 (60), 2026-12-22 (54).
- Consistencia semana: 2026-12-28 fue **lunes** (verificado por calendario) → «lun 28 dic 2026, 13:40» (citado en L596) es correcto; que el export anidado sea de las 17:10 del mismo día no contradice la hora viva 13:40.
- Inconsistencia semántica declarada en el propio archivo: pieza/documento «14 de diciembre de 2026» con secciones medidas el «20-dic»/«22-dic» (L594, repetido L4049) — es un documento acumulativo, pero el lector sin esa nota ve una regresión temporal.

## 3. URLs

- Menciones `http(s)://…`: **794**.
- Pseudo-URLs y enlaces rotos evidentes (sin contar falsos positivos de código, p. ej. imports `java.io` o paquetes que el detector simple marca):
  - Tabla META de la pieza 06 **sin esquema** en L2853–L2857, L2861, L2866 (`Allmusic/artist/mn0003125347`, `Discogs/artist/3339525`, `Open/artist/…`, `Deezer/artist/…`, `Imdb/name/…`, `Rateyourmusic/artist/…`, `Wikidata/wiki/…`), repetida en L9599–L9617. El propio archivo lo diagnostica en L591/L4046/L8908/L9398.
  - Las mismas referencias **correctas** con esquema están en L2603–L2617 (`https://www.allmusic.com/artist/mn0003125347`, etc.) — es decir, coexisten versión rota y versión buena de la misma tabla en el export.
  - Celdas HTML truncadas a fin de línea (candidatas evidentes): **L2226, L9554, L9568, L19907, L20023, L22004** — p. ej. L2226 termina en `<a href="https://github.com/` sin cerrar.
  - La afirmación interna «134 URLs without scheme» (L8908, L9719) **no** la reproduce este barrido como cifra cerrada: depende de excluir código/paquetes. Queda como magnitud plausible, no verificada al número.

## 4. IDs `ses_` truncados

- Menciones totales: **333**. Longitud 30 (completa, `ses_`+26): 234. Longitud 31: 6. Cortas/<30: **93** (incluye falsos positivos).
- Truncados reales en prosa/misión:
  - `ses_d40e0c8ce` (13) — L5069, L14493, L18366, L19376, L19820, L20759… (la misión cortó el ID a media frase).
  - `ses_d40e0c8ceffe3oq` (19) — L18419, L19911.
  - `ses_d4243b5a4ffez` (17) — L18420, L19911.
  - `ses_d4270a4d0ffe` (16) — L18421, L19911.
  - Formas con elipsis `ses_d40e…`, `ses_d424…`, `ses_d427…` — L19959, L23364 (citadas como ambigüedad ya en el archivo, L18461).
- Falsos positivos (no son IDs de sesión): `ses_` a secas dentro del regex citado en L18398 y L19887; `ses_github_login` L8001; `ses_...` dentro de firmas de herramientas L7892, L21596.
- Recuperación posible: los prefijos truncados se completan con las cabeceras íntegras L1036 (`ses_d40e0c8ceffe3oqDCbmEPFFUVT`) y L1587 (`ses_d4243b5a4ffezBuGLKM552xs7O`). El tercer prefijo (`ses_d4270a4d0ffe…`) **no** tiene cabecera completa en este archivo.

## 5. Truncamientos y errores de proveedor

- «Salida truncada» en **49 líneas**: 564, 809, 1031, 1373, 1582, 1790, 2000, 2209, 2214, 2418, 2627, 2677, 2745, 2954, 4019, 4272, 8885, 8904, 9396, 9464, 9471–9488 (ráfaga de 18), 9686, 9715, 10211, 12896, 13105, 13314, 18398, 19884, 19956. El contenido de esas salidas es **irrecuperable desde el export**.
- `JARVIS_MCP_MISSING`: 4 menciones, todas texto de la guía inyectada (p. ej. «reply exactly JARVIS_MCP_MISSING»), no un fallo ocurrido.
- Errores de herramienta citados dentro del texto: p. ej. `jarvis_read_chat (error)` / `That chat has no assistant messages` (L4657–L4660) y `jarvis_task_get (error)` / `No task with that id` (L4669–L4672) — son errores de uso registrados, no del export.
- **Cierre del archivo por error de proveedor:** el último turno, L34003–L34010, no es una respuesta: es `<!-- error -->` + `Free usage limit reached. Connect a provider or subscribe to OpenCode Go…` (L34005–L34007). La última respuesta de Jarvis de esa conversación se perdió por límite de uso; el export termina ahí.

## 6. Números clave y contradicciones a priori (confirmar/refutar)

### 6.1 Candidatos: 320/416 + 96 pendientes vs 416/416 cerrados

- En el export: `320/416` aparece en **72** líneas (p. ej. L482, L1061, L1502, L1801, L3925); `416/416` en **12** (L23648, L23904, L24051, L24070, L24188…).
- En disco hoy: `taller-informes/mega-censo-2026-12-22/clasificacion-candidatos-2026-12-23.json` → `fecha=2026-12-29`, `candidatos_totales=416`, `clasificados=416`, conteo real por clase: **inactivo 166, proyecto propio 124, revisar 115, sin acceso 6, personal 5** (suma 416).
- Historia git que lo ordena: `3fe78af` (160/416) → `14c175c` (416/416) → `1dfcc51 censo: re-run clasificar_candidatos.py 2026-12-29 - 416/416, 0 pendientes`.
- En el propio texto, L24070 lo dice literal: «pendientes = 0 (416/416 ya estaban clasificados y commiteados; el "96" de la memoria era el estado previo, ya superado en disco)».
- **Veredicto: NO es contradicción viva, es evolución temporal.** 320/416+96 = foto del 24-dic por la mañana; los lotes 40+40+16 (documentados en `docs/CLASIFICACION-CANDIDATOS-2026-12-23.md:5` y `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:56`) cerraron el 416 el mismo 24-dic. El error sería leer el `mission_brief` repetido ×58 (congelado en el estado 320/416) como estado actual.
- Conteos por snapshot (ambos suman bien, son fotos distintas):
  - Snapshot 320 (`docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:22-23`, en disco): **117 inactivos, 106 propios, 86 revisar, 6 sin acceso, 5 personal = 320**.
  - Snapshot 416 final: **124 / 166 / 115 / 6 / 5** (export L590 y L2218; disco JSON arriba).
  - En el export la cadena exacta «117…106…86» no aparece contigua (0 hits con ese patrón); viene del documento en disco citado dentro del chat.

### 6.2 Kotlin: «ausentes» vs «YA existe» vs «Kotlin retirado»

Las tres afirmaciones existen, pero en **tres ámbitos/fechas distintos**:

1. **Ausentes** — L2119–L2120, en una sesión donde el workspace `/home/user` estaba vacío y el adjunto era inaccesible (L2114–L2115). Es otro entorno, no este Termux.
2. **YA existe** — nota de misión repetida ≥16 veces, primera en L21668: «script clasificar_candidatos.py existe en TMPDIR, … kotlinc/d8 YA existe». Coincide con `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:90` («d8 OK») en disco.
3. **Kotlin retirado** — decisión de alcance del 2026-12-29: L26297 («Kotlin retirado por el dueño 2026-12-29»), L24036, L32584, L33632 («con Kotlin retirado de este entorno queda fuera de alcance»). Es una decisión de no usarlo aquí, no una afirmación de que el binario no exista.

Estado real en disco en esta verificación (2026-12-29):

```text
command -v kotlinc d8 java javac cargo git  →  /data/user/0/ai.antialp/files/usr/bin/{kotlinc,d8,java,javac,cargo,git} (rsync NO está)
d8 --version        → D8 9.2.4-dev (…)  exit 0
kotlinc -version    → imprime «info: kotlinc-jvm 2.5.0 (JRE 21.0.13.1)» pero con warning
                      «Failed to load native library:jansi-… UnsatisfiedLinkError: libc.so.6 not found»
                      y la invocación no terminó dentro de timeout 20 (exit 124 observado).
```

**Veredicto: REFUTADA la contradicción simple.** Hoy `kotlinc`/`d8` existen en PATH en este entorno; `d8` funciona limpio; `kotlinc` imprime versión pero arrastra un warning de librería nativa (jansi/glibc) y cuelgue observado — «existe» ≠ «toolchain plenamente sana». Y «retirado» (29-dic) es decisión de alcance posterior a ambas fotos. Quien lea solo una de las tres frases sacará la conclusión contraria a quien lea otra.

### 6.3 Publicaciones 46/47 VERDE y pieza 06 (caracteres)

- En el export: «46/47 VERDE, 06 ROJO 27.784 chars < 50.000» en L482, L590, L1574, L1799, L3925.
- En disco: `_trabajo/publicaciones-ultimo.txt` tiene **51 líneas: 49 VERDE + 2 ROJO** (`06-canserbero.md ROJO C14: 27784 caracteres`, `06-canserbero-PRIVADA.md ROJO C14: 19791 caracteres`). Denominador y numerador distintos del «46/47» del export ⇒ el «46/47» es foto anterior (menos ficheros), y ese `.txt` es además anterior a la reconciliación de la 06 (abajo).
- Pieza 06: tres magnitudes que no deben mezclarse:
  - **27.784 caracteres** — copia antigua (a) y texto de `_trabajo/publicaciones-ultimo.txt`.
  - **80.582 B** (L483, L594) — bytes de otra medición/copia; no son caracteres.
  - **Hoy en disco** (`~/projects/guia-bandita/publicaciones/06-canserbero.md`): **683 líneas, 52.868 bytes, 51.556 caracteres** (la copia ya reconciliada, que coincide con la copia (b) de `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md:30-31`). Por encima del mínimo de 50.000 caracteres.
  - Dedup pendiente: deduplicar dejaría ~47.150 < 50.000 (export L24037, L32353; disco `PENDIENTES…:57`): es una decisión editorial **distinta** de la reconciliación de copias ya hecha (commit citado en L24051). Confundir «reconciliada» con «deduplicada» fabrica una contradicción que el texto, bien leído, no tiene.

### 6.4 9107 vs 34010

- 9107 = líneas del export **Hola** del 29-dic 07:06 en disco (`wc -l` = 9107, verificado arriba). En el export actual: 80 hits.
- 34010 = líneas de **este** archivo. Dentro del contenido anterior no podía aparecer (es posterior). No hay contradicción; hay dos generaciones de export anidadas (§1.1).

## 7. Ortografía / tipografía frecuente

- `HAce` (H mayúscula, A mayúscula) en L593, L2572, L2822, L4048 — el propio archivo lo señala como «HAce falta soñar» posiblemente tal cual la fuente (L593).
- `Guia` sin tilde frente a `Guía` en el mismo documento (L593 y contexto L4624 según la auditoría interna).
- Nombres de fichero con `_n` por la `ó` (`Verificaci_n_…`, L11/L1594 y títulos de upload en disco): transliteración del sistema de archivos, no error del autor — pero rompe búsquedas exactas por nombre acentuado.
- Cirílico: los únicos hits (L22013, repetido por el detector) son «Русский» legítimo en una cabecera de traducciones, **no** un confusable tipo «сin». La sospecha a priori de cirílico oculto queda **refutada** en este barrido.

## 8. Zonas semánticas de decisión del dueño (lectura por lotes dirigidos)

- Órdenes permanentes citadas en la memoria inyectada: autonomía plena 2026-12-28 (L1050, repetida L3345/L21537…), modo multi-lote paralelo obligatorio 2026-12-28 (L1053), regla Rust en entornos limitados 2026-12-24 (L1056).
- Preguntas que el chat dejó abiertas al dueño: ¿completar los 96 o dejar 320/416 como parcial? (L1846); Kotlin ¿Rust o toolchain? (L2087); copia canónica de la 06 (L2088); repo/Git de Yugen (L2089); criterios de los 96 (L2090).
- Decisiones posteriores registradas en el mismo export: P2 pieza 06 (deduplicar o no) y P6 revocar clave OpenRouter pegada en chat anterior (L32353); lotes C–H de la Orden v2.1 bloqueados sin texto de la Orden ni respuestas §5.2/§5.3 (L32193, L32351).
- Nombres propios contrastados sin hallazgo de suplantación: Canserbero, Kototoro/ShinKu/AniZen/Yugen, Miyomi, La Bandita (lista en L588). Alcances por app registrados después (memoria 2026-12-29, ver §9) son posteriores a varias de estas menciones; leerlas con su fecha.

## 9. Anotaciones guardadas del entorno vs disco real

| Afirmación en el export / docs | Estado real comprobado hoy |
|---|---|
| Memoria Jarvis separada, «vacía» | En `/data/user/0/ai.antialp/files/home/.antigem/memory/` **no hay ningún fichero Jarvis propio**: solo `INDEX.md`, `projects/` e `history/`. Confirmado en disco: no existe memoria Jarvis persistida separada que leer. (Esta verificación es de sub-agente y no puede invocar herramientas `jarvis_*`; la comprobación es de filesystem.) |
| Memoria del proyecto | **Sí existe** (contra lo que decía `PENDIENTES…:17` el 24-dic: «Falta la memoria de este proyecto»): 7 ficheros en `memory/projects/entorno-de-herramientas-de-trabajo-2d892610/` (9–16 líneas c/u): autonomía, multi-lote, regla Rust, repos-colaboración, pendientes-consolidados, pipelines-subagentes y alcances-apps (2026-12-29). Su descripción en el INDEX sigue diciendo «clasificación 320/416 sin commitear» = foto del 24-dic, ya superada (§6.1). |
| Historial de chats | Existe en `memory/history/entorno-de-herramientas-de-trabajo-2d892610/`: **42 ficheros** + `INDEX.md` (46 líneas). Ojo: la ruta que el chat anterior asumió (`~/.antigem/history/…`, L631) **no existe**; la real es bajo `memory/history/`. |
| `$TMPDIR/clasificar_candidatos.py` | **Existe**: en `/data/user/0/ai.antialp/files/usr/tmp/clasificar_candidatos.py` (`$TMPDIR` es ese directorio), 4354 bytes, 23-dic. |
| Guías / proyectos citados | Existen: `~/projects/guia-bandita/` (con `publicaciones/06-canserbero*.md`), `~/projects/Yugen`, `~/projects/la-bandita-archivo`, y `$TMPDIR/guia-06/` (con su copia de la 06). |
| `docs/PENDIENTES-CONSOLIDADOS-2026-12-24.md` y `docs/CLASIFICACION-CANDIDATOS-2026-12-23.md` | Existen (12.862 y 27.543 bytes). Hechos clave contrastados en §6: el primero mezcla en un solo documento el snapshot 320 (L22–L24, L103) y el cierre 416 (L56) sin separar fechas en el cuerpo — fuente principal de la falsa contradicción «96 vs 416/416». |
| «Workspace /home/user vacío, adjunto inaccesible» (L2114–L2115) | Era cierto **de aquella sesión**; en este entorno los ficheros citados sí están en disco (rutas de uploads verificadas en §1.1). No extrapolar a este entorno. |

## 10. Ambigüedades que necesitan confirmación del dueño

1. **Contenido de las 49 «Salida truncada»** (§5). Naturaleza: pérdida del export, no error. Ubicación: lista completa en §5. Sin las salidas originales no se reconstruye ese contenido.
2. **Última respuesta perdida por límite de proveedor** (L34005–L34007). Naturaleza: truncamiento terminal. No recuperable desde este archivo.
3. **ID `ses_d4270a4d0ffe…` sin forma completa** en el archivo (L18421, L19959). Los otros dos prefijos sí se completan con L1036/L1587.
4. **Pieza 06: deduplicar o no** (dejaría ~47.150 < 50.000; export L24037/L32353, disco `PENDIENTES…:57`). La reconciliación de copias sí está hecha; la deduplicación editorial sigue siendo decisión tuya, con ~2.900 caracteres verificados a reponer si se deduplica.
5. **Kotlin: alcance retirado vs toolchain presente** (§6.2). Si la retirada del 29-dic era «no verificar dispositivo/emulador aquí», el binario presente no contradice nada; si era «desinstalar», hoy no se cumple (siguen en PATH, y `kotlinc` con warning jansi).
6. **Publicaciones: foto vigente** (§6.3). «46/47» (export), «49/51» (`publicaciones-ultimo.txt`) y la 06 ya >50.000 en disco no pueden ser la misma foto: hace falta re-ejecutar la medición de publicaciones para fijar el estado actual.
7. **Clave OpenRouter pegada en un chat anterior** (export L32353; disco `PENDIENTES…:61` P6): revocarla sigue debiéndose, según ambos textos. Requiere tu acción; no se usó en esta verificación.
8. **Orden v2.1 lotes C–H** (export L32193/L32351): bloqueados por falta del texto de la Orden (10 campos, ejes 12×9), fuentes aprobadas §5.2 y OPML §5.3. Sin tu texto/respuestas no son ejecutables.

## 11. Conclusión explícita sobre reconstrucción

**(a) Confirmación explícita:** la reconstrucción es **íntegra a nivel estructural y de hechos load-bearing, pero NO íntegra a nivel semántico línea-por-línea**. Se escanearon mecánicamente las **34.010/34.010 líneas** (fechas, URLs, IDs, números clave, duplicados, truncamientos) y se contrastaron los hechos decisivos con disco. Lo que falta, y no puede inventarse desde este archivo: el contenido de las 49 salidas truncadas (§5), la respuesta final perdida por límite de proveedor (L34003–L34010) y el ID `ses_d427…` completo. Quien afirme «reconstrucción 100 % literal» sobre este export estaría afirmando algo falso.

**(b) Hallazgos críticos (resumen):**

1. El archivo es un export exterior (34.010 l.) con dos exports anidados citados (Hola 9.107 l. y Verificar-contexto 28-dic), 124 turnos aplanados y 1.230 grupos de líneas duplicadas por el `mission_brief` — los conteos crudos engañan si no se descuenta la repetición.
2. **Candidatos:** 320/416+96 era foto del 24-dic; hoy en disco 416/416 (JSON `fecha=2026-12-29`, 124/166/115/6/5, commits `14c175c`/`1dfcc51`). Snapshot intermedio 320 = 117/106/86/6/5. Sin fechas, el `PENDIENTES…` de disco fabrica la contradicción.
3. **Kotlin:** «ausente» (otro entorno), «YA existe» (este entorno, hoy `d8 9.2.4-dev` OK y `kotlinc-jvm 2.5.0` presente con warning jansi y cuelgue en `-version`) y «retirado» (decisión de alcance 29-dic) no se contradicen bien fechados.
4. **Pieza 06 / publicaciones:** 27.784 caracteres (copia vieja) ≠ 80.582 B (otra medición) ≠ 51.556 caracteres hoy en disco (copia reconciliada, >50.000). «46/47 VERDE» está desfasado frente al `publicaciones-ultimo.txt` en disco (49/51).
5. Fechas: 0 inválidas y 0 futuras al corte; URLs con esquema correctas en L2603–L2617 coexisten con la tabla META rota sin esquema (L2853+) y 6 celdas truncadas; IDs `ses_` truncados recuperables salvo `ses_d427…`.
6. El export **termina en error de proveedor** (límite gratuito) en L34005–L34007: la última respuesta no existe en el archivo.

**(c) Ruta de este informe y verificación:**

```text
/data/user/0/ai.antialp/files/home/projects/entorno-de-herramientas-de-trabajo/taller-informes/verificacion-contexto-2026-12-29.md
Script: /data/user/0/ai.antialp/files/usr/tmp/verificar_contexto_34010.py
Salida: /data/user/0/ai.antialp/files/usr/tmp/verificacion_34010_resultado.json (+ _resumen.txt)
Reproducir: python3 /data/user/0/ai.antialp/files/usr/tmp/verificar_contexto_34010.py
```
