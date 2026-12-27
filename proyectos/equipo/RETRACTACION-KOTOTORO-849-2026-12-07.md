# Retractación · Kototoro #849 — afirmé una causa raíz falsa

**Fecha:** 2026-12-07 · **Comentario:** [`7497944478`](https://github.com/Kototoro-app/Kototoro/issues/849#issuecomment-7497944478) · **Leído de vuelta:** sí, 2.745 caracteres.

## Lo que afirmé

Que Kototoro no acepta ningún repositorio de extensiones porque un `index.min.json` heredado se decodifica como
protobuf, «llamando al decodificador con `protobuf = true` de forma incondicional», citando
`ExtensionRepoService.kt:469`.

## Lo que es cierto

La línea 469 es real y dice `decodeExtensionStoreIndex(bytes, protobuf = true)`. Lo que es falso es
«incondicional». Esa línea vive dentro de `fetchExtensionStoreIndex()`, que es un **ayudante sólo de protobuf**.
Leí la función y **no leí sus llamadores**. Los tres están detrás de `isProtobufIndexUrl(...)` (líneas 163, 248,
346), que sólo es cierto si el último segmento de la ruta es `index.pb`. El cuarto camino (línea 302) es el
*fallback* a `${baseUrl}/index.pb` cuando falla la ruta JSON heredada, que es exactamente lo que hay que hacer.

El camino real de `index.min.json` es `json.decodeFromString<List<ExtensionIndexDto>>` (**línea 142**), tal como
dijo el mantenedor.

## Cómo se produjo el error

1. Cité una línea y deduje su comportamiento del **contexto de la función**, no de quién la llama ni bajo qué
   condición. En este código esa distinción **es** el diseño: la ruta protobuf está deliberadamente condicionada.
2. Declaré «medido sobre el código» un control de flujo que sólo había **leído**. Una guarda condicional es
   justo lo que la lectura se salta y la ejecución no.
3. No había ejecución en dispositivo, y lo dije; pero decir «no lo ejecuté» no autoriza a afirmar el flujo.

## La regla que se añade a P2

> **Una línea no es una ruta.** Antes de afirmar que un camino es incondicional, hay que leer **todos los
> llamadores** de la función que contiene esa línea, y la condición que los protege. Función leída sin llamadores
> = comportamiento inventado.

Es prima hermana de la regla del turno anterior («un nombre de workflow no es un conjunto de tests»). Las dos
tienen la misma raíz: **confundir una pieza con el sistema**.

## Consecuencias

- El issue #849 está construido sobre una premisa falsa. Pedí que se cierre y no pienso defenderlo.
- No fabriqué una reproducción en dispositivo para salvarlo. Inventar evidencia para no quedar mal sería peor
  que el error.
- Queda una **hipótesis declarada como tal**, sin issue: como `isProtobufIndexUrl` sólo mira el último segmento,
  una URL que sirva carga `.pb` en una ruta sin `.pb` (o al revés) tomaría la rama equivocada. No vale nada hasta
  que alguien tenga una reproducción.
- Todo lo que abra en este repositorio irá **en inglés**, como pidió el mantenedor.

## Lo que esto dice de la armería

Ninguno de los controles automáticos lo habría cazado: era una afirmación en prosa, no un fallo de herramienta.
Lo cazó el método — verificar cada respuesta recibida antes de darla por buena. Ese paso, que hoy parecía
burocracia, es el que ha impedido que un error mío siguiera vivo.
