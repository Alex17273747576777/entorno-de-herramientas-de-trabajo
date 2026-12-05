# REGLAS FORTALECIDAS · lo que este bloque cambió en cómo trabajo

*2026-12-03. Las reglas de `la-bandita-archivo` no se reescriben: se cumplen. Lo que cambia aquí es
**cómo se hacen cumplir**, porque una regla sin mecanismo se salta sola.*

---

## R-1 · El escaneo previo deja de ser intención y pasa a ser comando

**Antes:** «escanear todo detenidamente antes de empezar» dependía de que yo me acordara, y cada
reinicio del entorno obligaba a reconstruir el panorama de memoria. Cinco reinicios, cinco
reconstrucciones, y en una de ellas el SDK de 100 MB acabó dentro de `/home/user`.

**Ahora:** `python3 porton.py` mide seis cosas (caja de entrega, taller, JDK, plataformas del SDK,
claves, salud de las habilidades), imprime **VEREDICTO** y guarda línea base para comparar con el
turno anterior.

**Por qué importa más de lo que parece:** el veredicto tiene tres estados —`LISTO`, `LISTO CON AVISOS`,
`BLOQUEADO`— y devuelve código 0/1/2. Los avisos **no impiden medir**; los bloqueos sí. Distinguirlos
evita el error simétrico: tratarlo todo como urgente (y no avanzar nunca) o tratarlo todo como
aceptable (y medir sobre un entorno roto).

---

## R-2 · Ningún cero es un éxito hasta que la salida lo dice

`python3 test_guard.py` devolvía **0 y no ejecutaba nada**. La regla queda así:

> **Un runner que no declara cuántas pruebas ejecutó no ha verificado nada.**

Vale para pytest (`N passed`), Gradle (`BUILD SUCCESSFUL`) y para mis propios scripts (`N comprobaciones`).
`verificar.py` lo exige por máquina.

---

## R-3 · Una autoprueba no puede depender de que el error siga existiendo

Encontrado y corregido **dentro de este mismo bloque**, y es la regla más fina de todas.

La autoprueba de `verificar.py` reproducía el antipatrón ejecutando el `test_guard.py` roto. Al
arreglarlo, la autoprueba se puso en rojo. El fallo no era de la prueba: era de su **diseño**.

> **Una prueba que depende del defecto se rompe al arreglarlo. Debe fabricar su propio caso.**

Es la misma trampa que una prueba que valida el árbol actual en vez de la regla. Se reescribió para
crear el antipatrón en un fichero temporal.

---

## R-4 · Medido contra la fuente, no contra mi modelo mental

Cuatro intentos hizo falta para que el script dijera cuánto swap hay:

| Supuse | Realidad |
|---|---|
| `swapon` estaba en el `PATH` | No está: hay que llamar a `/sbin/swapon` |
| su ausencia era un fallo bloqueante | El swap estaba activo (8 GB) y el script seguía como si nada |
| la columna `Size` venía en KB | Viene **ya formateada** (`8G`) |
| dividir entre 1024 daba GB | Dividía texto y daba 0 |

> **Cuando un número sale absurdo, el error casi nunca está en el número: está en la unidad,
> en la ruta o en el nombre del campo.** Se comprueba contra la fuente (`/proc/swaps`), no ajustando
> el cálculo hasta que cuadre.

La misma lección, ya medida antes: JitPack devolvía `status: none` y la tentación era «artefacto
roto»; era **mi URL mal construida** (`com.github.usuario.REPO:artefacto` → el repo es
`com.github.usuario/REPO`).

---

## R-5 · Cada error propio cierra con una herramienta, no con una nota

Regla de proceso para no volver a las mismas piedras:

> **Si una tarea se ha hecho dos veces a mano, la tercera es un script con `--autoprueba`
> registrado en `habilidades.py`.**

Así nacieron en este bloque `escanear.py`, `verificar.py`, `espejar.py`, `habilidades.py` y `porton.py`.
Y `habilidades.py` avergüenza: marca en **PAPEL** toda habilidad sin código que la cumpla, para que la
deuda se vea en vez de olvidarse. Hoy: **7 medidas, 1 en papel** (H-N06, capturas: sin emulador aquí,
se declara).

