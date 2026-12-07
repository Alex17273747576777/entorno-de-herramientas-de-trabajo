# P2 · Verificación de tres veces

*El procedimiento que más se ha saltado y el que más daño ha hecho al saltarse.*

---

## La regla

Ninguna afirmación sobre código, ningún parche y ningún issue se dan por terminados tras una revisión.
**Tres verificaciones de ángulo distinto**, adaptadas al lenguaje y al riesgo del proyecto.

**Si una verificación no encuentra nada, es que no se hizo bien.** Se repite con otro ángulo, no se
declara limpia.

## Los tres ángulos (obligatorios, en este orden)

### 1 · Lógica — ¿la decisión es correcta?

Se construye un **banco ejecutable** con los casos que importan, incluidos los bordes. No se razona
sobre el código: se ejecuta.

- Herramienta: un script ejecutable (para lógica aritmética, Python o Kotlin dan igual; lo que importa
  es que corra).
- Debe incluir **el caso que separa «no lo sé» de «no hay nada»**, porque ahí es donde se esconden los
  errores silenciosos.
- Salida esperada: tabla de *variante → aciertos → errores graves*. Se compara contra el código actual.

### 2 · Integración — ¿encaja en el árbol real?

Se comprueba mecánicamente lo que un compilador comprobaría, y luego se compila.

- Aritud de los constructores contra el árbol real (parámetro a parámetro).
- Nombres usados que deben existir.
- Estados declarados vs estados usados.
- **Compilación real** con `kotlinc`.
- **Ejecución real** de los tests.

### 3 · Sostenibilidad — ¿le conviene a quien lo mantiene?

El ángulo que casi nunca se hace y el que tumbó mi parche la última vez.

- ¿Qué reglas impone el propio repositorio? (`AGENTS.md`, `.editorconfig`, CI).
- ¿Cuánto diverge el fichero del upstream? Si se toca un fichero que upstream ya no tiene en esa forma,
  se está comprando deuda de fusión.
- ¿El código nuevo va donde el proyecto ya divergió, o donde está idéntico?
- ¿Pasa el formato con **el mismo** linter que usa el CI?

## Las tres deben quedar documentadas

Para cada una: **qué se buscó · cómo se buscó · qué se encontró · qué se corrigió · qué no se pudo
verificar**.

## Errores que este procedimiento ya ha encontrado (prueba de que sirve)

| verificación | encontró |
| :--- | :--- |
| 1 · lógica | mi propia propuesta era peor que el código: 8/11 frente a 10/11 |
| 2 · integración | dos tests con la misma entrada y distinta respuesta; un campo obligatorio sin pasar |
| 3 · sostenibilidad | la lógica iba al fichero en el que más dolía divergir (upstream ya no lo tiene así) |

Y en la herramienta que hace las comprobaciones: un `regex` que devolvía «0 comprobaciones» como si
fuera un éxito, y un `grep -q` bajo `pipefail` que reportaba mal el control negativo. **Las
herramientas también se equivocan; por eso se verifican.**

## Prohibiciones

- **No** se escribe el documento antes de ejecutar: sería narrar una verificación inventada.
- **No** se da por buena una verificación porque las dos anteriores salieron bien.
- **No** se omite el control negativo «porque es obvio».

## Antes de afirmar que algo no se ejecuta

Regla nacida el 2026-12-06, tras una sospecha que estuvo a punto de convertirse en un issue falso
contra un mantenedor que había hecho bien su trabajo.

**Un nombre de workflow no es un conjunto de tests.** Que la comprobación no aparezca en la lista no
significa que el test no corriera: puede ejecutarse desde otro workflow, con otro nombre de job, con una
lista de clases generada en tiempo de ejecución, o bajo un paso que dice «reutilizar evidencia».

Antes de escribir «esto no se prueba», hay que tener las tres cosas:

1. El **registro del job** (`/repos/{r}/actions/jobs/{id}/logs`), leído, no la lista de nombres.
2. La **lista de clases realmente seleccionadas**, si el workflow usa un selector.
3. La comprobación de que **ningún otro workflow** que sí corre ejecuta ese test sin filtro.

Con menos de las tres, no se afirma. Se dice «no lo he podido confirmar» — que es distinto y es verdad.

## Una línea no es una ruta

Regla nacida el 2026-12-07, tras tener que retractarme en público de la causa raíz de un issue.

Citar `Fichero.kt:469` y deducir un comportamiento del **contexto de la función** no es verificar: es leer una
pieza y hablar del sistema. En código con rutas condicionadas —y casi todo el código serio lo es— la misma
línea se ejecuta sólo en algunos casos.

Antes de escribir «siempre», «incondicional» o «no se comprueba»:

1. Leer **todos los llamadores** de la función que contiene la línea (`grep -n "nombreDeLaFuncion" -r`).
2. Leer la **condición** que protege cada llamador, no su nombre.
3. Distinguir el camino principal del *fallback*, y decir cuál es cuál.

Función leída sin llamadores = comportamiento inventado. Y si la afirmación es sobre lo que ocurre al ejecutar,
no basta con haberlo leído: o se ejecuta, o se escribe «no lo he podido confirmar».
