# El ojo multi paralelo · primer módulo en pie

**Fecha:** 2026-12-07 · **Fichero:** `armeria/herramientas/ojo.py` · **Estado:** verificado por el portero
(**13 comprobaciones, 0 avisos**), 8 comprobaciones de autoprueba, todas con control negativo.

## Por qué existe

Estaba revisando las 110 issues abiertas una por una. Mientras las revisaba, el mundo se movió: cuando volví a
mirar, había **92**, 18 se habían cerrado y 3 habían recibido respuesta. Uno de los cerrados era el hilo más
importante (ShinKu #46). No me enteré por mirar; me enteré de casualidad.

Un censo es una fotografía. `ojo.py` es el revelado continuo: guarda la foto del pasado, saca la de ahora y dice
**exactamente qué se movió**, sin volver a leer lo que no cambió.

## Qué hace hoy, y qué no

| hace | no hace |
| :--- | :--- |
| `--sellar`: guarda el censo como «lo que sabíamos» | no decide qué es un error (eso es P2, no un script) |
| `--ver`: compara y lista nuevas, cerradas y movidas | no relee lo que no cambió |
| distingue «tocada la hora» de «contenido nuevo» | no cuenta una actualización de hora como cambio |

Esa última fila es la que hace útil la herramienta. Si una simple actualización de hora contara como cambio,
obligaría a releer las 92 y no serviría de nada: sería ruido con formato de señal.

## La primera medida que dio

```
foto vieja: 110 issues (tomada antes de este turno)
antes: 110 · ahora: 92
nuevas  : 0
cerradas: 18
movidas : 3 (con comentario nuevo o título editado)
```

**Entre las cerradas: `Harrys-HQ/ShinKu#46`, cerrado por el mantenedor como *Not planned***, explicando que no
pudo reproducir la falla de restauración en segundo plano y que `2.8.6` ya incluye las mejoras. Ese hilo tenía una
pregunta mía pendiente y llevaba días abierto. Habría seguido esperando una respuesta que ya existía.

## El defecto que la herramienta se encontró a sí misma

Al engancharla al portero, el portero la puso en rojo **antes** de que yo la saboteara. Causa: su autoprueba leía
la foto **real** del disco. Pasaba sólo mientras no existiera ninguna foto — es decir, pasaba por no haber hecho
todavía el trabajo. En cuanto sellé la foto, la prueba intentó salir a la red con un token vacío y falló.

Corregido: la prueba usa una ruta temporal. **Una prueba que depende del estado del disco no es una prueba.**

## Lo que queda para las siguientes iteraciones (dicho, no escondido)

- **Buscador de recursos nuevos**: repositorios, herramientas y comunidades que no conocemos. Hoy no existe.
- **Comparador de analítica** entre repos, ramas y generaciones. Hoy sólo hay conteos de issues del censo.
- **Ejecutores en paralelo**: hoy se ejecuta de uno en uno. Dos a la vez ya duplicaría el ritmo de verificación.
- **Catálogo adaptativo por contexto**: hoy la clasificación es una tabla fija de claves (`revisar_issues.py`).
  Adaptarla al contexto de cada repositorio —sus plantillas, su idioma, sus etiquetas— es el siguiente escalón.
- **Parámetros que evolucionan**: hoy ninguna herramienta aprende de sus interacciones. Es la pieza más difícil
  y la que más cuidado exige: una herramienta que «aprende» sin control es una herramienta que se desvía sola.

Se harán en ese orden, cada una con su autoprueba y su control negativo antes de usarse. Una herramienta que no
sabe fallar no entra en la armería, por muy nueva que sea.


---

## Módulo 2 · AVISAR (añadido el mismo día)

**`ojo.py --avisar`**: recorre las issues abiertas y responde a la única pregunta que
importa — **¿me toca hablar a mí, o espero?** Si el último comentario no es mío, el hilo espera algo de mí.
Si el último es mío, espero yo, y esperar no es trabajar.

Primera medida real: **92 abiertas · 8 esperan algo de mí · 21 espero yo**.

Entre las 8 hay una que llevaba **desde 2025-08-02** esperando (Animetail #306, y el que esperaba era un bot de
GitHub Actions ofreciendo un PR, no una persona). Sin esta herramienta, «quedan 17 hilos» era un número que yo
llevaba a mano y que ya estaba mal: los hilos que esperan respuesta **humana** son pocos y están identificados.

Autoprueba: 4 comprobaciones sin red (se sustituye la función que habla con GitHub), con tres controles negativos,
incluido el que más importa — **que no diga «me toca» cuando el último comentario es mío**, porque eso fabricaría
trabajo falso. Sabotear esa línea pone el portero en rojo (`1 fallos`), comprobado.

### Por qué este módulo va antes que el buscador de recursos

El encargo pedía seguir con los 17 hilos. Antes de recorrerlos uno por uno había que saber **cuáles esperan
realmente algo de mí**, y ese dato no lo tenía: lo tenía contado a mano. Medir primero, recorrer después. El
buscador de recursos nuevos es el siguiente y es el único de los módulos que necesita salir del censo propio.

---

# Módulo 3 · CORREO — el segundo ojo, y el día que el censo se quedó solo

**Añadido:** 2026-12-07, noche · **Fichero:** `armeria/herramientas/correo.py` (9.605 B,
sha256 de contenido `469b5ae3…`) · **Estado:** 10 controles de autoprueba, todos PASA;
el portero lo ejecuta en cada pasada (**14 comprobaciones · 1 aviso**, y el aviso es información).

## El fallo, contado como se descubrió

No lo encontró una intuición: lo encontró rellenar una tabla. Al inventariar los 13 conectores
encendidos, Gmail apareció con **31 notificaciones de GitHub en 14 días** y **0 etiquetas propias**.
La pregunta siguiente era obvia y no la había hecho nunca: *¿están esos hilos en el censo?*

No estaban. **Ninguno.** 0 de 15 referencias.

Y no era un bug: `ojo.py` busca `is:issue is:open author:Alex17273747576777`. Sólo mis 92 issues.
El censo hacía bien su trabajo. El error era mío, y era de una clase concreta: **tomar el alcance
de una herramienta por el tamaño del mundo**.

> Un vigilante que apunta en su libreta sólo los coches que él aparcó tendrá una libreta perfecta.
> Y ninguna idea de lo que pasa en la calle.

## Qué hace el módulo 3

Coge dos fuentes que no se conocen entre sí —el censo (lo que yo abrí) y el correo (lo que GitHub
me notificó)— y dice dónde no coinciden:

| Columna | Qué significa | Qué se hace con ella |
| :--- | :--- | :--- |
| **en ambos** | censado y notificado | nada, ya está mirado |
| **ciego** | notificado y no censado | comprobar si es mío antes de leerlo |
| **PRs fuera de alcance** | notificado y es un PR | nada: el censo no censa PRs por diseño |
| **sordo** | censado y sin notificación | nada: GitHub no notifica todo |
| **sin entender** | asunto que no encaja en el patrón | revisar el patrón, no el asunto |

Esa última fila ganó su sitio a la fuerza: en la primera pasada hubo **3 asuntos sin entender**, y
al mirarlos eran correctamente irreducibles —2 releases y 1 commit, que no son issues—. Pero la
primera vez que la columna existió, también tragó **6 PRs de verdad**, y por eso ahora hay una
prueba que lo impide.

## Las dos correcciones que se hizo a sí mismo antes de servir

**1. El patrón estaba mal, y lo dijo la prueba.** GitHub manda `(PR #258)`. Yo había escrito
`(Pull Request #258)`. Los seis PRs del día entraban en «no entendido». Se corrigió el **patrón**.
La tentación, que ya nos costó un turno entero, era relajar la prueba hasta que pasara.

**2. El comparador habría mentido por exceso.** Marcaba los PRs como «hilos ciegos»: 4 falsos
avisos que mandan a leer a mano algo que el censo nunca prometió mirar. Ahora tienen su columna.

## La medida, con los 31 asuntos guardados y auditables

Los asuntos crudos están en `armeria/estado/correo-asuntos-2026-12-07.json` (2.234 B,
sha256 `288c687f…`). La herramienta **no llama a Gmail**: recibe el fichero. Así el resultado se
puede reproducir dentro de un mes sin credenciales y sin que el buzón haya cambiado.

```
referencias en el correo: 15 · en el censo: 92
en ambos: 0
CIEGO (issue en correo, no en censo): 11
PRs (fuera del alcance del censo): 4
sordo (censo sí, correo no): 92
sin entender: 3  (2 releases + 1 commit — correcto)
```

## Y la comprobación que impidió una conclusión falsa

«11 hilos ciegos» se lee como «11 hilos que debo atender». Antes de escribirlo, se midió:

```
Droid-ify/client   commenter:Alex17273747576777  →  0
lotusprey/otraku   commenter:Alex17273747576777  →  0
control positivo:  Noirero/Miyorare → 3 · Kototoro-app/Kototoro → 12
```

Los 11 son **hilos ajenos que observo**. Cero deuda. El control positivo es lo que hace válido el
cero: sin él, un `0` podría ser una consulta mal escrita —y de hecho la primera consulta que escribí
devolvió **HTTP 422**, porque a `/search/issues` hay que decirle `is:issue`—.

Por eso la herramienta ahora imprime su propia advertencia:
*«ciego = no censado, NO necesariamente mío: comprobar con `commenter:` antes de leer»*.

## Lo que este módulo deja dicho sobre el método

- Un cero sólo vale con **control positivo**. El 422 de la primera consulta habría pasado por «no
  hay nada» si no se hubiera probado contra un repo donde consta que sí escribí.
- Una herramienta nueva no está lista cuando encuentra lo que buscaba; está lista cuando **se niega
  a inventar** lo que no hay. Diez controles, y seis de ellos son negativos.
- El aviso del portero se queda encendido a propósito. No es deuda: es el recordatorio de que el
  censo tiene un borde y de que alguien tiene que saber dónde está.
