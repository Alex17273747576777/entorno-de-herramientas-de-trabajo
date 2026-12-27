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
