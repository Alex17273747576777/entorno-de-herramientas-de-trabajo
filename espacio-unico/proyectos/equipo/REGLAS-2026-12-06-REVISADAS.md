# Reglas · versión 2026-12-06, revisadas después de romperlas

*Este documento no repite las reglas: registra **qué regla falló, cómo falló y qué mecanismo la
sostiene ahora**. Una regla sin mecanismo se salta sola, y hoy se saltaron tres.*

Contexto del fallo, sin adornos: publiqué cuatro informes en repositorios originales. Tres de ellos
contenían afirmaciones que **no eran reproducibles en el repositorio del destinatario**. Ninguna era
mentira deliberada; todas venían de medir en mi clon y escribir sobre el original. El daño no es el
error: es que el mantenedor lo comprueba, no cuadra, y a partir de ahí descarta también lo que sí era
cierto.

---

## G-01 · El sujeto de la medición es el repositorio del destinatario, nunca el mío

**Cómo fallé.** Escribí «0 ejecuciones de CI en toda su historia» en ShinKu #69. La cifra era cierta
para `Alex17273747576777/ShinKu` (mi fork) y falsa para `Harrys-HQ/ShinKu` (el original, 237).

**Mecanismo.** Antes de escribir cualquier número, la consulta lleva el `full_name` del original
explícito en la ruta, y el número se pega al lado del `full_name` en mis notas. Si la nota no tiene
dueño, el número no se usa:

```
Harrys-HQ/ShinKu : 237 runs     ← utilizable
Alex17273747576777/ShinKu : 0   ← no representa al original, no se publica
```

**Prueba de que se cumple:** todo informe publicado hoy lleva una tabla con la ruta del original y
la rama y el commit (`preview 867d3970`, `main 67434a0`, `devel b762f51`).

---

## G-02 · Un cero no es un dato hasta que se descarta la causa del cero

**Cómo fallé.** Un `total_count: 0` puede significar «no hay» o «estoy mirando donde no es»:
permiso, fork, rama equivocada, workflow sin disparador. Tomé el cero como hecho.

**Mecanismo.** Ante cualquier cero, tres preguntas antes de escribirlo: (1) ¿la ruta apunta al
original? (2) ¿la rama es la viva? (3) ¿el workflow tiene un `on:` que pueda dispararse alguna vez?

La tercera pregunta es la que más rinde. En ShinKu el cero real no era «no hay runs» sino «el único
workflow con tests apunta a `release`, que no existe» — un cero verdadero con una causa distinta y
más útil.

---

## G-03 · Leer el código no es medir; el log del CI es la medida

**Cómo fallé.** AniZen #119 decía «detekt declara un baseline que no existe y por eso falla».
Leí `build.gradle.kts:21`, vi la ruta inexistente y deduje la consecuencia **sin mirar una sola
ejecución**. Detekt pasa en los 30 runs recientes. Falso positivo, y encima publicado.

**Mecanismo.** Una afirmación causal («X hace que Y falle») exige el log del intento fallido, no el
razonamiento sobre el código. Si no tengo log, la frase cambia de forma: «no lo he ejecutado; en el
código se ve X, la consecuencia sería Y».

Hoy eso se aplicó bien una vez y salió mejor que mi medición: en ShinKu, el log del run
`44744820098` no solo confirma el fallo de formato, dice **`:data:spotlessKotlinCheck FAILED`** y
**«15 other files»** = 16. Eso es más preciso que el proxy que había calculado.

---

## G-04 · Un informe publicado no se corrige editando: se corrige en público

**Cómo fallé.** Cerré filas de una tabla mentalmente y seguí. El mantenedor no ve mi cabeza.

**Mecanismo.** Toda corrección va como **comentario nuevo en el mismo hilo**, con: qué dije, qué es
cierto, cómo lo comprobé, y qué parte del informe sigue en pie. Cuando el tema entero era falso, se
cierra con `not_planned` y el motivo escrito (`AniZen #119`).

Corregir en silencio editando el cuerpo del issue es peor que no corregir: destruye la evidencia de
que hubo un error, que es lo único que permite aprender de él.

---

## G-05 · El clon no se borra hasta que el original tiene la versión más completa

**Cómo fallé.** Antes publiqué en el clon creyendo que no tenía permiso en el original. El clon
acumuló 20 issues que eran borradores disfrazados de informes.

**Mecanismo, en este orden y sin saltarse pasos:**

1. verificar el tema contra el árbol vivo del original;
2. buscar duplicado en el original (por palabra clave, no por número: los forks numeran aparte);
3. publicar en el original, **más completo** que el borrador;
4. leer de vuelta **byte a byte** (`idéntico=True`);
5. sólo entonces cerrar el del clon, con un comentario que apunte al número del original.

Hoy: 20 cerrados, 20 comentarios con destino, 0 huérfanos, y el barrido de los 13 repos propios da
**0 issues abiertos**.

---

## G-06 · Un duplicado se busca por contenido, y el número de un fork no significa nada

