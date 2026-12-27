# G30 · Cuestionario de decisiones

**Fecha:** 2026-12-05 · **Origen:** instrucción del usuario en el turno del 2026-12-04 (noche).
**Estado:** regla vigente desde su formulación; el usuario la ordenó explícitamente.

---

## El texto de la regla

> **G30. Ante cualquier consulta o duda, se entrega un cuestionario de decisiones antes de actuar.**
> El cuestionario recoge **todas** las opciones razonables, incluidas las complejas y las que encadenan
> varias decisiones. Su propósito no es pedir permiso sino **no detener el trabajo**: se entrega con la
> duda, y la duda no bloquea los frentes que no dependen de ella.

### Lo que la regla obliga

1. **Nunca se adivina** en una bifurcación que cambia el resultado del trabajo.
2. **El cuestionario va en el fichero entregable**, no sólo en el chat: queda en el acta del turno para que
   la respuesta se pueda leer, citar y auditar después.
3. **Cubre todas las opciones**, no las que me gustan: la opción que yo descartaría por cara también aparece,
   con su coste escrito.
4. **Encadena decisiones**: si la opción A depende de cómo se responda la B, se dice en la misma pregunta.
   Un cuestionario que obliga a una segunda ronda está mal hecho.
5. **No para el trabajo.** Al entregarlo se sigue con todo lo que no dependa de la respuesta. El turno no
   termina en el cuestionario.
6. **La respuesta se ejecuta tal cual**, aunque no sea la que yo habría elegido. Si veo un riesgo en la
   opción elegida, se dice **antes** de ejecutarla y una vez sola, no en cada paso.

### Lo que la regla NO es

- No es pedir permiso para lo que ya está decidido por las reglas anteriores (G24, G26-G29).
- No es un cuestionario por cada detalle: se reserva para bifurcaciones que cambian el entregable.
- No es una forma de detener el turno a la espera de respuesta.

### Formato (obligatorio)

Cada pregunta: **contexto en una línea**, 2-4 opciones con identificador corto, y la recomendación con su
motivo. Si una opción tiene coste oculto, se escribe en la misma línea. Sin adornos.

```markdown
**Qn · asunto.** Una línea de contexto.
(a) opción · coste o consecuencia · (b) opción · … · (c) …
Recomiendo (x) porque …
```

---

## Aplicación inmediata

Se aplica **hacia atrás** también: los cuestionarios abiertos de turnos anteriores (ShinKu §5, AniZen §6,
Nox §5 del acta del 2026-12-04) siguen vivos y se reentregan en el próximo documento que los necesite, para
que ninguna decisión se pierda por haber quedado en un turno viejo.

Se aplica **hacia delante** en cada acta, en una sección llamada «Cuestionario», con este formato.
