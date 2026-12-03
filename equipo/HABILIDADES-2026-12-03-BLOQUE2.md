# HABILIDADES · ahora con código que las obliga

*2026-12-03. Hasta hoy, este documento declaraba habilidades que solo vivían escritas. Una regla que
nadie ejecuta se olvida en el turno siguiente — y se olvidó, cinco veces seguidas. Cada habilidad
tiene ahora un script con `--autoprueba`, y `habilidades.py` ejecuta todas y dice cuál está rota.*

## El cambio de fondo

| Antes | Ahora |
|---|---|
| 8 habilidades en un documento | **8 habilidades, 7 con código que las hace cumplir** |
| Cada turno redescubría el entorno a mano | `python3 porton.py` en un solo paso |
| Un script nuevo cada vez para lo mismo | `espejar.py`, `escanear.py`, `verificar.py` |
| `test_guard.py` decía «OK» sin ejecutar nada | Arreglado; y un detector lo impide |

---

## H-N01 · El taller no es `/tmp`: es `/var/tmp`
**Código:** `escanear.py` · **Estado: MEDIDA** (14 comprobaciones)

## H-N02 · Tres lecturas antes de decir «sincronizado»
**Código:** `espejar.py` · **Estado: MEDIDA** (6 comprobaciones)
Lee el tamaño de vuelta en GitHub, GitLab y Codeberg y exige que coincidan con el local.

## H-N05 · No hay push sin comprobación por API
**Código:** `espejar.py` · **Estado: MEDIDA**

## H-N06 · El criterio de un recorrido automático es «las capturas son distintas»
**Código:** ninguno · **Estado: PAPEL** — declarado honestamente.
Necesita emulador Android; en este entorno no hay KVM. No se finge: queda en papel hasta que haya CI.

## H-N07 · Ningún verde falso
**Código:** `verificar.py` · **Estado: MEDIDA** (4 comprobaciones)

Es la habilidad más importante de este bloque. Nació de un caso real:

```
$ python3 test_guard.py     ->  código 0, cero pruebas ejecutadas
$ python3 -m pytest test_guard.py  ->  9 passed
```

El fichero usaba fixtures de pytest y **no tenía entrada `__main__`**. Durante turnos enteros «pasó».
Un cero de un runner que no ejecutó nada no es un éxito: es la mentira más fácil de creerse, porque
tiene la misma forma que la verdad.

**Lo que la hace cumplir:** `verificar.py` exige que la salida **declare** pruebas ejecutadas
(`9 passed`, `BUILD SUCCESSFUL`, `N comprobaciones`). Sin declaración, no hay éxito.

### Y una lección de segundo orden, aprendida dentro de este mismo bloque

La autoprueba de `verificar.py` reproducía el antipatrón ejecutando `test_guard.py` roto. Al arreglar
`test_guard.py`, **la autoprueba se puso en rojo** — señaló un cambio real, no un fallo suyo.

> **Una autoprueba no debe depender de que el error siga existiendo.** Debe fabricar su propio caso.

Reescrita: ahora crea un fichero temporal sin `__main__` y comprueba el antipatrón ahí.

## H-N08 · Escanear antes de empezar
**Código:** `escanear.py` + `porton.py` · **Estado: MEDIDA**
No es buena intención: es un comando que mide 6 cosas, imprime veredicto y guarda línea base para
comparar con el turno anterior.

## H-N09 · El SDK nunca dentro de `/home/user`
**Código:** `escanear.py` (lo declara BLOQUEO) · **Estado: MEDIDA**
Causa raíz encontrada y corregida: `montar_entorno.sh` tenía `SDK=/home/user/android-sdk`.

## H-N10 · Herramienta repetida = script en el kit
**Código:** `habilidades.py` · **Estado: MEDIDA**
Si una tarea se ha hecho dos veces a mano, la tercera es un script. Así nacieron `espejar.py`,
`escanear.py` y `verificar.py` en este bloque.

---

## Dos fallos más que el escáner destapó (y que no estaban en ninguna lista)

**1 · `guard.py --help` reventaba** con `FileNotFoundError: PosixPath('--help')`: trataba la opción
como ruta de repositorio. Arreglado; ahora imprime la ayuda y tiene `--autoprueba`.
Al parchearlo rompí la indentación y luego dejé la función detrás del bloque `__main__`. **Dos errores
en un parche de cinco líneas** — la razón por la que ahora se valida la sintaxis después de cada toque.

**2 · `montar_entorno.sh` mentía sobre el swap.** `swapon` no está en el `PATH` del sandbox, así que
imprimía `command not found` y **seguía adelante como si el swap estuviera bien**. El swap estaba
activo (8 GB). Tres correcciones después, y tras comprobar que `swapon --show` ya devuelve el tamaño
**formateado** (`8G`, no un número), dice la verdad: `swap: activo (8G)`.

---

## El portón

```
$ python3 porton.py --montar
##### 1 · ESCANEAR     -> VEREDICTO: BLOQUEADO (SDK ausente)
##### 2 · PROBAR        -> 8 habilidades, 0 rotas
##### 3 · MONTAR        -> swap 8G · JDK 21 · platforms 36 y 37.2
##### 4 · PLAN          -> re-escaneo: LISTO CON AVISOS
```

Un comando en vez de una reconstrucción mental. Eso es lo que se ha ganado en este bloque.

## Lo que esto NO arregla, y hay que decirlo

- **H-N06 sigue en papel.** Sin emulador no hay capturas. Se dice, no se disimula.
- **El taller se sigue borrando en cada reinicio.** El portón lo reconstruye en ~10 s, pero el
  trabajo pesado (clones de 113–144 MB, builds de 29 min) **no sobrevive**. Por eso cada bloque se
  cierra subiendo sus artefactos, no dejándolos en el taller.
- **4 scripts antiguos siguen sin autoprueba**: `gh.py`, `verificar_issues.py`, `cierre.py`,
  `test_guard.py` (este ya ejecuta pruebas, pero no responde a `--autoprueba`).