---

## R-6 · Los espejos tienen usuarios distintos, y eso no es un token roto

```
Codeberg   Alex1727374757677    (13 dígitos)
GitLab     Alex17273747576777   (14 dígitos)
GitHub     Alex17273747576777   (14 dígitos)
```

Durante turnos, GitLab apareció como «sin verificar» y luego dio 404: no era el token, eran **dos
cosas mías** — el usuario equivocado en Codeberg y la ruta sin codificar (`%2F`) en GitLab.

> **Un 404 en una forja se contrasta con un `GET` de la lista de proyectos antes de tocar el token.**

---

## R-7 · Lo que el entorno no puede hacer, se dice; no se disimula

- **H-N06 (capturas distintas):** necesita emulador; sin KVM aquí, no se hace. Va a CI o no se hace.
- **El taller se borra en cada reinicio:** el portón lo reconstruye en ~10 s, pero un build de 29 min
  no sobrevive. Por eso **cada bloque cierra subiendo sus artefactos**, no dejándolos en el taller.

---

## Panel de cumplimiento

| Regla | Mecanismo | Estado |
|---|---|---|
| R-1 escaneo previo | `porton.py` + `escanear.py` | MEDIDA |
| R-2 ningún cero es éxito | `verificar.py` | MEDIDA |
| R-3 autoprueba independiente | `verificar.py` (caso fabricado) | MEDIDA |
| R-4 medir contra la fuente | aplicado a swap y a JitPack | MEDIDA |
| R-5 error → herramienta | `habilidades.py` | MEDIDA |
| R-6 espejos con usuario propio | `espejar.py` | MEDIDA |
| R-7 decir lo que no se puede | este documento | CUMPLIDA |

---

# R-9 · Un medidor que encuentra el desastre que busca, se prueba primero

**Añadida el 2026-12-03, al medir ShinKu.** No es teoría: pasó dos veces en el mismo turno.

## El caso

`verificar_perfil.py` debía responder «¿el baseline-prof.txt apunta a clases que existen?». Devolvió
**100 % de peso muerto en ShinKu**. Y el mismo comando, contra **Komikku**, devolvió… también 100 %. Cuando
el original sale tan mal como el fork, no hay hallazgo: hay un defecto del medidor.

Dos capas, las dos invisibles a simple vista:

1. Comparaba `tachiyomi/core/preference/Preference` (ruta con barras) contra FQN con puntos.
2. Filtraba las líneas por `startswith("L")`, y las reglas reales empiezan por **`HSPL`**. Estaba leyendo
   un tercio del fichero y **afirmando sobre el todo**.

Las dos las cazó la **autoprueba**, con un caso fabricado donde el resultado era conocido. Yo no las vi.
El dato corregido —**6 % vivo en ShinKu frente a 59 % en Komikku**— salió después, y ese sí es un hallazgo.

## Y un control negativo más, del mismo turno

Intenté medir «imports desordenados» como causa raíz de que `spotlessCheck` fallara: 86 % en ShinKu.
Control contra Komikku: **75 %**. El medidor no distinguía defecto de herencia → **cifra retirada**, y en el
informe consta como retirada. Una cifra retirada a tiempo vale más que una publicada con suerte.

## La regla

> **Antes de creer una cifra, se ejecuta la herramienta contra el caso donde el resultado se conoce.**
> Si el medidor señala un desastre en el original y en el fork por igual, el desastre está en el medidor.
> Y si el control negativo sale alto, **la cifra no se publica: se retira y se dice**.

## Mecanismo

- `comparar.py --autoprueba` → 3 comprobaciones (marca un riesgo conocido, no cuenta comentarios, lee
  `compileSdk` de las dos convenciones).
- `verificar_perfil.py --autoprueba` → 3 comprobaciones (una clase viva, una interna, una fantasma).
- **Obligatorio medir contra el original**, no solo contra el fork: el original es el control negativo.

