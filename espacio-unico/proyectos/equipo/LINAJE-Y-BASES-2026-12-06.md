# Linaje real · quién hereda de quién, medido hoy (versión 2, corregida)

*2026-12-06, segunda versión. La primera versión de este documento afirmaba que «el historial de
commit viejo no existe en git» para los seis proyectos. **Eso es verdad para cinco y falso para
Kototoro**, y la corrección es la parte más valiosa tienen estas páginas. Todo lo demás está medido
con la API y con `git`, no deducido del nombre del proyecto.*

---

## Corrección 1 · «no son forks» es cierto; «no hay historial» es falso para Kototoro

Los seis devuelven `fork=False`, `parent=None`, `source=None` en GitHub. Eso es un hecho:

| proyecto | default | fork | ramas | stars | creado | último push |
| :--- | :--- | :---: | ---: | ---: | :--- | :--- |
| `Kototoro-app/Kototoro` | `devel` | False | **65** | 744 | 2025-10-28 | 2026-12-06 |
| `salmanbappi/AniZen` | `master` | False | **4** | 206 | 2026-01-23 | 2026-12-06 |
| `Harrys-HQ/ShinKu` | `main` | False | **1** | 57 | 2026-02-19 | 2026-11-28 |
| `ifritraen/kisara` | `main` | False | **21** | 2 | 2026-07-06 | 2026-10-01 |
| `ProjectNox-org/project-nox-app` | `main` | False | **5** | 7 | 2026-11-29 | 2026-12-06 |
| `RookieEnough/Orion-Data` | `main` | False | **2** | 111 | 2025-11-20 | 2026-12-06 |

**Pero Kototoro conserva el historial entero, y lo he comprobado commit a commit:**

```
primer commit alcanzable ......... 2020-01-30  "Initial commit" (Koitharu)
último ........................... 2026-12-06
commits alcanzables desde devel .. 8.458
```

Autores, por número de commits — **dos linajes firmando en el mismo historial**:

```
3.400  skepsun        ← la generación actual (empieza 2025-10-28)
2.957  Koitharu       ← el autor original de Kotatsu (desde 2020-01-30)
  285  Zakhar Timoshenko
   95  J. Lavoie
   86  Макар Разин
```

Y el punto exacto donde se separa, que es lo que usted pedía ver:

```
2025-10-28  c37458d43  skepsun  Add foldable device support (auto two-page)
2025-10-28  e73f077dc  skepsun  remove unnecessary summary
2025-11-04  082db2a6b  skepsun  add: WebDAV integration (auto sync)
```

Es decir: **Kototoro no es un fork de Kotatsu en el sentido de GitHub, pero es un fork de Kotatsu en
el sentido real**, y el 2025-10-28 alguien tomó el árbol de Kotatsu y empezó a firmar encima. Los 2.957
commits de Koitharu siguen dentro. Eso hace de Kototoro el único de los seis cuyo origen es
**auditable hasta el primer commit**.

## Corrección 2 · el predecesor de Kototoro tiene nombre, y es Kotatsu

La rama más antigua que sobrevive en el repositorio es `foldable_double_page`, del 2025-10-28, y su
árbol es **Kotatsu puro**:

```
ficheros con ruta "kotatsu" ... 1.060
ficheros con ruta "skepsun" ...     0
ficheros con ruta "kanade"  ...     0
```

Y en el árbol actual de `devel` **siguen vivos 109 ficheros con ruta `org/koitharu/kotatsu`** (81 de
ellos en `parser-api/`). Es decir, el motor de parseo de Kototoro es todavía el de Kotatsu. No es una
herencia histórica: es una dependencia viva.

---

## Las tres herencias de Kototoro, medidas en `devel` (`b762f51`)

```
org/skepsun/kototoro       4.466 ficheros   ← lo propio (y lo que reescribió skepsun)
org/koitharu/kotatsu         109 ficheros   ← Kotatsu, VIVO (81 en parser-api)
eu/kanade/tachiyomi           82 ficheros   ← Mihon/Tachiyomi
tachiyomi                     99 ficheros
mihon-desktop-compat          21 ficheros
mihon-ios-shims                1 fichero
fixtures/tsundoku-14-*         4 fixtures   ← Tsundoku (formato de backup, ver más abajo)
fixtures/tsundoku-16-*         1 fixture
```

