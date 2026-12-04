# REGLAS FORTALECIDAS · lo que este bloque cambió en cómo trabajo

*2026-12-03. Las reglas de `la-bandita-archivo` no se reescriben: se cumplen. Lo que cambia aquí es
**cómo se hacen cumplir**, porque una regla sin mecanismo se salta sola.*

---

## R-1 · El escaneo previo deja de ser intención y pasa a ser comando

**Antes:** «escanear todo detenidamente antes de empezar» dependía de que yo me acordara, y cada
reinicio del entorno obligaba a reconstruir el panorama de memoria. Cinco reinicios, cinco
reconstrucciones, y en una de ellas el SDK de 100 MB acabó dentro de `/home/user`.

**Ahora:** `python3 porton.py` mide seis cosas (caja de entrega, taller, JDK, plataformas del SDK,
claves, salud de las habilidades), imprime **VEREDICTO** y guarda línea base para comparar con el
turno anterior.

**Por qué importa más de lo que parece:** el veredicto tiene tres estados —`LISTO`, `LISTO CON AVISOS`,
`BLOQUEADO`— y devuelve código 0/1/2. Los avisos **no impiden medir**; los bloqueos sí. Distinguirlos
evita el error simétrico: tratarlo todo como urgente (y no avanzar nunca) o tratarlo todo como
aceptable (y medir sobre un entorno roto).

---

## R-2 · Ningún cero es un éxito hasta que la salida lo dice

`python3 test_guard.py` devolvía **0 y no ejecutaba nada**. La regla queda así:

> **Un runner que no declara cuántas pruebas ejecutó no ha verificado nada.**

Vale para pytest (`N passed`), Gradle (`BUILD SUCCESSFUL`) y para mis propios scripts (`N comprobaciones`).
`verificar.py` lo exige por máquina.

---

## R-3 · Una autoprueba no puede depender de que el error siga existiendo

Encontrado y corregido **dentro de este mismo bloque**, y es la regla más fina de todas.

La autoprueba de `verificar.py` reproducía el antipatrón ejecutando el `test_guard.py` roto. Al
arreglarlo, la autoprueba se puso en rojo. El fallo no era de la prueba: era de su **diseño**.

> **Una prueba que depende del defecto se rompe al arreglarlo. Debe fabricar su propio caso.**

Es la misma trampa que una prueba que valida el árbol actual en vez de la regla. Se reescribió para
crear el antipatrón en un fichero temporal.

---

## R-4 · Medido contra la fuente, no contra mi modelo mental

Cuatro intentos hizo falta para que el script dijera cuánto swap hay:

| Supuse | Realidad |
|---|---|
| `swapon` estaba en el `PATH` | No está: hay que llamar a `/sbin/swapon` |
| su ausencia era un fallo bloqueante | El swap estaba activo (8 GB) y el script seguía como si nada |
| la columna `Size` venía en KB | Viene **ya formateada** (`8G`) |
| dividir entre 1024 daba GB | Dividía texto y daba 0 |

> **Cuando un número sale absurdo, el error casi nunca está en el número: está en la unidad,
> en la ruta o en el nombre del campo.** Se comprueba contra la fuente (`/proc/swaps`), no ajustando
> el cálculo hasta que cuadre.

La misma lección, ya medida antes: JitPack devolvía `status: none` y la tentación era «artefacto
roto»; era **mi URL mal construida** (`com.github.usuario.REPO:artefacto` → el repo es
`com.github.usuario/REPO`).

---

## R-5 · Cada error propio cierra con una herramienta, no con una nota

Regla de proceso para no volver a las mismas piedras:

> **Si una tarea se ha hecho dos veces a mano, la tercera es un script con `--autoprueba`
> registrado en `habilidades.py`.**

Así nacieron en este bloque `escanear.py`, `verificar.py`, `espejar.py`, `habilidades.py` y `porton.py`.
Y `habilidades.py` avergüenza: marca en **PAPEL** toda habilidad sin código que la cumpla, para que la
deuda se vea en vez de olvidarse. Hoy: **7 medidas, 1 en papel** (H-N06, capturas: sin emulador aquí,
se declara).

