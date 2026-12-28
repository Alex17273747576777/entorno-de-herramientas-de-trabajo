# PLAN DEL SET DE HERRAMIENTAS · dónde quedó y ruta a completarlo (2026-12-27)

## Dónde quedó (medido hoy sobre el inventario versionado)

El set del taller está inventariado en `taller-informes/inventario-herramientas-2026-12-24.csv`
(129 filas): **45 CON PAR** (existe el `.rs` en disco), 35 solo-Rust,
**22 SIN PAR** (8 locales + 14 de taller-cargo), 9 envolturas de shell,
7 suites-oráculo Python, 43 copias de proyecto (fuera del set), 2 infra y 1 demo.
Sobre eso, desde el 24-dic se sumaron con paridad verificada: `censo_fmhy`,
`comparar_arboles`, `generar_censo_appteka_md`, `guard` (commit `77e9e00`),
y nacieron en Python los tres del sistema de espejos (`espejo`, `plano`,
`vigia_issues`, reconstruidos 2026-12-27): entran al set como **SIN PAR nuevos**.

Aclaraciones al conteo SIN PAR:
- `lib/medicion.py` + `lib/auditoria.py` **ya están portados** como motor dentro de
  `medir_pieza.rs` (misma medición; difiere la presentación CLI). Al regenerar el
  inventario (fase 0) pasan a CON PAR vía `medir_pieza`.
- `habilidades/kit/reanudar.py` ya no existe (unificado en `kit/reanudar.py` el 2026-12-27);
  el CSV es anterior a esa fusión.

## Ruta propuesta (la que este plan adopta)

### Fase 0 · Inventario único regenerable
Guardar en el repo el generador del inventario (hoy el CSV se hizo con un script
no versionado: riesgo P7 ya declarado) y regenerarlo: una fila por script con
estado (CON PAR / SIN PAR-raíz / SIN PAR-cargo / NO MIGRABLE por diseño /
SUITE-oráculo / DUPLICADO), incluyendo `equipo/`, `kit/`, `entorno/` y
`espacio-trabajo/espejos/`, que hoy quedan fuera del CSV.

### Fase 1 · Cerrar los SIN PAR locales (orden pequeño → grande)
`validar_workflows` (116, parser YAML acotado std-only) → `porton` (119,
orquestador: se porta cuando sus scripts invocados ya sean binarios) →
`habilidades` (135) → `escanear` (245) → `entorno` (301, el mayor).
(`verificar_issues` es de red: va a la fase 2.)
Cada uno con el criterio de siempre: misma salida, pruebas, fixture de
integración y benchmark registrado antes de darlo por migrado.

### Fase 2 · Bucket taller-cargo (red/API)
14 piezas en 3 familias: equipo (`cierre`, `espejar`, `gh`), censos
(`censo-ecosistema`, `censo_robusto`, `generar-mega-censo` — comparten motor de
API: portar el motor una vez) y sueltas (`buscar-v2`, `medir*`, `clonar`,
`reanudar`, `anotaciones`, `idiosincrasia`). Más los nacidos aquí:
`espejo` y `vigia_issues` (red → cargo) y `plano` (std-only → raíz).

### Fase 3 · Endurecer el set completo
- Deduplicar: `doctor.py` existe en dos carpetas para un solo `doctor.rs`;
  `inventario_entorno.py` en dos; `ojo_indices.py` en dos. Tras paridad, el
  duplicado Python se archiva, no se mantiene.
- Crear el arnés único de paridad (`correr-paridad.sh`, citado en el plan de
  migración pero aún inexistente): una puerta que corre py vs rs sobre fixtures.
- Regenerar inventario y PLAN con los conteos reales de cierre.

### Fase 4 · Uso automatizado y manual, sin romper lo que hay
Cada herramienta: CLI estable, códigos de salida documentados, `--autoprueba`
con control negativo, tests unitarios y de integración, y benchmark registrado.
La CI ya ejecuta raíz + cargo + bindings + suites Python (run en verde 2026-12-27).

## Dos decisiones donde discrepo de la petición, con motivo

1. **No generar copias en JavaScript/Go/C# por adelantado.** Cuatro
   implementaciones por herramienta sin consumidores hoy multiplican el drift:
   cada arreglo habría que hacerlo cuatro veces y probar cuatro veces, y en un
   año lo más probable es que tres estén podridas. La ruta sostenible es **una
   implementación canónica en Rust + fixtures dorados** (entradas, salidas
   esperadas y tests por herramienta): cuando se decida el cambio de entorno,
   portar desde esa especificación ejecutable es trabajo de días por pieza, no
   de meses. El camino ya está probado en casa: `red-bindings` expone el
   clasificador a C y Python desde el mismo núcleo Rust.