**Lo que esto significa, sin adornos:** el motor de extensiones que falla (#849, índice legacy) está
en un paquete heredado de Tachiyomi; el motor de parseo está en un paquete heredado de Kotatsu; y hay
compatibilidad explícita con tres generaciones anteriores. Los tres linajes están vivos **a la vez**.

**Y una precisión que me debo:** `fixtures/tsundoku-*` son **fixtures de test**, no código de
Tsundoku. Tsundoku entra como *formato de backup que hay que seguir leyendo*, no como ancestro. Decir
lo contrario era la inferencia que dejé abierta en la versión 1; ya está medida.

---

## Kisara y Nox: Mihon heredado, con otra proporción

```
ifritraen/kisara               4.095 ficheros
  eu/kanade/tachiyomi          1.764
  eu/kanade (dominio)          1.824
  mihon                          156
  kotatsu                         81
  aniyomi                          8

ProjectNox-org/project-nox-app 2.615 ficheros
  eu/kanade/tachiyomi            923
  eu/kanade (dominio)          1.232
  mihon                          105
```

Kisara arrastra también un trozo de Kotatsu (81 ficheros) pese a ser un lector de MPV. Nox es casi
todo `eu/kanade`: un Mihon con capas.

`RookieEnough/Orion-Data` son **40 ficheros**: no es una aplicación, es un índice de datos.

---

## Estado del clonado y del disco

| proyecto | clon | commits | ramas | veredicto |
| :--- | :--- | ---: | ---: | :--- |
| Kototoro | `/var/tmp/taller/kototoro` | **8.458** | 65 (original) | **historia completa, hasta 2020** |
| ShinKu | `/var/tmp/taller/shinku` | 1 | 3 | superficial |
| AniZen | `/var/tmp/taller/anizen` | 2 | 5 | superficial |
| Nox | `/var/tmp/taller/nox` | — | — | pendiente de completar |
| kisara | — | — | — | **sin clonar** |
| Orion-Data | — | — | — | innecesario (40 ficheros) |

Disco: **3,0 GB libres de 25 GB (88 % usado)**. Por eso kisara y Nox se miden por API, que para «qué
existe y con qué contenido» da el mismo dato y no consume disco. Lo que la API **no** da es autoría por
línea ni antigüedad, y eso está dicho donde afecta.

---

## Las 65 ramas, medidas por primera vez con el árbol correcto

Versión 1 de este documento decía «no he mirado las 65 ramas». Ya están miradas, y el resultado es
que **33 tienen commits fuera de `devel`**:

| rama | commits propios | fecha | qué es |
| :--- | ---: | :--- | :--- |
| `feat/page-display-options-tmdb-desktop-search` | 9 | 2026-11-18 | la más adelantada |
| `feat/space-one-step-workbench` | 7 | 2026-07-21 | función «space», 7 commits, nunca fusionada |
| `skepsun/perf-details-transition-benchmark` | 6 | 2026-11-23 | banco de rendimiento |
| `feat/ios-settings-reader-polish` | 5 | 2026-11-25 | pulido iOS |
| `kettu/ios-3` | 4 | 2026-12-06 | **activa hoy**, de otro colaborador |
| `foldable_double_page` | 2 | **2025-10-28** | **la primera rama: el árbol de Kotatsu** |
| `entity_graph` | 1 | 2026-04-16 | el commit suelto más antiguo |
| … y 26 más | 1–3 | | |

Las otras 32 ramas no tienen nada que `devel` no tenga. **Eso no es basura: es el historial de cómo se
llegó hasta aquí**, y ahí sí aparece lo que usted busca —decisiones tomadas y nunca revisadas—, del
tipo «abril de 2026, un experimento de grafo de entidades con un solo commit, abandonado».

---

## Lo que sigue sin respuesta, y no lo voy a inventar

- **El linaje de AniZen por git.** Su clon es superficial (2 commits). Para saber si arrastra un
  historial anterior hace falta clonar en profundidad o usar la API de commits pagina a pagina.
- **ShinKu igual**: 1 commit en el clon, y GitHub dice `fork=False`; si tiene historia anterior, no la
  he medido.
- **Por qué `kettu/ios-3` tiene commits de hoy y no está fusionada** — no he mirado qué contienen.
