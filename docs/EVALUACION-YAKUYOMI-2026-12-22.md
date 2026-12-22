# Evaluación de Yakuyomi · 2026-12-22

**Clon:** `joyeli/Yakuyomi` @ `1c3ebcc` (2026-12-21) · **Licencia:** GPL-3.0 (`LICENSE-YAKUYOMI.md`) · **Fork de:** mihon
**Método:** los seis pasos pedidos, con lo que este entorno puede hacer y lo que no, declarado.

---

## 0 · Ficha medida

| Dato | Valor |
|---|---|
| ★ / forks | 45 / (ver API) |
| Último push | 2026-12-21 (ayer) |
| Módulos Gradle | 14 |
| Ficheros `.kt` | 994 |
| Líneas Kotlin | 125.998 |
| Pruebas declaradas (`@Test`) | 270 |
| Dependencias declaradas | 113 |
| Submódulo | `yakuyomi-engine` → `joyeli/yakuyomi-engine` (★10, GPL-3.0, push 2026-11-02) |

## 1 · Análisis del código fuente

- Estructura de fork de Mihon con módulos propios (`app`, `core`, `data`, `domain`, `i18n`, `source-api`…): 14 en total.
- **Originalidad con evidencia de código** (no del nombre): términos propios en sus fuentes Kotlin - `translat` en 106 ficheros, `night` 67, `inpaint` 18, `ncnn` 16, `ocr` 16. No es una copia sin más: tiene detección de texto, OCR, borrado y reintegración de la imagen, y modo nocturno.
- El motor de ML vive en un **repositorio aparte** enlazado como submódulo: su auditoría es una tarea separada (aquí solo se midió su ficha).
- Mensajes de commit en los últimos 6 meses: 352 commits, de ellos 203 del autor del fork, 42 de AntsyLich, 37 de renovate-bot, 27 de github-actions, 16 de MajorTanya. Que tire de upstream es normal en un fork.
- Estilo y pruebas: 270 `@Test` declarados; no se ejecutó el linter ni la suite (requiere build).

## 2 · Revisión de la documentación

- `README.md` de 30.498 bytes, con «What makes Yakuyomi different», capturas y una sección **«## Building»**; además `README_zh.md`.
- `CHANGELOG.md` de 76.956 bytes, `CONTRIBUTING.md`, código de conducta y **LICENSE-YAKUYOMI.md** propia.
- Lo que no consta: diagrama de arquitectura formal en `docs/` (no hay carpeta `docs/`); el README describe el producto, no los módulos. Es una carencia documental real, aunque el resto esté muy cuidado.

## 3 · Pruebas de funcionalidad en distintos entornos

**No posible aquí.** No hay forma de compilar ni ejecutar la app en este entorno (Linux, Windows, macOS, contenedores: ninguno disponible para Android). Queda declarado, no simulado.

## 4 · Comparativa con herramientas similares

| | Yakuyomi | ShinKu | Mihon |
|---|---|---|---|
| Licencia | **GPL-3.0** | Apache-2.0 | Apache-2.0 |
| ★ (hoy) | 45 | 62 | 26.440 |
| Último push | 2026-12-21 | 2026-12-21 | 2026-12-21 |
| Módulos | 14 | 12 | no medido |
| `.kt` / líneas | 994 / 125.998 | 1.562 / 213.115 | no medido |
| Tests declarados | 270 | 407 | no medido |
| Dependencias | 113 | 76 | no medido |
| Rasgo único | Traducción con IA **en el dispositivo** (OCR, inpainting) + modo nocturno | Marca propia y herramientas de la casa | Base de referencia del linaje |

La licencia importa para el catálogo: GPL-3.0 no es la misma que la de Mihon (Apache-2.0), y eso debe verse en la ficha.

## 5 · Ritmo de desarrollo

- **352 commits en 6 meses**, 5 autores con peso (aunque uno sea el bot de dependencias).
- Lanzamientos: v0.19.1 (17-ago) → v0.20.0 → v0.21.0/1 → v0.22.0 → **v0.23.0 (8-oct)**. Después del último release sigue habiendo commits (último push: ayer), así que hay desarrollo sin etiquetar.
- Veredicto: **activo**.

## 6 · Detección de vulnerabilidades

- **Dependabot:** no está disponible en ese repositorio («Dependabot alerts are disabled»): se declara y no se inventa un informa de Snyk.
- **Escáner propio** (`vulnerabilidades`, umbral alto): **0 hallazgos de severidad alta**.
- No es un análisis dinámico ni consulta CVE.

## Conclusión

| Criterio | Yakuyomi | Evidencia |
|---|---|---|
| Originalidad / aporte | **Cumple** | 106 ficheros con traducción propia, 18 con inpainting, 16 con ncnn y OCR |
| Mantenimiento | **Cumple** | 352 commits/6 meses, push de ayer, releases recientes |
| Documentación | **Parcial** | README, changelog y contribución; falta arquitectura/diagramas |
| Calidad de código | **No verificada en ejecución** | 270 tests declarados; sin build disponible |
| Licencia | **Declarada** | GPL-3.0, distinta de Mihon |

**Recomendación:** proponerlo a Mikio para revisión con esta evidencia, declarando los huecos (ejecución y arquitectura documentada). Es una aportación original y activa, no una copia.

---

## Anexo · La lista de rechazados, comprobada

| Repo | ¿En el catálogo? | ★ | Último push | ¿Inactivo > 6 meses hoy? |
|---|---|---:|---|---|
| ifritraen/kisara | no | 2 | 2026-10-01 | no (2,7 meses) |
| xkana-shii/komikku | **no** (la única entrada «Komikku» es de `komikku-app`) | 29 | 2026-12-19 | no |
| paperjin/mihon-eink | no | 7 | 2026-11-16 | no |
| Kokuuuuuun/Mihon-desktop | no | 5 | 2026-07-07 | **al límite** (5,5 meses) |
| zsyou/mihon-harmony | no | 9 | 2026-10-26 | no |
| HaoweiLi97/mihon_img_upscale | no | **281** | 2026-12-09 | no |

**Observación honesta:** la ausencia del catálogo coincide con lo que dice el usuario, pero el motivo «abandono prolongado» **no se sostiene hoy por fechas** en ninguno de ellos salvo, al límite, Mihon-desktop. Si se rechazaron por inactividad, convendría revisar el dato; si fue por originalidad o documentación, eso es lo que hay que argumentar caso por caso (el de `mihon_img_upscale`, ★281 y activo, es el más difícil de justificar sin decirlo).