2. **El Python no se retira en bloque antes de la paridad.** Las suites Python
   son hoy el oráculo que demuestra que cada par Rust produce lo mismo
   (`make prueba`/`make todo` y la CI dependen de ellas). Retirarlas antes de
   cerrar la fase 2 dejaría la migración sin red de seguridad. Ruta: cada
   original Python se archiva cuando su par tenga paridad byte a byte y
   benchmark; el harness final (`make prueba`) ya tiene su punto de decisión
   documentado en el plan de migración (M4).

Kotlin queda donde ya estaba la regla: solo en las apps del ecosistema (código
ajeno); el taller nuevo es Rust o derivado moderno, sin Python nuevo salvo
oráculo o reconstrucción fiel (como el espejo), siempre con su migración anotada.

## Qué NO se toca en este plan
Los forks ajenos (ShinKu, Kototoro, kisara, AniZen, extensiones, edit) no se
reestructuran: de ellos solo salen parches mínimos aguas arriba. Las copias en
`proyectos/` se quedan con su manifiesto y su contraparte `comprobar-copias`.

## Actualización 2026-12-27 · fase 0 cerrada

El generador del inventario quedó versionado en
`taller-rust/generar_inventario_set.rs` y el CSV/MD se regeneraron desde él
(incluye `equipo/`, `kit/` y `espacio-trabajo/espejos/`): 129 filas —
47 CON PAR, 6 SIN PAR locales, 16 SIN PAR taller-cargo, 10 suites-oráculo,
8 envolturas, 39 copias de proyecto, 2 infra y 1 demo. Evidencia: compilación
limpia con `rustc -O`, `--autoprueba` 9/9 (con control negativo), 2 tests
unitarios en verde, regeneración byte-idéntica e idempotente y
`make prueba` en verde. Siguiente paso: la fase 1 de este plan.

## Actualización 2026-12-27 · fase 1, primera pieza: `validar_workflows`

Cerrada con paridad byte a byte en el alcance declarado (parser std-only del
bloque `jobs:`; desviaciones documentadas en la cabecera del `.rs`) y
benchmark 11 (~150× de mediana, con el caveat del coste fijo Python+PyYAML).
El inventario regenerado baja los SIN PAR locales a 5. Orden que sigue:
`porton` (118) → `habilidades` (134) → `plano` (185, nacido en la
reconstrucción de espejos) → `escanear` (244) → `entorno` (300).

## Actualización 2026-12-27 · fase 1, segunda pieza: `porton`

Cerrada como orquestador Rust sobre los mismos hijos Python (la carpeta de
los hijos se resuelve desde el ejecutable o `PORTON_KIT`; desviaciones en la
cabecera del `.rs`). Paridad byte a byte con hijos falsos deterministas y
corrida real equivalente en estructura y exit; benchmark 12 declara que con
hijos reales mandan ellos (~1,0×) y que el ahorro del envoltorio (2,15× con
hijos instantáneos) es hoy el arranque del intérprete. `arranque.sh` no se
tocó: seguirá con el `.py` hasta que `escanear`/`habilidades` sean binarios.
Quedan 4 SIN PAR locales: `habilidades` (134) → `plano` (185) →
`escanear` (244) → `entorno` (300).

## Actualización 2026-12-27 · fase 1, tercera pieza: `habilidades`

Cerrada con paridad byte a byte en el kit real (`--rapido`/`--json`/
`--autoprueba`/`--help`) y con kits falsos para el modo completo; benchmark
13 con sus caveats (en `--rapido` manda el arranque del intérprete; en el
completo mandan los arranques de los hijos Python, los mismos en ambos).
El modo completo real no se ejecutó: varias autoprueba de hijos tardan
minutos o tocan red. Queda anotada la micro-integración de que `porton.rs`
invoque `bin/habilidades` cuando exista el binario. Quedan 3 SIN PAR
locales: `plano` (185) → `escanear` (244) → `entorno` (300).

## Actualización 2026-12-27 · fase 1, cuarta pieza: `plano`

Cerrada con paridad byte a byte en fixtures con clones git reales y en la
corrida real por defecto contra `~/projects`; benchmark 14 (1,67×, mandan
los subprocesos `git`). Desviación declarada: un `estado.json` inválido
hace tronar al Python y aquí se trata como vacío. Quedan 2 SIN PAR
locales: `escanear` (244) → `entorno` (300).

