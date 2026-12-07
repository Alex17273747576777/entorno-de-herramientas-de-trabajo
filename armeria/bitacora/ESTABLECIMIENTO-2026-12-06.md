# Cómo se estableció la armería · 2026-12-06

*No es un acta de lo que se hizo, sino el registro de lo que se encontró haciendo. Porque establecer
la base consistió, sobre todo, en descubrir que la que creíamos tener no estaba.*

---

## 1 · La auditoría: qué había de verdad

| hallazgo | dato |
| :--- | :--- |
| herramientas en el kit | **19** |
| con autoprueba | **9** (y las 9 pasaban) |
| **sin** autoprueba | **10**: `abrir_issues`, `anotaciones`, `clonar`, `entorno`, `idiosincrasia`, `reanudar`, `subir_bloque`, `tokens`, `validar_workflows`, `test_guard`¹ |
| README del kit | **0 bytes** |
| documentación de reglamentos | no había un fichero que los reuniera |
| procedimientos escritos | ninguno |
| `entorno/` (de hoy) y `entorno.py` (previo) | **se solapaban, y ninguno lo decía** |

¹ `test_guard.py` es en sí mismo una prueba del guardián, así que tiene sentido propio; se cuenta aparte.

## 2 · Los cuatro fallos propios que aparecieron al construirla

### 2.1 `entorno.py` acusaba a AniZen de necesitar JDK 21

```python
preferido = "/usr/lib/jvm/java-21-openjdk-amd64/bin/java"
...
elif not java_version().startswith("21"):
    fallos.append("java 11 — el proyecto compila con JDK 21")
```

**Falso.** AniZen declara `jvmTarget = "17"` (`build.gradle.kts:32`) y AGP `8.13.2`
(`gradle/androidx.versions.toml`). La documentación de AGP lo confirma: **AGP 8.x exige JDK 17 y AGP
9.0 también exige 17**, no 21. Kototoro, con AGP 9.3.1 / Gradle 9.7.0, también exige 17; su
`jvmTarget = 11` es el **bytecode**, no el Java que ejecuta Gradle, y confundirlos es exactamente el
error que hay que evitar.

Consecuencia real: se perdió tiempo persiguiendo un JDK 21 que ningún proyecto medido pide.

**Corregido**: `entorno.py` ya no lleva el número escrito dentro; lo lee de
`armeria/herramientas/MATRIZ-VERSIONES.json`, que tiene la fuente de cada dato al lado. Y si la matriz
falta, se avisa en lugar de inventar.

**Comprobado después**: el veredicto de `entorno.py --verificar` ya no menciona el JDK y sólo lista lo
que falta de verdad (SDK, plataformas, build-tools).

### 2.2 `verificar.py --autoprueba` dependía del directorio desde el que se llamaba

```
desde /home/user/habilidades/kit      →  4 comprobaciones, 0 fallos
desde /home/user/armeria/herramientas →  4 comprobaciones, 1 fallos
desde /tmp                            →  4 comprobaciones, 1 fallos
```

La causa: `ejecutar([sys.executable, '-m', 'pytest', 'test_guard.py', ...])` pasaba el **nombre suelto**,
así que sólo funcionaba si el directorio actual era el del kit.

Esto es **peor que un fallo fijo**, porque un fallo fijo se ve y se arregla; éste dependía del contexto y
por eso nadie lo había notado: siempre se llamaba desde el kit.

**Corregido** con la ruta completa (`Path(__file__).resolve().parent / 'test_guard.py'`). Verificado
desde cuatro directorios distintos: 0 fallos en todos.

Lo encontró el portero el primer día. Es el argumento más fuerte a favor de tener portero.

### 2.3 El README del kit estaba vacío

19 herramientas sin puerta de entrada. Alguien nuevo tendría que leer el código de cada una para saber
qué hace. **Reescrito**: qué hace cada herramienta, por dónde empezar, y la convención de que toda
herramienta nueva nace con `--autoprueba` **con control negativo**.

### 2.4 Dos fuentes de verdad para el mismo entorno

`entorno.py` (de turnos anteriores, ambicioso: capas versionadas, SDK, perfil de memoria) y
`entorno/` (de hoy: dos scripts). Se solapaban sin que ninguno lo declarara.

**Resuelto declarando el reparto**, no fusionando a la fuerza:
- `entorno/` → **JDK 17 y kotlinc**, que es lo que se necesita para verificar un parche.
- `entorno.py` → **SDK de Android, Gradle y perfil de memoria**, que es lo que se necesita para
  compilar un proyecto entero.
- La **matriz de versiones** es la fuente única para «qué JDK pide cada proyecto», y las dos la leen.

## 3 · Las tres verificaciones de la armería (P2 aplicado a nosotros)

| # | ángulo | prueba | resultado |
| :-- | :--- | :--- | :--- |
| 1 | lógica | `portero.py --autoprueba` → ¿sabe fallar? | **PASA**: detecta un fichero ausente y reconoce los reales |
| 2 | integración | sabotear la matriz (quitar `jdk_minimo` a AniZen) y comprobar que lo ve | **PASA**: `[FALLA] matriz: anizen sin «jdk_minimo»`, exit 1; restaurada, exit 0 |
| 3 | sostenibilidad | ejecutarlo desde tres directorios distintos | **PASA e igual en los tres**: `armería en pie · 12 comprobaciones` |

