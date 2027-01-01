# Regla obligatoria: pasada individual siempre (2027-01-01)

> **Regla del dueño, 2027-01-01 06:27** (registrada también en la memoria de Jarvis).
> Aclaración del dueño, 2027-01-01 06:29: aplicarle también lo de Feynman.

## Texto de la regla

Para **cada proyecto**:

1. **Siempre debe publicarse la pasada individual**: medición y validador oficial **pieza a pieza**. La pasada se publica aunque el resultado de cada pieza sea «ya está bien»: el acta por pieza es el entregable, no una conversación.
2. **La edición y el commit solo se realizarán cuando sea necesario, sin excepciones.** Una pieza que ya cumple no se toca; una pieza fuera de criterio se edita, se re-mide, se re-valida y se commitea **individualizadamente**, con push verificado.
3. **La tarea debe completarse al 100 % salvo que el entorno lo impida.** Si el entorno lo impide (cuota, caída de red, falta de sesión o de un permiso), se reporta el bloqueo **exacto** con evidencia y el estado real verificado; nunca se entrega un «hecho» parcial como si fuera completo.
4. **La autorización se proporcionará de manera automatizada siempre que se cumplan las reglas previamente establecidas** (sesión verificada, cimientos primero, medición antes/después, subida a GitHub+GitLab). Cumplidas esas reglas, no se pide permiso pieza a pieza.
5. **No se entregarán tareas incompletas o esqueléticas.** Se deben crear **cimientos firmes, robustos y versátiles**, y posteriormente optimizarlos **sin causarles daño, reforzándolos** para avanzar en el proyecto.

## Cómo se verifica el cumplimiento

- Existe el acta de la pasada: tabla por pieza con medición (antes), método oficial (validador), veredicto y, solo donde hizo falta, edición con su commit.
- Los conteos cuadran (0 ficheros perdidos; duplicados solo byte-idénticos documentados con hash).
- Subida verificada: `ls-remote` de GitHub y GitLab = HEAD; nada queda solo en local.
- Documentación viva actualizada (README, mapas e índices) al estado nuevo, sin reescribir la historia.
- Toda anotación nueva o ampliada incluye su **plantilla Feynman** (abajo), sin excepción.

## Plantilla Feynman

- **Qué** — Pasar por cada pieza con el mismo instrumento oficial y publicar el acta, aunque casi todas ya estén bien; solo se toca la que falla.
- **Por qué** — Sin la pasada pieza a pieza, «ya está bien» es una opinión: la META 15 parecía pasada en bytes y estaba bien en caracteres; la 19 parecía «corta» a ojo y le faltaban exactamente 10 secciones. El instrumento compartido convierte el parecer en veredicto.
- **Para qué** — Para que ningún proyecto avance sobre cimientos supuestos: primero se mide todo, se refuerza solo lo flojo y el resto queda demostrado, no tocado.
- **Ejemplo** — Pasada META 2027-01-01 sobre las piezas 01–24 (más la doble 14): medición y validador por pieza; editar y commitear solo la 19 (38.254 → 47.452 car.) y la 16 (36.195 → 47.650 car.); el resto VERDE sin tocar. Mismo patrón en la reorganización de este repo: inventario y tests antes, movimientos mínimos con `git mv` y paridad después.