---

## R-6 · Los espejos tienen usuarios distintos, y eso no es un token roto

```
Codeberg   Alex1727374757677    (13 dígitos)
GitLab     Alex17273747576777   (14 dígitos)
GitHub     Alex17273747576777   (14 dígitos)
```

Durante turnos, GitLab apareció como «sin verificar» y luego dio 404: no era el token, eran **dos
cosas mías** — el usuario equivocado en Codeberg y la ruta sin codificar (`%2F`) en GitLab.

> **Un 404 en una forja se contrasta con un `GET` de la lista de proyectos antes de tocar el token.**

---

## R-7 · Lo que el entorno no puede hacer, se dice; no se disimula

- **H-N06 (capturas distintas):** necesita emulador; sin KVM aquí, no se hace. Va a CI o no se hace.
- **El taller se borra en cada reinicio:** el portón lo reconstruye en ~10 s, pero un build de 29 min
  no sobrevive. Por eso **cada bloque cierra subiendo sus artefactos**, no dejándolos en el taller.

---

## Panel de cumplimiento

| Regla | Mecanismo | Estado |
|---|---|---|
| R-1 escaneo previo | `porton.py` + `escanear.py` | MEDIDA |
| R-2 ningún cero es éxito | `verificar.py` | MEDIDA |
| R-3 autoprueba independiente | `verificar.py` (caso fabricado) | MEDIDA |
| R-4 medir contra la fuente | aplicado a swap y a JitPack | MEDIDA |
| R-5 error → herramienta | `habilidades.py` | MEDIDA |
| R-6 espejos con usuario propio | `espejar.py` | MEDIDA |
| R-7 decir lo que no se puede | este documento | CUMPLIDA |

---

# R-9 · Un medidor que encuentra el desastre que busca, se prueba primero

**Añadida el 2026-12-03, al medir ShinKu.** No es teoría: pasó dos veces en el mismo turno.

## El caso

`verificar_perfil.py` debía responder «¿el baseline-prof.txt apunta a clases que existen?». Devolvió
**100 % de peso muerto en ShinKu**. Y el mismo comando, contra **Komikku**, devolvió… también 100 %. Cuando
el original sale tan mal como el fork, no hay hallazgo: hay un defecto del medidor.

Dos capas, las dos invisibles a simple vista:

1. Comparaba `tachiyomi/core/preference/Preference` (ruta con barras) contra FQN con puntos.
2. Filtraba las líneas por `startswith("L")`, y las reglas reales empiezan por **`HSPL`**. Estaba leyendo
   un tercio del fichero y **afirmando sobre el todo**.

Las dos las cazó la **autoprueba**, con un caso fabricado donde el resultado era conocido. Yo no las vi.
El dato corregido —**6 % vivo en ShinKu frente a 59 % en Komikku**— salió después, y ese sí es un hallazgo.

## Y un control negativo más, del mismo turno

Intenté medir «imports desordenados» como causa raíz de que `spotlessCheck` fallara: 86 % en ShinKu.
Control contra Komikku: **75 %**. El medidor no distinguía defecto de herencia → **cifra retirada**, y en el
informe consta como retirada. Una cifra retirada a tiempo vale más que una publicada con suerte.

## La regla

> **Antes de creer una cifra, se ejecuta la herramienta contra el caso donde el resultado se conoce.**
> Si el medidor señala un desastre en el original y en el fork por igual, el desastre está en el medidor.
> Y si el control negativo sale alto, **la cifra no se publica: se retira y se dice**.

## Mecanismo

- `comparar.py --autoprueba` → 3 comprobaciones (marca un riesgo conocido, no cuenta comentarios, lee
  `compileSdk` de las dos convenciones).
- `verificar_perfil.py --autoprueba` → 3 comprobaciones (una clase viva, una interna, una fantasma).
- **Obligatorio medir contra el original**, no solo contra el fork: el original es el control negativo.

| Regla | Mecanismo | Estado |
|---|---|---|
| R-9 un medidor se prueba primero | `--autoprueba` + control negativo contra el original | MEDIDA (2 casos en un turno) |