## Actualización 2026-12-27 · fase 1, quinta pieza: `escanear`

Cerrada con paridad byte a byte en layout falso completo y `--autoprueba`
real idéntica en ambos; benchmark 15 con sus caveats (en la caja real
manda la E/S del recorrido, con varianza entre pasadas; la clasificación
por dirent dejó el recorrido en el orden de `os.walk`). Queda 1 SIN PAR
local: `entorno` (300), que cierra la fase 1. Después, la micro-integración
de `porton.rs` para invocar `bin/escanear` y `bin/habilidades` si existen
(hoy sigue llamando a los `.py`, ya con par Rust).

## Actualización 2026-12-27 · fase 1, sexta pieza: `entorno` — FASE 1 CERRADA

Cerrada con paridad byte a byte en modos reales y layout falso, `--perfil`
idéntico y compatibilidad cruzada de tar en ambos sentidos (benchmark 16).
**SIN PAR locales: 0.** La fase 1 del plan queda completa:
`validar_workflows → porton → habilidades → plano → escanear → entorno`,
cada una con paridad, pruebas y benchmark. Siguiente: la micro-integración
de `porton.rs` (invocar `bin/escanear`/`bin/habilidades` si existen) y la
fase 2, el bucket `taller-cargo` de 16 piezas de red/API.

## Actualización 2026-12-27 · micro-integración del portón cerrada

`porton` ya invoca `bin/escanear`/`bin/habilidades` cuando existen junto al
ejecutable (fallback a los `.py` por `python3`), y `arranque.sh` prefiere
`bin/porton` con el mismo fallback. Paridad byte a byte en layout espejo
del repo (integrado y sin hermanos) y corrida real equivalente en exit y
líneas clave. Siguiente: la fase 2 de este plan, el bucket `taller-cargo`
de 16 piezas de red/API, empezando por el motor de censos compartido.

## Actualización 2026-12-27 · fase 2, familia de censos: motor único compartido

Cerrada la primera familia de la fase 2: el motor vive una sola vez en
`taller-cargo/src/censo.rs` y lo usan `censo_robusto`, `censo_ecosistema`
y `generar_mega_censo`, con paridad byte a byte bajo `gh`/`git` falsos
deterministas (benchmark 17). Quedan 13 SIN PAR de cargo: la familia de
equipo (`cierre`, `espejar`, `gh`, `verificar_issues`), las sueltas
(`buscar-v2`, `medir`, `medir-velocidad`, `clonar`, `reanudar`,
`anotaciones`, `idiosincrasia`) y los nacidos en la reconstrucción de
espejos (`espejo`, `vigia_issues`).

## Actualización 2026-12-27 · fase 2, familia de equipo cerrada

Cerrada con el módulo `gh` compartido y los binarios `gh`, `espejar`,
`verificar_issues` y `cierre` (benchmark 18): paridad byte a byte en
`--solo-verificar` real de las tres forjas, en `verificar_issues` local y
con token falso, y en `cierre` limpio/grave en layout falso. Los pasos
contra la API real que disparan workflows o crean issues no se ejercieron
en vivo (quedan en tests con transporte falso). Quedan 9 SIN PAR de
cargo: las sueltas (`buscar-v2`, `medir`, `medir-velocidad`, `clonar`,
`reanudar`, `anotaciones`, `idiosincrasia`) y los de espejos (`espejo`,
`vigia_issues`).

## Actualización 2026-12-28 · fase 2, las sueltas cerradas

Cerradas las siete sueltas (`buscar_v2`, `medir`, `medir_velocidad`,
`anotaciones`, `clonar`, `idiosincrasia`, `reanudar`) con el benchmark 19:
paridad byte a byte en vivo contra copias Python parcheadas solo en
token/origen (la paridad cazó tres defectos latentes del borrador
interrumpido del 27-dic, corregidos antes del cierre: ruta API sin `/`
inicial en las tres de medición, muestras `.kt` solo para «IA» y una línea
en blanco ausente en `buscar_v2`, y un import sin usar en `idiosincrasia`).
Inventario regenerado: **67 CON PAR, 2 SIN PAR de cargo**. Quedan solo los
dos de espejos (`espejo`, `vigia_issues`), que cierran el bucket de la
fase 2; después, la fase 3 (endurecer el set completo).