| Regla | Mecanismo | Estado |
|---|---|---|
| R-9 un medidor se prueba primero | `--autoprueba` + control negativo contra el original | MEDIDA (2 casos en un turno) |

---

# G24 · Qué es un issue que aporta (regla de oro del trabajo en repos ajenos)

> **Nota del 2026-12-05:** el alcance de esta regla queda **acotado por G33** (toda la producción y el
> desarrollo dentro de los repositorios) y su forma de publicarse, por **G32** (silencio total). Las tres se
> leen juntas: G24 dice *si*, G33 dice *dónde*, G32 dice *cómo*.

**Escrita el 2026-12-04, a petición expresa, y con el texto de la regla tal como debe leerse.**

## El texto de la ley

> **Lo importante es seguir probando cada componente del proyecto y, cuando se termine la primera fase,
> abrir los issues correspondientes en el repositorio de GitHub**, puesto que —si bien no es estrictamente
> prohibido en sí mismo abrir issues en proyectos ajenos— **es importante recordar que la regla G24
> específica menciona únicamente aquellos issues que son considerados ruidosos o que resultarían en una
> pérdida de tiempo o recursos innecesarios**.
>
> En términos generales, la regla trata de **evitar abrir issues que no añaden información valiosa al
> proyecto**, ya sea porque no están bien definidos o no aportan directamente una solución al problema,
> **incluyendo también aquellos que simplemente expresan molestia sin un análisis profundo del error o
> sin un plan de acción viable a largo plazo**, especialmente aquellos donde se busca un desarrollo
> inmediato **sin una visión clara del recorrido futuro o sin un mecanismo de depuración efectivo que
> permita identificar la causa raíz del problema correctamente**.
>
> En igual con las **sugerencias de opciones para desarrollar nuevas características o incluso la
> optimización y reporte de errores**, etcétera.

## Lo que G24 NO dice (para no volver a equivocarse)

- **No prohíbe abrir issues en repos ajenos.** Durante un turno se leyó como prohibición y se dejaron de
  abrir cinco issues que sí aportaban. Esto se corrige aquí.
- **No exige permiso del dueño** para reportar un defecto medido.
- **No es un trámite**: es un filtro de calidad.

## La compuerta: cuatro cosas o no se abre

Un issue en un repo ajeno **solo sale si trae las cuatro**. Está codificado y no depende de la memoria:

| # | requisito | sin él, el issue es… |
|---|---|---|
| 1 | **Cómo se reproduce** (comando copiable, versión/commit) | irreproducible → ruido |
| 2 | **Por qué pasa** — causa raíz localizada (fichero:línea), no síntoma | «no funciona» → ruido |
| 3 | **Cómo se verifica que quedó arreglado** (criterio medible) | no se puede cerrar → ruido |
| 4 | **Qué NO se pide** (alcance negativo, para no generar trabajo de más) | petición abierta → ruido |

Y nunca se abre un issue que:
- pida desarrollo inmediato sin recorrido futuro;
- exprese molestia sin análisis;
- repita algo ya reportado (se comprueba antes con la API: `state=all`);
- sea una idea sin plan de depuración.

## Mecanismo (medido, no declarado)

```
habilidades/kit/abrir_issues.py     # valida las 4 secciones antes de publicar
  --seco      -> enseña lo que haría, no toca nada
  --listar    -> comprueba si ya existe (state=all), para no duplicar
```

Salida real del 2026-12-04 sobre ShinKu:

```
$ python3 abrir_issues_shinku.py --seco
  OK  issue-1-ci-sin-tests.md (3094 B, 3 bloques de código)
  OK  issue-2-perfil-muerto.md (4950 B, 6 bloques de código)
  OK  issue-3-spotless.md (3520 B, 7 bloques de código)
  OK  issue-4-paquetes.md (4679 B, 3 bloques de código)
  OK  issue-5-modulos-sin-tests.md (4439 B, 1 bloques de código)
  5/5 listos
```