La 2ª y la 3ª existen por lo que pasó con `verificar.py`: una herramienta que sólo funciona en su
directorio y una que no distingue el fallo. Ahora la armería se comprueba con las mismas tres
preguntas que exigimos a los demás.

## 4 · Estado final

```
VEREDICTO: armería en pie · 12 comprobaciones · 1 aviso
```

El único aviso es externo y conocido: **Codeberg, escritura en 503** (un token inventado da lo mismo,
así que no es la credencial).

Y queda un trabajo declarado, no escondido: **9 de 19 herramientas sin autoprueba**. Es la siguiente
tarea de perfeccionamiento, con nombre y apellidos en el `LEEME`.

## 5 · Lo que este ejercicio cambió en la forma de trabajar

1. **Ningún número se escribe a mano si se puede medir.** El «JDK 21» era un número recordado; la
   matriz lo convierte en un dato con fuente.
2. **Toda herramienta nace con control negativo.** Si no sabe fallar, no verifica.
3. **Una herramienta que sólo funciona en su carpeta es un fallo, no una costumbre.**
4. **Las dos fuentes de verdad se declaran o se eliminan.** Nunca se dejan en silencio.
5. **El portero corre antes de trabajar**, y su código de salida es la respuesta a «¿podemos hoy?».

---

## Cierre · las 19 autopruebas (turno 2026-12-06, tarde)

El aviso decía «9 de 19 sin autoprueba». Se cerró, y el modo de cerrarlo importa más que el número.

**Regla aplicada a nosotras mismas:** una autoprueba no vale por pasar, sino por fallar cuando debe.
Las nueve se escribieron con **control negativo explícito** (el caso que NO debe aceptarse) y después
se comprobó al revés: sabotear `anotaciones.py` a propósito puso el portero en
`[FALLA] autopruebas que NO pasan` con **`exit 1`**; restaurarla lo devolvió a `exit 0`.

### Lo que las autopruebas encontraron (y la lectura no)

| herramienta | hallazgo | naturaleza |
| :--- | :--- | :--- |
| `idiosincrasia.py` | no reconocía **francés ni ruso**; un repo francés de nuestra lista salía `?` | hueco real de la herramienta |
| `tokens.py` | `--autoprueba` quedó detrás de `if __name__`, así que no se ejecutaba | enganche mal puesto |
| `anotaciones.py` | faltaba la categoría **infraestructura**: «runner lost communication» no es capacidad | clasificación falsa |
| `abrir_issues.py` | mi plantilla de prueba usaba `## Plan`; la sección real es `## Arreglo propuesto` | **el error era de la prueba, no del código** |

La cuarta fila es la que da la medida. Lo fácil, y lo que habría hecho una herramienta menos honesta,
era cambiar el código para que aceptase `## Plan` y la prueba pasara en verde. Eso habría **debilitado
el filtro que impide publicar un issue sin plan**, cambiando el mundo para que encajara con mi
expectativa. Se corrigió la prueba.

La tercera fila costó una decisión: el código decía `?` y yo esperaba «capacidad». **El código tenía
razón** —perder el runner no es falta de capacidad— así que se añadió la categoría que faltaba, en vez
de forzar el mensaje dentro de la que no era.

### Estado medido al cerrar

```
python3 /home/user/armeria/herramientas/portero.py
VEREDICTO: armería en pie · 12 comprobaciones · 0 avisos
```

19/19 autopruebas pasan **desde `/tmp`**, no desde su propio directorio: el defecto de `verificar.py`
que apareció antes era exactamente ese, y ahora está cerrado por prueba y no por confianza.

### Lo que esto cambia para el siguiente paso

El orden obligatorio se retoma donde estaba: **retomar lo no confirmado, uno a uno**, empezando por la
revisión de las 110 issues abiertas (censo ya hecho: 79 sin respuesta, 31 con respuesta, 37
verificables contra clon). La armería ya no tiene deudas declaradas, así que desde aquí todo lo que se
use habrá pasado su prueba antes de usarse — que era el punto 4.1 del encargo.

---

## Sospecha sobre Miyorare: descartada, y la regla que deja

Se retomó la revisión de las issues abiertas por el hilo #1057 de Miyorare. El mantenedor respondió que
las mejoras de restauración «ya están implementadas y fusionadas en la rama de desarrollo en #1112».

Se verificó en vez de creerse: PR #1112 fusionado el 2026-12-02 en `Amain2`, 6 commits, +723/−79 en 13
ficheros, con un test nuevo de 389 líneas. Todo cierto.

**Y ahí empezó una sospecha que resultó falsa.** El test vive en `androidTest`; el workflow llamado
«Backup Restore Integrity Regression» sólo ejecuta `LocalBackupIdentityTest` bajo `workflow_dispatch`, y
ese workflow nunca se ha disparado así en 330 ejecuciones. Tres indicios ciertos, conclusión falsa: el
registro del job de #1112 muestra 62 clases seleccionadas, **con `LocalBackupIdentityTest` dentro**, y
`p0-p1-acceptance` ejecuta la suite completa sin filtro en cada PR hacia `beta`.