## Actualización 2026-12-28 · fase 2, los dos de espejos: bucket cerrado

Cerrados `espejo` y `vigia_issues` con el benchmark 20: paridad byte a
byte en autoprueba, ayudas, *fixtures* del historial (`--ultimos` con la
semántica de rebanadas del original, incluido el negativo) y `espejo
actualizar` en vivo contra estado temporal (salvo la fecha/sello). El
historial sintético grande deja un 0,83× declarado (manda el parser JSON
mínimo frente al de Python). Inventario regenerado: **69 CON PAR, 0
SIN PAR de cargo**. La fase 2 queda completa; sigue la fase 3
(endurecer el set completo: deduplicar, arnés único de paridad y
regenerar inventario y plan).

## Actualización 2026-12-28 · fase 3 cerrada: deduplicar, arnés y regenerar

(1) **Deduplicación hecha**: las copias viejas de `taller/` de `doctor`,
`inventario_entorno` y `ojo_indices` (con un solo par Rust cada una) están
archivadas en `docs/piezas-historicas/duplicados-taller-2026-12-28/` con su
nota de procedencia y diferencias; la copia canónica queda en
`taller-herramientas/`. (2) **Arnés único creado**:
`taller-rust/correr-paridad.sh` (destino `paridad`, y paso final de
`pruebas` en el Makefile del taller) compara 5 casos deterministas
Python↔Rust byte a byte sin red y sale 1 si algo difiere; en su primera
corrida corrigió un `True`/`true` en la autoprueba de
`inventario_entorno.rs`. (3) **Inventario y plan regenerados con los
conteos reales**: **126 filas, 66 CON PAR, 0 SIN PAR** (ver
`PLAN-MIGRACION-RUST.md`, sección de la fase 3). Queda la fase 4 (uso
automatizado y manual estable de cada herramienta, con la CI como puerta).

## Actualización 2026-12-28 · fase 4 cerrada: auditoría y puerta completa

Auditadas las 91 herramientas (66 raíz + 25 cargo, 0 SIN PAR) contra el
criterio de esta fase: `make -C taller-rust pruebas` = **67 suites, 763
ejecuciones, 0 fallos** (con el arnés de paridad de paso final);
`cargo test --locked` = **109 en verde**. De las 19 herramientas con
`--autoprueba`, el arnés compara 12 byte a byte contra su Python (una más
que en la fase 3: se suman `guard`, `verificar`, `verificar_perfil`,
`espejar`, `gh`, `verificar_issues` y `cierre`, y 3 solo-Rust más:
`compuerta_canal`, `generar_inventario_set`, `comparar_kotlin`) —total
**15/15**—. Las excepciones quedan declaradas en `PLAN-MIGRACION-RUST.md`
(`escanear`/`porton` por pesadas, `espejo` por su lectura real opcional,
`ojo` por su sección extra de «avisar» en el Python). Benchmarks: 20
tandas registradas; los filtros triviales sin benchmark individual
propio, declarado. La CI ejecuta todo esto en cada push (jobs `pruebas`
+ `rust`) y el uso manual no cambia: cada par conserva la CLI de su
original. **El set queda completo y endurecido**; lo que sigue ya no es
el set, sino los pendientes largos de la hiper-lista (Áreas A–C y G–L).

## Actualización 2026-12-28 · verificación al 100 % y test comparativo

Verificación posterior pedida antes de seguir (detalle completo en
`docs/VERIFICACION-SET-2026-12-28.md`): inventario regenerado idéntico byte
a byte; escaneo de duplicados con cuatro copias viejas más de `taller/`
archivadas y los dos mapeos cruzados de `comparar.py` corregidos a
`comparar_kotlin` (122 filas, 62 CON PAR, 0 SIN PAR); conteos viejos solo en
entradas históricas. La única paridad incompleta conocida, `ojo`, quedó
corregida y medida byte a byte (autoprueba y `--ver` sin foto) y entra en
el arnés: **16/16**. Test comparativo (12 casos, mediana de 3 pasadas,
salidas idénticas): **media geométrica 6,15×** (mediana de ratios 7,63×;
sin el outlier de sondeo de `inventario_entorno`, 7,70×). Límites
registrados y clasificados por causa en el documento de verificación; los
no ambientales que quedan son dos cotejos de alcance declarados
(`compuerta_canal` PARCIAL y `ojo` en vivo). Confirmado lo anterior, sigue
la siguiente fase: los pendientes largos (reconocimiento inicial de
Áreas A–C en el mismo documento).