Cada uno de los cinco trae reproducción, causa con fichero:línea, criterio de verificación y alcance
negativo. Y se leyeron de vuelta por API ("5 issues abiertos"), no se declararon.

## Lo que enseñó el primer uso

1. **`has_issues: false` en los forks.** Hay que `PATCH {"has_issues":true}` (con permiso de admin) antes
   del primero; si no, la API responde `410 Gone`, que parece un token roto y no lo es.
2. **Leer de vuelta con cuidado.** Una vez se dijo «4 issues» porque se pidió `state=open&per_page=20` y se
   comparó con otra respuesta paginada. Se verifica **número a número**, no por lista.
3. **La fase primero.** Los cinco issues salieron *después* de medir los 12 módulos, y por eso el #5
   (9 módulos sin tests) existe: sin la fase habría sido una impresión, no un dato.

| Regla | Mecanismo | Estado |
|---|---|---|
| G24 solo issues que aportan | `abrir_issues.py` con 4 compuertas + `--listar` anti-duplicado | **MEDIDA** (5/5 válidos, 5 abiertos y verificados) |

---

# G25 · Ante una duda, cuestionario; nunca adivinar (regate del 2026-12-04)

> «Cuando tengas una cuestión que discutir, en vez de adivinar ponlo como cuestionario a llenar; eso
> también es parte de las reglas.» — instrucción del usuario, 2026-12-04.

## La ley

Cuando el trabajo llega a un punto donde hay **dos o más caminos razonables** y elegir uno cambia el
resultado, **no se elige**. Se hace esto:

1. **Se entrega un cuestionario** con las opciones, cada una con su consecuencia escrita.
2. **No se bloquea el trabajo**: se sigue con todo lo demás, y el cuestionario queda esperando.
3. Cuando llega la respuesta, se aplica y se anota en las reglas si cambió el método.

Un cuestionario es una **entrega**, no una pausa. Adivinar es lo que no se hace.

## Cómo se escribe (cinco reglas)

- **Preguntas numeradas, una decisión por pregunta.** Si una pregunta necesita dos respuestas, son dos.
- **Opciones concretas**, no «¿qué prefieres?». Cada opción con su coste: «A cuesta X, B cuesta Y».
- **Siempre una opción «ninguna de estas»** implícita: la última pregunta es libre.
- **Sin preguntas cuya respuesta ya esté en el repositorio.** Si se puede medir, se mide; no se pregunta
  lo que el código ya dice.
- **Con el trabajo a la vista**: el cuestionario dice qué se está haciendo mientras tanto.

## Dónde vive el cuestionario

En el entregable del turno (un `.md` en `espacio-unico/proyectos/<repo>/`), no solo en el chat: un
cuestionario que se pierde en el chat no se contesta nunca.

Ejemplo real de este mismo día: `espacio-unico/proyectos/shinku/PLAN-SHINKU-2026-12-04.md` §5, cuatro
preguntas con su coste, mientras se seguía midiendo y se abría el issue #6 de ShinKu.

## Lo que G25 NO dice

- **No autoriza a parar.** El cuestionario no es una excusa para dejar de trabajar: es un pendiente en
  paralelo.
- **No convierte en pregunta lo que se puede verificar.** Antes de preguntar, `grep`, `git log`, la API.
  Preguntar lo medible es otra forma de gastar el turno.
- **No es para detalles sin consecuencia.** Si las dos opciones dan el mismo resultado, no hay pregunta.

| Regla | Mecanismo | Estado |
|---|---|---|
| G25 duda → cuestionario, no adivinar | §5 de `PLAN-SHINKU-2026-12-04.md` + esta sección | **APLICADA** (1 cuestionario de 4 preguntas entregado, trabajo sin parar) |

---

# G26 · Reanudación exacta: el turno se abre leyendo el punto de control, no adivinando

> Regla pedida el 2026-12-04, después de que un turno se quedara sin margen de llamadas a mitad de una
> compilación de 28 minutos y del lanzamiento de un run de CI. Palabras del usuario: *«enviar un mensaje al
> agente para que continúe exactamente desde el mismo punto donde se interrumpió… y por si acaso no hubieras
> guardado el progreso en la nube, asegurarte de que las variables y el entorno se encuentran completamente
> inicializados y listos antes de seguir»*.

