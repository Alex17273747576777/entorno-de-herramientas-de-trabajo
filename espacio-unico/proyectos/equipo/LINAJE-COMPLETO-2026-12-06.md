# Linaje completo · el primer commit de cada proyecto, y qué revela

*2026-12-06. Medido paginando la API de commits hasta el final de cada historia, no por deducción.
Este documento cierra el hueco que dejé abierto: «el linaje de AniZen y ShinKu no está medido».*

---

## Tabla · el commit más antiguo de cada historia

| proyecto | commits | primer commit | autor del primer commit | mensaje |
| :--- | ---: | :--- | :--- | :--- |
| **Kototoro** | 8.458 | **2020-01-30** | Koitharu | «Initial commit» |
| **ShinKu** | **9.771** | **2015-09-24** | **inorichi** | «Initial commit» |
| **kisara** | **10.696** | **2015-09-24** | **inorichi** | «Initial commit» |
| **AniZen** | 3.952 | **2026-01-23** | salmanbappi | «Initial commit with 2x player mod» |
| **Nox** | 708 | **2026-09-04** | kiritsuguxs | «Initial commit: Yomotsu 0.20.4-Y19» |

---

## Lo que esto cambia, proyecto por proyecto

### 1 · ShinKu y kisara **sí conservan el historial entero**, y llega a 2015

`b69510e9`, el «Initial commit» de **inorichi** del 2015-09-24, es el primer commit de **Tachiyomi**.
Está dentro de ShinKu y dentro de kisara. Diez años de historia, 9.771 y 10.696 commits.

**Esto corrige dos cosas que dije antes:**

- Dije que ShinKu y kisara eran «reconstrucciones sin historial». Falso: tienen **más** historial que
  Kototoro, y llega cinco años más atrás.
- El censo de herencia que hice (`eu/kanade` = 88 % en kisara, 4 % en ShinKu) sigue siendo válido como
  **foto del árbol actual**, pero no como historia: los dos descienden del mismo commit de 2015.

Lo que sí es cierto y ahora es más preciso: **reescribieron el árbol, no el historial.** ShinKu movió
1.480 ficheros a `com/shinku`, pero los commits de inorichi, de Koitharu, de los traductores, siguen
ahí, y con ellos las decisiones y los errores de diez años.

### 2 · AniZen **empezó de cero**, y eso es una ventaja que nadie le ha reconocido

```
2026-01-23  01e25642  salmanbappi  «Initial commit with 2x player mod»
```

3.952 commits y el primero es suyo, del día que creó el repositorio. **AniZen no arrastra historia de
Tachiyomi.** Su árbol tiene paquetes `eu/kanade` porque copió código, pero no tiene la deuda de
diez años de commits: no hay migraciones heredadas, no hay decisiones de 2016 que nadie recuerde.

Es el único de los seis así. Y es exactamente lo que usted describe como «depurar la base antes de
construir»: AniZen es la única base que nació limpia, y aun así heredó el bug del `libVersion`.
**Que una base limpia no inmuniza contra heredar un defecto copiado** es, para mí, el hallazgo más
útil de todo este encargo.

### 3 · Nox tiene dos capas, no una

```
2026-09-04  64e7d9e2  kiritsuguxs  «Initial commit: Yomotsu 0.20.4-Y19»
2026-11-29                        (creación del repositorio actual en ProjectNox-org)
```

El primer commit es de **otro autor** (`kiritsuguxs`) y de **otro proyecto: Yomotsu 0.20.4**. Y el
repositorio que hoy es `ProjectNox-org/project-nox-app` se creó el **2026-11-29**, tres meses después.
Es decir: Nox pasó por al menos dos alojamientos, y el código que hoy corre viene de Yomotsu.

**Esto hay que decirlo con cuidado porque Nox es su repositorio y usted es admin allí:** no es una
crítica, es un dato de linaje. Si en algún momento se traslada el issue del `libVersion` a Nox (cosa
que hoy no toca, porque allí no se traslada), el destinatario correcto del origen es Yomotsu, no Nox.

---

## Mapa final del linaje, en una línea cada uno

```
2015-09-24  inorichi     Tachiyomi «Initial commit»
              ├──→ kisara           (10.696 commits, historial intacto)
              └──→ ShinKu           ( 9.771 commits, historial intacto, árbol reescrito al 96 %)

2020-01-30  Koitharu     Kotatsu «Initial commit»
              └──→ Kototoro         ( 8.458 commits; skepsun firma desde 2025-10-28;
                                     quedan 109 ficheros de Kotatsu vivos, 81 en parser-api)

2026-01-23  salmanbappi  AniZen «Initial commit»   ← nace limpio, sin historia previa
2026-09-04  kiritsuguxs  Yomotsu 0.20.4-Y19
              └──→ Nox              (708 commits; repositorio actual creado 2026-11-29)
```

---

## Consecuencia práctica para los issues ya publicados

| issue publicado hoy | ¿sigue siendo correcto? |
| :--- | :--- |
| Mihon **#4410** (libVersion) | **sí**, y ahora más fuerte: kisara y ShinKu descienden del commit de 2015, así que el `\|\|` heredado viene de esa línea |
| kisara **#3** (prefijo y firma) | **sí**; su historial es el de Tachiyomi, así que el defecto no es de ifritraen |
| AniZen **#116** (comentario de propagación) | **sí**, y con un matiz nuevo: AniZen nació limpio y **adoptó** el defecto al copiar el árbol, que es un caso más demostrable que «lo heredó» |
| ShinKu **#70** (informe largo) | **sí**; su punto sobre «no se depuró la base» gana la prueba de los 9.771 commits |

No hay que corregir ninguno. Pero el matiz de AniZen merece añadirse al hilo, porque cambia la
naturaleza del reporte: no es «heredaste un bug de diez años», es «copiaste un árbol y con él un
defecto que tu base no tenía». Son cosas distintas y la segunda es más fácil de arreglar.
