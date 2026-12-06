# R1 · Reglamento de trabajo

*Cada regla lleva abajo **la vez que se rompió** y **cómo se detecta hoy**. Una regla sin esa historia
es un adorno; con ella, es un mecanismo.*

---

## A · Qué hacemos y qué no

| # | regla |
| :-- | :--- |
| A1 | **No hacemos aplicación ni versión propia.** Ayudamos a mejorar las de otros. |
| A2 | Los repositorios propios son **sólo para ayudar** a la comunidad. |
| A3 | Los clones son **para analizar**. Nunca se convierte un clon en producto. |
| A4 | En los repos donde somos admin (`ProjectNox-org/project-nox-app`) **no se traslada nada**. |
| A5 | **Nunca se abre una issue en un repositorio viejo o muerto.** Sólo en originales activos. |
| A6 | **Un error, una issue.** Nunca se agrupan varios errores en un reporte genérico. |
| A7 | Las issues se abren **después** de las tres verificaciones, no antes. |
| A8 | Todo se hace **sobre el clon**; jamás se hace ruido en el repositorio ajeno. |

> **A1–A4 se rompieron** al principio del proyecto: se propuso una versión propia. Desde entonces se
> comprueba antes de escribir: ¿esto mejora el original o crea el nuestro?

## B · Cómo se afirma algo

| # | regla |
| :-- | :--- |
| B1 | **No se declara subido nada que no se haya leído de vuelta.** |
| B2 | **No se afirma un linaje sin paginar la historia hasta el primer commit.** |
| B3 | **Se mide antes de abrir** una issue. Sin medición, es una opinión. |
| B4 | **Todo dato lleva su fuente**: fichero y línea, o consulta y fecha. |
| B5 | Si no se puede medir, **se dice que no se puede**, con el motivo. No se estima y se presenta como dato. |
| B6 | **Instalado ≠ en uso.** Se comprueba lo que hace, no lo que existe. |
| B7 | Toda verificación incluye **control negativo**: si el verificador no puede fallar, no verifica. |

> **B1 se rompió** con `subir_bloque.py`: declaraba éxito sin releer. Hoy `espejar.py` lee el tamaño de
> vuelta en las tres forjas y devuelve `DESACUADRE` si no coincide.
>
> **B2 se rompió** con la historia de AniZen, que está *squasheada*: hay 3.944 commits pero el linaje
> anterior no es recorrible. Descubrirlo obligó a rehacer la afirmación.
>
> **B3 se rompió ayer**, y es el ejemplo más caro: propuse el puerto de Nox a cuatro proyectos **sin
> medirlo**. Medido, era peor que el original (8/11 frente a 10/11). Hubo que retirarlo en tres hilos.
> Hoy `banco_logica_v2.py` existe porque esa regla ya no se salta.
>
> **B6 se rompió hoy mismo**: `kotlinc` corría sobre el JDK 11 del sistema aunque el 17 estuviera
> instalado. `verificar-entorno.sh` lo detecta porque pregunta la versión **con la que corre**.

## C · El idioma

| # | regla |
| :-- | :--- |
| C1 | **Español entre nosotros; inglés en los issues.** |
| C2 | El idioma de un issue es el del repositorio, no el mío. Se mide (`idiosincrasia.py`), no se supone. |

## D · Cómo se escribe un issue

| # | regla |
| :-- | :--- |
| D1 | Evidencia → explicación → propuesta. En ese orden. |
| D2 | Siempre una **propuesta pequeña primero** y la grande como destino, no al revés. |
| D3 | Siempre una sección **«lo que no he podido verificar»**. |
| D4 | **Nunca se afirma que compila** si no se ha compilado. |
| D5 | Si se cita una mejora de otro proyecto, **se cita el original** y no se atribuye uno el arreglo. |
| D6 | Si una afirmación propia resulta falsa, **se corrige en el mismo hilo**, no se borra ni se deja pasar. |

> **D4 y D6 se rompieron ayer**: afirmé «compila» sin compilador, y en AniZen #125 di un ejemplo
> numérico falso (`"14.001234"` → `14.001234`, cuando da `14.0`). Se corrigió con el comentario
> `7464519804`. Hoy hay compilador y la afirmación se puede sostener.

## E · El registro

| # | regla |
| :-- | :--- |
| E1 | Todo se registra en **Drive *y* Dropbox**, no en uno. |
| E2 | **No se descarta lo «repetido»**: un error que se repite en cinco proyectos es el hallazgo más valioso. |
| E3 | **Se registra también lo que está bien**: sin eso no hay línea base para comparar. |
| E4 | No se pierde ninguna variable pequeña: cifras, líneas, hashes, fechas. |
| E5 | El registro es **consultable**: un documento por asunto, con fecha en el nombre. |

> **E2 se rompió al principio**: se descartaban los errores repetidos por considerarlos ya conocidos.
> Son justo los que demuestran que un defecto es estructural y no un descuido local.

## F · El coste

| # | regla |
| :-- | :--- |
| F1 | Antes de escribir en un hilo ajeno, **se mide si aporta**. El tiempo de un mantenedor es el recurso escaso. |
| F2 | **No se reabre** un issue cerrado; se comenta con respeto o se deja. |
| F3 | Se admite el error **en el mismo sitio donde se cometió**. |