## La ley, en tres pasos y en este orden

1. **Antes de trabajar, comprobar el terreno.** Un turno nuevo **no** empieza ejecutando la tarea: empieza
   verificando que el terreno es el que se cree. Se hace con un solo comando, no de memoria:

   ```
   python3 /home/user/habilidades/kit/reanudar.py
   ```

   Dice, medido y no supuesto: reloj, RAM y disco, SDK (y si `android-37` está enlazado), `gradle-home`,
   tokens, qué clones del taller siguen vivos y **en qué commit**, qué procesos siguen corriendo y cuál fue
   el último bloque subido a la nube.

2. **Reanudar exactamente donde se cortó.** El punto de control
   (`espacio-unico/proyectos/equipo/PUNTO-DE-CONTROL.json`) guarda `donde` y `pendientes`. Se escriben con:

   ```
   python3 reanudar.py --escribir --donde "<en qué punto exacto estoy>" \
       --pendiente "<lo siguiente>" --pendiente "<lo de después>"
   ```

3. **Aprovechar lo que sigue vivo.** Un build o un run que quedó en marcha **se lee**, no se relanza. El
   comando lo dice explícitamente: `↑ APROVECHAR: es trabajo del turno anterior, no relanzar lo mismo`.

## Por qué el orden importa (lo que costó aprenderlo)

- `/var/tmp` **se borra en cada reinicio de contexto**: taller, SDK y caché de Gradle desaparecen con la caja
  intacta. Si se lanza una compilación sin comprobarlo, se descubre a los 8 minutos.
- El SDK instala `platforms/android-37.0` y AGP busca `android-37`: sin el enlace, todo build muere en
  «Failed to find target with hash string 'android-37'». Eso **ya costó un build de 8m 23s**.
- Un proceso `kotlin-compiler` de 1,4 GB sobrevive al turno: relanzarlo duplica la memoria en una máquina de
  1.982 MB y hace fallar las dos cosas.

## Lo que G26 NO dice

- **No es un ritual**: si el comando confirma que todo está en pie, se sigue trabajando sin más ceremonia.
- **No sustituye a subir a la nube**: el paso 1 comprueba si el progreso está guardado; si no lo está, se
  guarda **antes** de seguir, no después.
- **No obliga a inventar un punto de control** cuando no hay nada pendiente: si el trabajo terminó, el
  fichero lo dice y se cierra.

| Regla | Mecanismo | Estado |
|---|---|---|
| G26 reanudación exacta | `habilidades/kit/reanudar.py` + `PUNTO-DE-CONTROL.json` | **MEDIDA** (detectó un proceso vivo de 1,4 GB y 5/5 clones intactos al abrir el turno) |

---

# G28 · Una cifra no viaja sin su repo, su comando y su ruta absoluta

> Nació de un error cometido y publicado el 2026-12-04: en el mismo turno se midieron ShinKu y AniZen, y el
> «142 tests de `:app`» de ShinKu **se publicó como si fuera de AniZen** (que tiene 29). Se corrigió en el
> issue con un segundo comentario, no borrando el primero.

## La ley

Toda cifra que se publique —en un issue, en un informe, en una regla— viaja **con tres cosas pegadas**:

1. **El repositorio**, escrito (`Alex17273747576777/AniZen`, no «el proyecto»).
2. **El comando exacto**, copiable, con la **ruta absoluta** dentro.
3. **La unidad y el método**: «29 `@Test` contados en fuentes» ≠ «29 tests ejecutados en el XML».

```
bien:  grep -rho "@Test" --include=*.kt /var/tmp/taller/AniZen/app/src/test | wc -l   → 29
mal:   «142 tests»
```

## Por qué (lo que costó)

