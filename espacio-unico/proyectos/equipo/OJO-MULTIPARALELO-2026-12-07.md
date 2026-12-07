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
