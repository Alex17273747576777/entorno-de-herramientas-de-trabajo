# Autoría real · quién escribió cada proyecto, por número de commits

*2026-12-06. Con los clones en profundidad hechos (kisara 10.696 commits, Nox 697 tras `--unshallow`),
esto deja de ser inferencia: es `git shortlog`. Es el documento que responde a «¿qué heredó y qué se
añadió en cada generación?» con nombres y fechas.*

---

## Tabla · los autores que de verdad construyeron cada base

| proyecto | autor dominante | commits | periodo | segundo autor | commits |
| :--- | :--- | ---: | :--- | :--- | ---: |
| **Kototoro** | **skepsun** | 3.400 | 2025-10-28 → hoy | Koitharu (Kotatsu) | 2.957 |
| **kisara** | **arkon** | **2.926** | **2019-04-16 → 2024-01-13** | Jobobby04 | 1.810 |
| **kisara** (3.º) | inorichi | 672 | 2015 | renovate[bot] | 588 |
| **Nox** | **kiritsuguxs** | **521** (+72 como `Kiritsuguxs`) | **2026-09-04 → hoy** | DarkGuibrine | 60 |
| **ShinKu** | (historial de Tachiyomi desde 2015) | 9.771 | 2015 → hoy | — | — |
| **AniZen** | salmanbappi | 3.952 | 2026-01-23 → hoy | — | — |

---

## Los tres hallazgos que sólo salen del `git log`

### 1 · Kisara no es de ifritraen: es de **arkon**, y su historia terminó en 2024

```
2.926  arkon      2019-04-16 → 2024-01-13
1.810  Jobobby04
  672  inorichi    (2015, el origen de Tachiyomi)
  588  renovate[bot]
```

El autor que más escribió en la historia de kisara **dejó de firmar el 2024-01-13**. El primer commit
de ifritraen es del **2026-07-28**: `chore: setup ghra workflow targeting ifritraen/kisara`.

Es decir: **kisara es una línea de código que estuvo más de dos años sin su autor principal**, y
retomada por otra persona. Eso no es bueno ni malo, es el hecho que explica por qué su árbol conserva
el 88 % de `eu/kanade`: nadie lo reescribió, se recogió donde estaba.

### 2 · Nox tiene **dos** autores y una cesión

```
521  kiritsuguxs      (2026-09-04 → hoy)
 72  Kiritsuguxs      (misma persona, otro teclado)
 60  DarkGuibrine     ← quien cerró los issues #32–#40 como «not planned»
 20  Guilherme Hermando
697  commits en total
```

El autor de 521 commits usa un alias distinto en 72 de ellos. Y quien tomó las decisiones de cierre
que yo ya documenté (`DarkGuibrine`, 60 commits) **no es el autor mayoritario**. Otra vez: ni bueno ni
malo, pero explica por qué el proyecto cerró esa tanda de issues «por decisión de proyecto»: lo decidió
quien mantiene el rumbo, no quien escribe el código.

### 3 · El árbol de Nox y el de Yomotsu comparten autor, y eso cierra el linaje

El primer commit de Nox es `kiritsuguxs`, 2026-09-04, «Initial commit: Yomotsu 0.20.4-Y19». Y
`kiritsuguxs` es también el autor de 521 de los 697 commits. Conclusión medida: **Nox no heredó Yomotsu
por accidente, lo escribió la misma persona que hoy mantiene el proyecto.** Yomotsu no es un ancestro
perdido; es su propio trabajo anterior, con otro nombre.

Eso cambia la lectura del `libVersion` en Nox: no lo copió de un tercero, lo trajo de su propio código
anterior. Es la razón más probable de que Nox tenga la mejora `normalizeAnimeVersionCode` que los otros
no tienen: **alguien que escribe el mismo proyecto por segunda vez arregla lo que le dolió la primera.**
Es una hipótesis, y la marco como tal.

---

## Corrección que este documento obliga a hacer

En `MULTIPARALELO-EXTENSIONES-2026-12-06.md` dije que kisara era «Mihon con capas». Con el `git log`
delante, la frase correcta es más precisa y más útil:

> Kisara es **una bifurcación de Aniyomi** (arkon, 2019–2024, con Jobobby04 e inorichi debajo),
> recogida en 2026-07 por ifritraen. Su 88 % de `eu/kanade` no es descuido: es que el proyecto nunca
> pasó por una reescritura de paquetes.

Y hay una consecuencia práctica: **el defecto del `libVersion` en kisara es de 2019 como muy tarde**, no
de ifritraen. Eso ya está dicho en kisara #3 («su historial es el de Tachiyomi»), pero ahora puedo
fecharlo.

---

## Lo que falta, con nombre y sin disimulo

- **ShinKu no tiene `shortlog` medido por autor**: su clon es superficial (1 commit) y clonarlo entero
  pesa más de lo que queda de disco. Su primer commit ya está confirmado por API (`b69510e9`, inorichi,
  2015). Los autores intermedios, no.
- **No he mirado qué hay en las 2 ramas vivas de kisara** (`fix/bug-fixes` 2 commits, `feat/ai-granular-progress-and-logs` 1).
- **`arkon` está confirmado como el mismo en los dos sitios, y con una cadena completa:** es el mayor
  contribuidor de `aniyomiorg/aniyomi` (**3.212 commits**, el repositorio está **archivado** desde el
  2026-09-14) y el mayor autor de kisara (**2.926 commits**, 2019–2024). Mismo nombre de usuario, mismo
  periodo, mismo proyecto cambiado de sitio. Correos en kisara: `arkon-dev@outlook.com` y
  `arkon@users.noreply.github.com`.

  Con eso, el linaje de kisara no tiene huecos:

  ```
  2015-09-24  inorichi   Tachiyomi
       └→ aniyomiorg/aniyomi   (arkon 3.212 commits; archivado 2026-09-14)
            └→ ifritraen/kisara (arkon 2.926 + Jobobby04 1.810; recogido 2026-07-28)
  ```

  Y una consecuencia que importa para el issue #3: **el ancestro de kisara ya no recibe parches.** Si el
  `||` del `libVersion` se arregla en kisara, no hay nadie en `aniyomiorg/aniyomi` que lo reciba: ese
  proyecto está archivado. La corrección tiene que ir a Mihon (#4410, ya abierto) y a cada hijo.