Dos repos, la misma métrica, el mismo día, el mismo tipo de ruta (`app/src/test`). El número del primero se
quedó en la cabeza y salió en el issue del segundo. **No fue un error de cálculo: fue un error de etiqueta**,
y por eso no lo detecta ninguna comprobación aritmética.

## La corrección se publica, no se borra

Cuando una cifra ya publicada resulta falsa, **se añade un comentario de corrección que dice qué se dijo
mal, cuál es el número bueno y con qué comando se obtiene**. No se edita el comentario viejo para que no
quede rastro: el rastro es la prueba de que el método funciona.

## Lo que G28 NO dice

- **No prohíbe medir dos repos en el mismo turno**: prohíbe publicar sin etiqueta.
- **No pide un párrafo de metodología** por cada número: pide el comando y el repo, nada más.
- **No convierte en sospechosa toda cifra**: una cifra con su comando se comprueba en un segundo y deja de
  ser opinión.

| Regla | Mecanismo | Estado |
|---|---|---|
| G28 cifra con repo + comando + ruta | comentario de corrección en AniZen #1 (#issuecomment-7417301340) | **APLICADA** (el error se detectó y se publicó corregido el mismo turno) |

---

# G32 · Silencio total en espacio ajeno: ni un ruido, dentro o fuera del repositorio

**Escrita el 2026-12-05, a petición expresa y por segunda vez.** La primera vez se comunicó y no quedó
escrita; ese es exactamente el fallo que esta regla corrige.

## El texto de la ley

> **Queda terminantemente prohibida cualquier emisión de sonido, interrupción, notificación o perturbación
> de cualquier tipo —tanto dentro del propio repositorio como fuera de él, en espacios comunes, en
> conversaciones compartidas o en organizaciones externas.** No hay excepciones por «es solo un aviso», ni
> por «lo pide una herramienta», ni por «es más rápido así».

## Qué cuenta como ruido (lista cerrada, para que no haya interpretación)

| cuenta como ruido | por qué |
|---|---|
| un comentario que solo expresa molestia, prisa o «esto no funciona» | no añade información; ya lo cubría G24 |
| un comentario de estado («sigo trabajando», «voy a mirar») | interrumpe sin aportar |
| abrir un issue o PR que luego hay que editar para que tenga sentido | el aviso de edición es la interrupción |
| `@`-menciones a personas o equipos para pedir atención | reclama el tiempo de otro |
| reabrir, comentar o cerrar sin una medición nueva detrás | el hilo se mueve sin cambiar de estado |
| cualquier notificación automática provocada por el trabajo (webhooks, bots, subidas parciales) | el ruido también lo genera mi herramienta |
| sonido, audio, voz o cualquier salida sonora en un espacio compartido | literal y sin metáfora |

## Los dos filtros, y no hay un tercero

1. **G24** decide *si* el issue merece existir (cuatro compuertas, medido).
2. **G32** decide *cuándo y cómo* aparece: **una vez, completo, y en silencio**.

Un issue que pasa G24 pero se publica en tres tandas, o se corrige cuatro veces, **sigue siendo ruido** aunque
su contenido sea bueno. La forma de evitarlo está medidá: se redacta entero en el taller, se valida, y se
publica de una vez — como se hizo con los cinco de Nox, que llevan dos días listos sin que nadie haya visto
una notificación.

## Lo que G32 NO dice

- **No prohíbe publicar en repos ajenos.** Prohíbe hacerlo con ruido. G24 sigue siendo el filtro de calidad.
- **No prohíbe corregir un dato falso.** G28 obliga a corregir en un comentario; eso no es ruido, es reparación.
- **No es cuestión de tono.** Un comentario amabilísimo y vacío es ruido; uno seco con la línea exacta no lo es.

| Regla | Mecanismo | Estado |
|---|---|---|
| G32 silencio en espacio ajeno | esta sección + `NOX/issues/00-INDICE.md` (5 issues redactados y no publicados) | **ESCRITA** (aplicada en la práctica: 0 notificaciones emitidas en 2 días de trabajo sobre Nox) |

---

# G33 · Toda la producción y el desarrollo, dentro de los repositorios