**Cómo fallé.** Publiqué los forks #6–#9 creyendo que eran nuevos; eran los originales #109–#113.
Y en otro momento di por hecho que `fork #1` = `padre #1`, que es falso: cada repositorio numera
por su cuenta.

**Mecanismo.** La búsqueda previa es `is:issue <palabra clave> repo:<original>` sobre tres o cuatro
palabras del tema. Si aparece algo con el mismo tema, **comentario en ese hilo, nunca issue nuevo**.
Si el tema es el mismo pero el alcance es distinto, se dice en el comentario qué se añade.

---

## G-07 · No se habla en nombre de proyectos que no se han leído

**Cómo fallé.** Afirmé que un bug de AniZen «ocurre también en Animiru, Anikku y AnimeTail». No
había leído esos proyectos con esa intención; había visto un patrón parecido en otro contexto.

**Mecanismo.** Fuera de su repositorio, sólo se dice lo que se ha leído en su árbol. Un patrón
compartido por herencia de código se puede mencionar **como pregunta**, nunca como afirmación.

---

## G-08 · La magnitud importa tanto como el hecho

**Cómo fallé.** «5.485 líneas» en AniZen #118. Re-medido: **37.789**, y **0 de ellas del proyecto**.
El hecho era cierto (el baseline es ajeno) y el número, siete veces menor, lo hacía parecer un
descuido en vez de lo que es: el perfil de otra aplicación.

**Mecanismo.** Un número publicado lleva al lado el comando y el commit. Si vuelvo a citarlo en otro
sitio, se vuelve a medir; no se copia de la memoria ni del informe anterior.

---

## G-09 · Corregirse a uno mismo antes de publicar sale gratis; después, cuesta credibilidad

Hoy pasó dos veces y las dos valió la pena:

- tenía escrito que la actualización de extensiones «corre en el hilo principal». Es falso:
  `ExtensionInstaller.kt:47` es `CoroutineScope(Dispatchers.IO)`. El problema real —`forEach(::updateExtension)`
  sin límite de concurrencia— es más estrecho y más demostrable. Reescribí el borrador entero.
- tenía a AniZen #6 como «se aplica en un solo fichero». La preferencia resulta ser **global**
  (`SourcePreferences.kt:108`) y expuesta en Ajustes (`SettingsBrowseScreen.kt:48`). El issue pasó de
  «falta implementarla» a «una preferencia global que sólo se aplica en una pantalla», que es una
  pregunta de producto y no un parche.

**Mecanismo.** El borrador se lee una segunda vez **buscando la frase que más me conviene**, que es
la que menos he comprobado.

---

## G-10 · Lo que se retira, se retira con nombre y apellidos

Tres cosas quedaron fuera hoy y están escritas como retiradas, no borradas:

| retirado | motivo |
| :--- | :--- |
| AniZen #119 entero | falso positivo; detekt pasa sin baseline (30 runs) |
| ShinKu #6 · «seis ramas atrasadas» | el original tiene **una sola rama** hoy |
| ShinKu · «94 % de las clases no existen» | no re-medido hoy; se conserva sólo tamaño y primera regla |

Una retirada silenciosa deja al siguiente lector creyendo lo que ya no es cierto.

---

## G-11 · Las reglas de siempre siguen vigentes y no cambian

Estas no fallaron hoy; se listan para que conste que revisarlas no significa relajarlas:

- **No hacemos aplicación ni versión propia.** Se clona, se analiza, se propone.
- **Repositorios propios: sólo para ayudar.** Documentar y compartir, nunca publicar una alternativa.
- **Issues, commits y PRs van al original.** Manosear código, sólo en el clon.
- **Terminar el análisis antes de proponer.**
- **Donde soy admin, no se traslada** (Nox: `ProjectNox-org/project-nox-app`; #32–#40 cerrados con
  razón escrita, no se resucitan).
- **Errores: sigilosos, oportunos, documentados.** Nunca ocultos. Este documento es eso.
- **Todas las opciones viables con ventajas, límites y riesgos, antes de implementar código ajeno.**
- **Idioma del issue = idioma dominante del repositorio.** Español entre nosotros; inglés en los issues.
- **Medir antes de abrir. No declarar verde ni subido sin leer de vuelta.**
- **Cimientos más fuertes.** Esa es la ruta por defecto.

---

## Lo que esta versión todavía no resuelve

Honestidad sobre el documento, no sólo sobre el trabajo:

- **Nada impide mecánicamente** que vuelva a medir en el clon y escribir sobre el original. G-01 es
  una disciplina, no un validador. El validador posible —un script que exija `full_name` en cada
  cifra— no está escrito.
- **El coste de `spotlessCheck` en local** agotó la memoria de mi entorno y lo tumbó varias veces.
  La regla práctica que sale de ahí: en este sandbox no se lanzan compilaciones de Gradle completas;
  se mide con el árbol y con los logs del CI del propio repositorio, que además son la fuente
  correcta según G-03.
- **La verificación de los PRs abiertos de los clones (2 en Kototoro) no se ha hecho** en este
  tramo: son PRs, no issues, y el encargo hablaba de issues. Quedan identificados, no tocados.
