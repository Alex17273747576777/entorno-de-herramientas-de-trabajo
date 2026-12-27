# Traslado a los originales · 2026-12-06 (cerrado)

*Estado: **20 issues abiertos en los clones → 0**. Cada tema vive ahora en el repositorio original,
verificado contra su árbol vivo y leído de vuelta byte a byte. Este documento se conserva como
registro de qué se publicó, dónde, y qué se corrigió por el camino.*

---

## Mapa final · clon → original

### Kototoro (`Alex17273747576777/Kototoro` → `Kototoro-app/Kototoro`, base `devel` `b762f51`)

| clon | tema | destino | bytes | idéntico |
| --- | :--- | :--- | ---: | :---: |
| #7 | calidad de re-codificado fija en q92 | **#852** | 1.815 | ✅ |
| #23 | 23 tests JUnit 4 ignorados por `useJUnitPlatform()` | **#853** | 2.423 | ✅ |

### AniZen (`Alex17273747576777/AniZen` → `salmanbappi/AniZen`, base `preview` `867d3970`)

| clon | tema | destino | resultado |
| --- | :--- | :--- | :--- |
| #1 | CI sin tests | #117 | confirmado, acotado a «ningún workflow lanza tests» |
| #2 | `baseline-prof.txt` ajeno | #118 | **corregido: 37.789 líneas, 0 del proyecto** (no 5.485) |
| #3 | detekt sin baseline | #119 | **retirado · falso positivo** |
| #4 | `toAnimeUpdate` es `suspend` | #120 | no reproducible en `preview` → corregido en público |
| #5 | dos tests de `:domain` | #105 | comentario, no duplicado |
| #6 | hide-in-library | **#121** | reescrito: la preferencia es global, la aplicación es una pantalla |
| #7 | actualización de extensiones | **#122** | reescrito: no es «hilo principal», es concurrencia sin límite |
| #8 | extensión duplicada | **#123** | confirmado con línea; el filtro de instaladas ya existía |
| #9 | `InMemoryPreferenceStore` | #116 | #101 del original ya lo reportó y cerró; citado, no resucitado |

### ShinKu (`Alex17273747576777/ShinKu` → `Harrys-HQ/ShinKu`, base `main` `67434a0`)

| clon | tema | destino |
| --- | :--- | :--- |
| #1, #2, #3, #4, #5, #7, #9 | CI, spotless, baseline, módulos, paquetes | **#70** (informe largo, 5.854 B) y **#69** (corregido en el hilo) |
| #6 | seis ramas atrasadas | **retirado**: el original tiene una sola rama |
| #8 | motor del lector | #69 / #70 |

---

## Lo que estaba mal en lo que publiqué, y cómo quedó

**1. «0 ejecuciones de CI» (ShinKu #69).** Cifra de mi fork, no del original.

```
Harrys-HQ/ShinKu            237 runs · 4 del workflow CI · todos en ramas · todos failure · 0 en main
Alex17273747576777/ShinKu     0 runs
```

Corregido en el hilo con la tabla. El punto de fondo sobrevive y sale mejor: `build_push.yml` —el
único que ejecuta `testReleaseUnitTest`— se dispara con `branches: [release]`, rama que no existe.

**2. «detekt falla por baseline ausente» (AniZen #119).** Falso. Detekt sale `success` en los 30
runs recientes de `preview`; los dos fallos del periodo son `Build Preview APK`. Issue cerrado como
`not_planned` con el motivo escrito.

**3. «5.485 líneas» (AniZen #118).** Real: **37.789**, y **0** de ellas del proyecto. Confirmado en
público con el mejor dato, no con el mío.

**4. «se aplica en un solo fichero» (AniZen #6 → #121).** La preferencia es global
(`SourcePreferences.kt:108`) y está en Ajustes (`SettingsBrowseScreen.kt:48`). Lo que sí se sostiene:
`git grep hideInLibrary` devuelve **un** fichero. El issue pasó de parche a pregunta de producto.

**5. «corre en el hilo principal» (AniZen #7 → #122).** Falso: `ExtensionInstaller.kt:47` es
`CoroutineScope(Dispatchers.IO)`. Lo real es `forEach(::updateExtension)` sin `Semaphore` ni `Mutex`.
Lo corregí **antes** de publicar, y el informe lo dice en su primera línea.

---

## Evidencia que mejora la de mi clon

- **ShinKu, formato:** el log del run `44744820098` dice `:data:spotlessKotlinCheck FAILED` y
  «Violations also present in 15 other files» → **16 ficheros, y el bloque es `:data`**. Mejor que
  mi proxy de medición, y es del repositorio del destinatario.
- **ShinKu, módulos:** 9 de 12 sin un solo `*Test.kt` (`app` 50, `domain` 11, el resto 0).
- **ShinKu, paquetes:** 1.536 `.kt`, 4 sin `package`, **25** con carpeta ≠ paquete.
- **AniZen, detekt:** `config/detekt/detekt-baseline.xml` no existe y da igual.

---

## Duplicados comprobados antes de publicar

- AniZen #101 (cerrado) → el `TODO` de `InMemoryPreferenceStore.kt:51` sigue vivo en `preview`; se
  cita, no se reabre.
- AniZen #105 (abierto) → `toAnimeUpdate` es `suspend` en `domain/.../FetchInterval.kt:17`; comentario.
- Kototoro #589 / #572 → tocan calidad de vídeo y de imagen animada, no el q92 del
  super-resolution; **#852 es distinto**.
- ShinKu → ninguno de los seis temas existía en el original.
- Nox #32–#40 → cerrados por el mantenedor «not planned, by project decision»; no se tocan.

---

## Cierre de los clones

Los 20 se cerraron con `state_reason: completed` y un comentario en cada uno apuntando al número del
original. Barrido final de los 13 repositorios propios: **0 issues abiertos**.

Quedan **2 PRs abiertos en el clon de Kototoro** (`#24`, `#25`): son PRs, no issues, y no formaban
parte de este encargo. Están identificados y sin tocar.