**Sustituye y acota la parte «abierta» de G24**, por decisión expresa del 2026-12-05.

## El texto de la ley

> **La producción y el desarrollo se centralizan en los repositorios correspondientes.** El taller local y
> los documentos sueltos dejan de ser el sitio donde vive el trabajo: son el sitio donde se **prepara** y se
> **verifica**. Lo que no esté en su repositorio no existe como entrega.

## Qué cambia respecto de G24

| antes (G24 sola) | ahora (G33) |
|---|---|
| un issue en repo ajeno era posible si pasaba las cuatro compuertas | **sigue siéndolo**, pero el trabajo que lo sostiene vive en el repo del proyecto, no en documentos sueltos |
| los borradores podían quedarse en el taller indefinidamente | el taller es tránsito: lo que dure más de un turno va al repo |
| no había sitio único de verdad | cada proyecto tiene **un** repositorio de referencia, y allí van issues, PRs, notas técnicas y actas que le afecten |

## Cómo se cumple, en concreto

1. **Un proyecto, un sitio.** Kototoro: su repo. Nox: sus issues redactados en el repo de trabajo, no en el
   chat. Si no hay permiso de escritura, se dice y se entrega en el repo propio, nunca disperso.
2. **El taller es efímero por diseño** (G26 ya lo dice: `/var/tmp` amanece vacío). Por eso lo que se produzca
   allí se sube al repo **en el mismo turno**.
3. **Nada de entregas por chat.** El chat sirve para decidir; la entrega tiene ruta y tamaño verificado.

## Lo que G33 NO dice

- **No prohíbe trabajar en forks** ni en documentos de preparación.
- **No exige publicar en repos ajenos sin permiso**: donde no hay escritura, se entrega en el propio.
- **No cambia el orden de trabajo** fijado (Kototoro → Kisara → Komikku → ShinKu → AniZen → Nox).

| Regla | Mecanismo | Estado |
|---|---|---|
| G33 producción dentro de los repos | esta sección + `espejar.py` (tres forjas) + `subir_bloque.py` | **ESCRITA** |

---

# G34 · El entorno se reconstruye, no se hereda — y se mide lo que cuesta

**Fecha:** 2026-12-05 · **Origen:** encargo del usuario («gestionar el SDK, el JDK y la caché activos, para
reconstruir el entorno más amplio, estructurado y rápido») + G26 (el sandbox no conserva nada) + la medición
de esta sesión.

## El hecho que la provoca

G26 ya decía que `/var/tmp` amanece vacío. Lo que faltaba era el número: en la sesión del 2026-12-05 el
entorno se montó **cuatro veces** con resultados distintos.

| intento | SDK en disco | plataformas | qué falló |
|---|---|---|---|
| montaje de la madrugada | 780 MB | 36, 37.2 | nada, pero se perdió al cambiar de sesión |
| primer turno de esta sesión | 3,3 GB | 36, 37.0, 37.1, 37.2 | AGP instaló 37.0 y 37.1 por su cuenta al compilar |
| restauración desde caché (primera versión) | 780 MB | 36, 37.2 | **restauró `/var/tmp/sdk`, no `/var/tmp/android-sdk`** |

La tercera línea es la que importa: la restauración **decía «restaurada»** y el SDK no estaba donde se busca.
Un entorno que se monta distinto cada vez produce fallos que no se parecen a los fallos de verdad, y eso ya
costó medio turno en la ronda 5 (el `LC_ALL=POSIX` parecía un fallo de los tests).

## La regla

> **El entorno de ejecución no se hereda: se reconstruye desde una descripción escrita, se verifica antes de
> usarlo y se mide lo que tarda y pesa.** Ninguna compilación empieza sin que `entorno.py --verificar` diga
> que el entorno sirve.

## Las tres piezas, y dónde viven