No se abrió issue. Se añadió a **P2** la regla que faltaba: *un nombre de workflow no es un conjunto de
tests*; antes de afirmar que algo no se ejecuta hay que leer el registro del job, la lista real de clases
y descartar los demás workflows.

Segunda vez hoy que la verificación triple evita publicar algo falso. La primera fue el «JDK 21».
**La perfección no es acertar a la primera: es el sistema que detecta el error antes de que salga.**

---

# Turno 2026-12-07 · el ojo, y una retractación

## 1 · El mundo cambió mientras mirábamos atrás, y lo dijo el método

Mientras se revisaban las 110 issues abiertas, el presente avanzó: **110 → 92**. No lo detecté mirando; lo
detecté tarde y de casualidad. El propio entorno se movió también: `/var/tmp` se vació entre turnos y se llevó
los tres clones, y el portero lo dijo en cuanto preguntamos (`5 comprobaciones fallidas`). Reparado
(`reparar.sh --clones` → **5 clones**, aparecieron `shinku` y `nox`, que no estaban).

La respuesta a esto no es un lamento: es `ojo.py` — **el primer módulo del ojo multi paralelo**. Guarda la foto
del pasado, saca la de ahora y dice qué se movió, sin releer lo que no cambió. Distingue «tocaron la hora» de
«entró un comentario», que es lo que la hace útil en vez de ruidosa.

En su primera medida encontró lo que yo había perdido: **ShinKu #46 cerrado** por el mantenedor como *Not
planned*, con explicación. Llevaba días esperando ahí.

## 2 · La retractación: una línea no es una ruta

En Kototoro #849 afirmé que Android decodifica `index.min.json` como protobuf «de forma incondicional». **Falso.**
Cité `ExtensionRepoService.kt:469`, que es real, pero pertenece a un ayudante **sólo de protobuf**; sus tres
llamadores están detrás de `isProtobufIndexUrl(...)` (líneas 163, 248, 346) y el cuarto es un *fallback* a
`${baseUrl}/index.pb`. Leí la función y **no leí sus llamadores**. El camino real es `json.decodeFromString` en la
línea 142, exactamente como dijo el mantenedor.

Rectificado en público ([`7497944478`](https://github.com/Kototoro-app/Kototoro/issues/849#issuecomment-7497944478),
2.745 caracteres, leído de vuelta), pedí que se cierre el issue y **no fabriqué una reproducción** para salvarlo.

Regla nueva en P2: **una línea no es una ruta**. Función leída sin llamadores = comportamiento inventado. Es prima
de la del turno anterior («un nombre de workflow no es un conjunto de tests»). Las dos tienen la misma raíz:
**confundir una pieza con el sistema.**

## 3 · Lo que se respondió, con la cifra ajena por delante

- **Kototoro #853**: el mantenedor encontró **57 fallos en 223 tests**, no los 2 que yo reporté, y dijo que no
  había mirado **por qué**. Añadí lo que sí verifiqué: **8 de los 10** fallan en un solo paquete
  (`core/parser/rule`) y los otros dos en `jsonsource` y `network/jsonsource` → son **dos subsistemas**, no diez
  casos sueltos. Y descarté tres causas por él (aserción y mensaje concuerdan en `SecurityValidator.kt:28`;
  `Document extends Element`; `returnDefaultValues true` en `app/build.gradle:223`). **No inventé la causa por
  test.** Retiré mi propuesta de una línea.
- **Kototoro #852**: aceptado su criterio. Sin medición en Android no se cambia un valor por defecto. Ofrecí el PR
  con el alcance exacto que pidió, y avisé de que no usaré mi 23 % en la descripción porque no es medición Android.

## 4 · La herramienta se encontró un defecto a sí misma

Al enganchar `ojo.py` al portero, el portero la puso en rojo **antes** de que yo la saboteara: su autoprueba leía
la foto **real** del disco, así que pasaba sólo mientras no existiera ninguna foto — pasaba por no haber hecho aún
el trabajo. Corregido con ruta temporal.

```
VEREDICTO: armería en pie · 13 comprobaciones · 0 avisos
```

El portero ahora vigila **también las herramientas de la armería**, no sólo las 19 del kit. Hasta hoy una
herramienta nueva podía entrar sin que nadie la probara: el error que corregimos en los demás, cometido en casa.

## 5 · Lo que este turno dice de nosotros

Tres cosas se publicaron y **una se retiró**. La retirada es la que vale: no la detectó ningún control
automático, porque era prosa, no código. La detectó el paso que parecía burocracia —*verificar cada respuesta
recibida*— y que hoy evitó que un error mío siguiera vivo en un repositorio ajeno.

Eso es exactamente lo que el usuario pidió esta noche: no que acertemos siempre, sino que el sistema **detecte
antes de que salga**. Mirar atrás no es el problema; el problema es mirar atrás y creer que el mundo se quedó
quieto esperándonos. El ojo existe para que no vuelva a pasar.
