# Regla de longitud de las publicaciones

**Fijada el 2026-12-13 por el dueño. Es obligatoria.**

| Límite | Valor |
|---|---|
| Mínimo | **45.000** caracteres |
| Máximo operativo | **62.000** caracteres |
| Tope duro | **65.000** caracteres |

Cada publicación (cada parte de la guía, cada pieza) debe quedar **dentro del rango**. Ni corta ni por encima del tope.

## Cómo se mide (no se estima)

```bash
wc -m archivo.md        # caracteres, no bytes
cat parte-*.md | wc -m   # una publicación repartida en varias partes
```

Se mide **antes** de decir «lista». Una cifra estimada no es una cifra.

## Qué se busca con la longitud

No es rellenar: es **exhaustividad**. La guía debe ser lo más completa posible:

1. Partir de lo ya aprendido (métodos mejorados, recursos incorporados).
2. Revisar **todo lo ya enlistado**.
3. Buscar y revisar **recursos nuevos**, verificándolos hoy (enlace vivo, licencia, por qué vale).
4. Actualizar lo que envejeció: un enlace muerto se retira o se sustituye con su nota.
5. Mantener el rigor: cada recurso con su porqué y cómo se confirma.

## Estado medido hoy (2026-12-13)

- Guía de la bandita: **45.314** caracteres en 11 partes → **DENTRO del rango** (45.000–62.000).
- Se sigue ampliando hacia la exhaustividad sin pasar de 62.000: cada parte nueva se mide con `wc -m` al añadirse.

## Lo que no se hace

- No se rellena con párrafos repetidos (se detecta: el relleno es texto ya dicho).
- No se inventan recursos ni enlaces: cada uno se verifica.
- No se dice «en rango» sin `wc -m` al lado.