1. **Descripción con capas y huellas** (`habilidades/kit/entorno.py`). Cada capa —`sdk`, `gradle-home`,
   `clones`— tiene una huella `sha256` de sus ficheros de definición **y de lo que tiene instalado**. Si la
   huella del almacén coincide, la capa se restaura empaquetada; si no, se reconstruye y se vuelve a empaquetar.
   Una capa sin ficheros que la definan (los clones) no se empaqueta: se reconstruye con `git`, que es más
   rápido (8,9 s Kototoro) y no engorda el almacén.
2. **Verificación antes de compilar** (`entorno.py --verificar`, sale con código 0/1). Comprueba java 21, las
   plataformas 36 y 37.2, los build-tools 36 y 37, el locale UTF-8, la caché de Gradle, el disco libre (mínimo
   6 G: una compilación de `:app` necesita ~5 G temporales) y el swap. Devuelve una lista de fallos con el
   motivo, no un «fallo de red» genérico.
3. **Perfil de memoria con una sola fuente** (`entorno.py --perfil`). `montar_entorno.sh` ya no escribe
   `gradle.properties` por su cuenta: lo hace `entorno.py`, con `Xmx` calculado (60 % de la RAM, mínimo
   1600m, máximo 2500m) y comentado con la medición que lo justifica.

## Los números medidos (2026-12-05, sandbox de 1,9 GB de RAM y 25 G de disco)

| operación | tiempo | peso |
|---|---|---|
| montaje completo desde cero (`montar_entorno.sh`) | **13,5 s** | SDK 780 MB |
| empaquetar la capa del SDK (`--guardar`) | **65 s** | tar 391 MB |
| restaurar la capa del SDK (`--restaurar`) | **9 s** | 780 MB en su sitio |
| `git clone --depth 1` de Kototoro (`clonar.py`) | **8,9 s** | 359 MB |
| `git clone --depth 1` de ShinKu / AniZen | 3,4 s / 1,6 s | 113 MB / 36 MB |
| caché de Gradle tras compilar `:app` | — | **6,2–3,5 G** (crece con los plugins) |
| `:app:compileDebugKotlin` en frío | **~19–30 min** | — |

**Conclusión operativa:** el SDK y los clones **no** son el cuello de botella (segundos). El cuello de botella
es la **caché de Gradle** (3,5–6,2 G, se descarga entera) y la **compilación en frío** de `:app` (~20–30 min).
Por eso la caché es la única capa que merece viajar: 391 MB comprimidos por 9 s de restauración frente a
6 G de descarga y 20 min de compilación no tiene discusión en un sandbox con 25 G de disco.

## Lo que G34 obliga, en concreto

1. **Antes de compilar:** `python3 habilidades/kit/entorno.py --verificar` (0 = adelante, 1 = montar primero).
2. **Al terminar una compilación larga:** si va a haber otra en el mismo turno, `--guardar` la caché; si es el
   final del turno, decir en el informe cuánto pesa y qué se borró, para que el siguiente sepa qué esperar.
3. **Antes de una suite grande:** borrar `*/build`, `build` y `.gradle` del repositorio y los `transforms` de la
   caché (medido en la ronda 5: sin eso, `:app` de Nox murió a los 27 min con *No space left on device*).
4. **Nada de instalar herramientas «por si acaso»:** cada capa se añade con su motivo y su medición.
5. **El JDK se elige por ruta, no por `PATH`:** en este sandbox `java` a secas es el 11 del sistema; el
   proyecto compila con 21 (`/usr/lib/jvm/java-21-openjdk-amd64`).

## Lo que G34 NO dice

- **No obliga a cachear los clones**: son reconstruibles en segundos.
- **No autoriza a tocar `/home/user` con artefactos del entorno**: la caja de entrega tiene 128 MB / 10.000
  ficheros; el SDK y la caché viven en `/var/tmp`.
- **No sustituye a G26**: la reconstrucción es la respuesta a que `/var/tmp` sea volátil, no una excepción.

| Regla | Mecanismo | Estado |
|---|---|---|
| G34 el entorno se reconstruye y se mide | `entorno.py` (`--verificar`, `--capas`, `--guardar`, `--restaurar`, `--perfil`) + `clonar.py` + `montar_entorno.sh` | **ESCRITA Y MEDIDA** |
