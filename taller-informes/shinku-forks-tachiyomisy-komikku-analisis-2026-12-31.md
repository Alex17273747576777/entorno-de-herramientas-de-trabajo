# Análisis estático de forks TachiyomiSY/Komikku para ShinKu

**Fecha de corte:** 2026-12-31. **Método:** GitHub CLI/API solo lectura, consulta de README, árboles recursivos, issues/release listados; contraste estático con las bases de taller y rutas puntuales del checkout local ~/projects/ShinKu. No se ejecutaron Gradle, builds, pruebas, descargas de toolchain ni se abrió ningún issue. No se usó Codeberg. Las ideas se describen como conceptos; no se reutilizan código ni assets.

## 0. Resumen comparativo y fiabilidad

| Fork | Identidad / linaje declarado | Actividad observable | Licencia observable | Tamaño estructural estimado | Señales |
|---|---|---|---|---|---|
| [sl1pstream/psydoku](https://github.com/sl1pstream/psydoku) | Fork/rebrand de Komikku, basado a su vez en TachiyomiSY/Mihon; README dice que main integra komikku-testing integration/search-trackers. | pushedAt 2026-12-31; 9 stars, 0 forks; releases hasta v1.14.3.20261230.2158 (2026-12-31 UTC). | Apache-2.0 según API y README. | Árbol grande: app, domain, data, presentation-core, recursos y pruebas. La respuesta recursiva se truncó; no afirmo recuento exacto. | Fork activo. README separa adiciones declaradas de herencias de Komikku/SY/Mihon. |
| [AlexZorzi/MihonLift](https://github.com/AlexZorzi/MihonLift) | App auxiliar que procesa capítulos descargados por Mihon y forks; no es una bifurcación del lector. | pushedAt 2026-12-10; 6 stars, 0 forks; v1.0.2 latest (2026-12-02), además de releases preliminares de modelos. | Apache-2.0 según API. | App Android independiente con Kotlin/C++, muchos modelos y directorios third_party por ABI; huella de assets/modelos alta. | Upscaling local GPU/NPU, respaldo de originales, preview, prueba de motor y modelo por manga/color. |
| [Liv-Coder/Miyo](https://github.com/Liv-Coder/Miyo) | README dice que no es fork ni marketplace; producto Celora. El repo público ofrece docs/branding/releases, no el source de la app. | pushedAt 2026-11-12; 8 stars, 0 forks; v1.2.1 latest (2026-11-10). | API Other; README distingue materiales de marketing MIT del APK propietario. | Árbol público pequeño (README, changelog, seguridad, assets); el source de app no está publicado. | Funciones de manga anunciadas, pero no verificables en implementación. También novelas/TTS, fuera de alcance. |
| [MR-LORD-REX/mangora](https://github.com/MR-LORD-REX/mangora) | Lector Android de manga/manhwa con extensiones Tachiyomi; React Native/Expo y módulos Android. | pushedAt 2026-11-13; 9 stars, 2 forks; v0.0.8 latest (2026-11-02), secuencia v0.0.3–v0.0.8. | AGPL-3.0 según API y LICENSE.txt. | Árbol grande pero legible: TS/Expo, Kotlin, docs/arquitectura, scripts y assets; no se declara conteo exacto. | OCR local y traducción se anuncian; rutas de features, módulos Android y docs respaldan presencia de implementación. |

**Fiabilidad.** gh repo view acredita metadatos al consultar, no continuidad ni funcionamiento. README = afirmación del autor. Ruta/símbolo en árbol = presencia de artefacto, no ejecución ni calidad. No se instalaron APKs. En Psydoku el README mezcla adiciones propias con funciones heredadas; esas listas no prueban origen exclusivo. Miyo es el caso más limitado: no hay código app para contrastar. Algunas respuestas recursivas se truncaron; no se inventan conteos. No hubo 403 en las consultas gh realizadas.

## 1. Hallazgos por fork

### 1.1 Psydoku

El README separa “Psydoku additions (from sl1pstream's integration branch)” de funciones propias de Komikku y heredadas de Mihon/SY. La atribución sigue siendo del README: la rama integration/search-trackers puede contener trabajo compartido. Feed, merge, smart update, categorías y trackers heredados no se presentan como novedades.

| Diferencia/candidata | Evidencia y madurez | Alcance |
|---|---|---|
| Descarga de rango personalizado | README: elegir capítulo inicial/final; atribuye el port a Yokai/TachiyomiJ2K. Árbol contiene áreas/modelos de descarga, pero no inspeccioné el selector específico. Anunciada; implementación puntual y release notes no verificadas. | Manga-only. No proponer sin comprobar que ShinKu carece de equivalente. |
| Logros y recap de lectura | README afirma 51 logros, animación/sonido, objetivo rotativo y recap mensual/anual. Árbol: app/src/main/java/eu/kanade/tachiyomi/data/achievement/*, domain/.../Achievement*, domain/.../ReadingRecap.kt, ReadingRecapCalculator.kt, RecapStory*, RecapHistoryScreen.kt y tests. Estructura presente; tests no ejecutados. | Capítulos/lectura manga; filtrar comic/manhua/manhwa/imagen en ShinKu. |
| Keep-alive opt-in | README lo anuncia; árbol contiene app/src/main/java/eu/kanade/tachiyomi/data/keepalive/KeepAliveService.kt. Presencia en árbol, runtime no verificado. | Manga, con riesgo de batería y restricciones Android. |
| Trackers, cards y filtros Merged/Stale/Language | README lo anuncia; árbol incluye ShareCardPreferences.kt y código de recap/idioma. La presencia puntual de cada tracker no se verificó. ShinKu ya presenta mecanismos relacionados; no asumir brecha. | Manga, posible duplicación y privacidad. |
| Feed, agrupación, migración, filtros y merge | El README los atribuye a Komikku/SY/Mihon, no a Psydoku. Evidencia declarada de herencia, no novedad del fork. | Manga; no re-sugerir. |

### 1.2 MihonLift

| Función | Evidencia y madurez | Alcance |
|---|---|---|
| Upscaling local reversible de capítulos descargados | README describe respaldo y restauración de originales. Árbol: storage/LibraryScanner.kt, ChapterIo.kt, ImageFiles.kt, engine/PageUpscaler.kt, UpscaleEngine.kt, ModelStore.kt, ui/compare/CompareScreen.kt; assets Real-CUGAN y backends LiteRT/QNN. Releases v1.0.0–v1.0.2; implementación extensa, sin prueba propia. | Manga/imagen; muta archivos de biblioteca externa. |
| Modelo por título y para páginas a color | README lo afirma; catálogo/manifests y settings de modelos en árbol. No se comprobó cada regla. | Manga/imagen. |
| Comparativa, preview y fallback NPU/GPU | README lo declara; ui/compare, EngineTestScreen.kt y backends presentes. Resultado/calidad sin verificar. | Imagen. |

La escritura in-place, modelos binarios y SDKs de vendors son superficie alta. Idea limpia futura: mejora opcional sobre copias con interfaz y benchmark propios. Se descarta para triage actual; no se auditó licencia de cada modelo/dependencia.

### 1.3 Miyo

README describe exploración multi-source, biblioteca local, progreso, descargas, lector vertical, mejora de imagen opcional, playlist y updater. Son afirmaciones, no código inspeccionable. Release 1.2.1 afirma mejoras de scroll/progreso/filtros, no verificables aquí. TTS/novelas quedan fuera. README niega que sea fork: no puede clasificarse como delta de Tachiyomi/Komikku. APK propietario/licencia Other: no derivar código, arte ni diseño; no generar borrador.

### 1.4 Mangora

| Función | Evidencia y madurez | Alcance |
|---|---|---|
| Traducción de página, incluida opción IA | README Highlights; árbol app/settings/translation.tsx, translation-queue.tsx, src/features y repositorio de traducción; docs/architecture/features/translation-and-vision.md. Presente en estructura/docs, releases v0.0.x; no ejecutado. | Imagen manga; explicitar proveedor/red. |
| OCR local | README lo afirma; app/settings/ocr-models.tsx, docs de vision/traducción y modelos/infraestructura en árbol. Presencia estructural, exactitud/latencia no verificadas. | Manga/comic imagen. Duplicado de #94 y capas #144/#146/#147. |
| Descargas CBZ y cola/servicio | README y rutas DownloadService.kt, src/features/downloads, downloadRepository.ts y docs. Presencia amplia; flujo no inspeccionado en detalle. | Manga; ShinKu ya tiene superficies de descargas/CBZ. |
| Extensiones/lector | README anuncia compatibilidad; ExtensionHost.kt, puente eu.kanade.tachiyomi.*, lector tiled y ADR de reader en árbol. | Manga; relacionado con core existente, no propuesta nueva. |

## 2. Viabilidad en ShinKu

Contraste local acotado: LibraryScreenModel.kt usa GetMergeGroupMemberships y dedupeByMergeGroup; ReaderViewModel.kt y MangaScreenModel.kt ya tienen flujos de recap; SourceHealth.kt implementa stale. No se infiere más arquitectura.

| Candidata | Encaje/esfuerzo | Riesgo/duplicación | Veredicto |
|---|---|---|---|
| Completar logros/recap | ShinKu ya tiene recap por título/reader y #145 abierto para logros. Esfuerzo medio: eventos idempotentes, almacenamiento, UI. | Presión de uso, privacidad, animación; #145 impide issue nuevo. | Adaptar refinado como comentario a #145. |
| Rango de descarga | Encaja con capítulos/cola; esfuerzo bajo-medio, pero no se probó que falte en ShinKu. | Puede estar heredado o implementado. | Solo documentar/diferir hasta búsqueda concreta. |
| Keep-alive | Requeriría medir cancelación y política OS antes de servicio nuevo. | Batería, foreground service y notificaciones. | Descartar por ahora. |
| Upscaling | Integración separada/reversible, esfuerzo alto. | Modelos, tamaño, calor, SAF, archivos originales y licencias no auditadas. | Solo documentar, no issue. |
| OCR/traducción | #94 y #144/#146/#147 ya cubren OCR/translation; Mangora no cambia deduplicación. | Duplicación y datos sensibles; AGPL no se usa como código. | Descartar issue nuevo; comentario solo si se prueba brecha específica. |
| Filtros, idioma, stale, merged | Cimientos y checkout muestran mecanismos relacionados/presentes. | Mismo nombre no prueba semántica; riesgo de duplicación. | Descartar salvo brecha demostrada. |
| Novelas/TTS/video | Fuera del alcance manga/comic/manhua/manhwa/imagen. | Contaminación explícita. | Descartar. |
| Fuentes/lector vertical/descubrimiento | Core actual y #77 ya cubren ideas generales de hub/filtros/guías. | Duplicación. | Descartar. |

Los veredictos son diseños limpios. Apache-2.0 no aclara licencias individuales de modelos/assets de MihonLift; AGPL-3.0 Mangora no se usa como fuente de código; Miyo no ofrece source de la app. No copiar código, textos, assets, iconos ni layout distintivo.

## 3. Borrador refinado — comentario en #145

Única candidata aprobada. No issue nuevo. Texto para pegar:

~~~markdown
### Suggested refinement: make the first achievement pilot event-backed and low-pressure

Psydoku's public README describes an achievement catalogue and reading recap surfaces. I am not proposing to port its code, copy artwork, or add a second feature request. ShinKu already has open issue #145, so this is a narrower implementation sequence for that discussion.

#### Describe your suggested feature

Start #145 with a small, original catalogue of manga/comic/manhua/manhwa/image-reading achievements whose progress is derived from existing local reading events. Keep every condition inspectable and every celebration optional. Do not introduce streak penalties, time pressure, or novel/video events.

#### Technical proposal and steps

1. Inventory existing local events that can support each condition; defer unsupported conditions instead of collecting page/title content.
2. Define a versioned, deterministic catalogue: stable ID, description, threshold, event kind, eligibility scope, and catalogue version. Keep copy and graphics original.
3. Compute progress idempotently from the minimum local counters needed. Define how restore/import and reinstall avoid duplicate awards before choosing persistence.
4. Pilot a compact achievements screen and opt-in detail/celebration. Respect reduced motion, mute, hide, and reset controls; no permanent reader overlay in phase one.
5. Add backup compatibility only after deciding whether unlock state is derived or user-owned; do not silently change backup semantics.

#### Risks and mitigation

- Reading incentives can pressure users: no streak loss, countdown, or punitive decay; make the feature hideable and celebrations configurable.
- Event gaps can tempt excessive telemetry: defer unsupported conditions; do not log titles, page text, or images.
- Imported backups can duplicate awards: use stable IDs and idempotent reconciliation with explicit migration policy.
- Art can become blurry or inaccessible: create original scalable assets, provide text labels, and check contrast in light/dark themes.

#### Success metrics

- Every shipped condition is reproducible from documented local events and yields the same progress after restart/import.
- No duplicate unlocks in migration/restore fixtures.
- Zero reading-content fields added to achievement persistence or telemetry.
- Users can find and disable celebration/motion controls; accessibility review finds no blocking contrast or motion issue.

#### Phased pilot

1. Feasibility: event-to-condition matrix and privacy review; no UI or new event collection.
2. Local MVP: a few conditions supported by current events, catalogue and progress detail; no sharing.
3. Presentation: optional celebration, reduced-motion and hide/mute settings; validate compact and large displays.
4. Expansion: add conditions only when event coverage and restore behavior are demonstrated.

#### Acceptance criteria

- Each achievement states eligibility, progress source, threshold, and catalogue version in accessible text.
- Progress is deterministic and unlock writes are idempotent across restart and supported restore paths.
- Feature covers only manga, comics, manhua/manhwa, and image-reading activity.
- No streak penalty, forced celebration, cloud dependency, title/page content capture, or copied upstream asset.
- A user can hide achievements and disable animation without losing reading data.

#### Contingency

If current events cannot support a condition, remove or defer it instead of collecting detailed history. If restore semantics cannot be made idempotent, keep progress derived and omit persisted unlock state from the pilot. If accessibility issues remain, ship the catalogue without animated celebrations.

#### Lessons / review

After two releases, review event coverage, duplicate-unlock reports, use of hide/mute controls, and accessibility feedback. Remove confusing or pressuring conditions; document changes without exposing individual reading history.

#### Other details

This is an implementation refinement for #145, not a new ticket. Public references identify only a general product pattern; no code, text, artwork, or assets are proposed for reuse. Check the implementation against current issue history and backup policy before coding.

#### Ready for triage

- [x] Description, scope, criteria, risks, metrics and phased pilot included.
- [x] Reproduction: not applicable; this is a feature refinement in existing #145.
- [x] Original-repository history reviewed read-only: #145 is open; #144/#146/#147 cover separate OCR/translation work; #77/#94 reviewed for overlap. No new issue proposed.
- [ ] Jarvis internal review pending; no issue/comment submitted.
- [x] Suggested label: enhancement (refinement comment; confirm repository taxonomy during triage).
~~~

## 4. Descartes

| Fork/función | Motivo |
|---|---|
| Psydoku achievements como issue nuevo | Duplicaría #145; solo comentario refinado. |
| Psydoku Merged/Stale/idioma | Posibles mecanismos existentes; no trasladar nombres sin demostrar gap. |
| Psydoku Feed/agrupación/migración/merge | README los atribuye a Komikku/SY/Mihon; herencia o duplicación. |
| Psydoku keep-alive | Beneficio no medido; batería/restricciones OS. |
| Psydoku Shizuku/share cards/tracker local | Dependencias, privacidad y necesidad no demostrada. |
| MihonLift upscale | Alto esfuerzo y licencias/modelos/calor/almacenamiento sin auditoría. |
| Miyo features | Source app privado; no se verifica implementación. Novela/TTS además fuera de alcance. |
| Mangora OCR/traducción | Duplicaría #94 y #144/#146/#147; no issue nuevo. |
| Mangora descargas/CBZ/extensiones/lector | No identifica una brecha de ShinKu. |

## 5. Orden recomendado

1. Quick win documental: llevar el comentario refinado a #145 tras revisión interna; no abrir issue.
2. Antes de ampliar: matriz de eventos actuales → condiciones y política de backup/restore; decidir derivado frente a persistido.
3. Piloto visual: pocas condiciones, sin compartir ni overlay; medir legibilidad, no horas de lectura.
4. Después, verificar con búsqueda concreta si falta rango de descarga antes de proponerlo.
5. Largo plazo: upscale como proyecto separado con licencias, benchmark térmico/espacio y reversión propios.

## 6. Incógnitas, límites y consultas reproducibles

- Psydoku rango de descarga y varios filtros: README más árbol parcial; no se inspeccionó símbolo/flujo completo.
- MihonLift: no se auditó licencia por modelo/runtime ni se probó hardware.
- Miyo: source del APK privado; claims de producto no verificables. Árbol público no representa tamaño de app.
- Mangora: archivos y docs visibles, pero no se validó cada ruta. La serie v0.0.x justifica cautela, no juicio de calidad.
- Issues ShinKu abiertos consultados incluyen #144–#155; #145 es abierto y destino del comentario. También se revisaron #61 y cierres #33/#58/#71/#74/#77/#82/#94/#102/#124. #61 no es destino de estas candidatas.
- No hubo 403; salidas recursivas truncadas, así que no hay conteos exactos.
- Harrys-HQ/ShinKu se usó solo para issues; checkout local ShinKu se consultó puntualmente, sin cambios.

Consultas reproducibles:

~~~sh
gh repo view sl1pstream/psydoku --json name,description,licenseInfo,pushedAt,stargazerCount,forkCount,defaultBranchRef,url
gh repo view AlexZorzi/MihonLift --json name,description,licenseInfo,pushedAt,stargazerCount,forkCount,defaultBranchRef,url
gh repo view Liv-Coder/Miyo --json name,description,licenseInfo,pushedAt,stargazerCount,forkCount,defaultBranchRef,url
gh repo view MR-LORD-REX/mangora --json name,description,licenseInfo,pushedAt,stargazerCount,forkCount,defaultBranchRef,url
gh api repos/OWNER/REPO/readme
gh api repos/OWNER/REPO/git/trees/main?recursive=1
gh release list -R OWNER/REPO --limit 8
gh issue list -R Harrys-HQ/ShinKu --state open --limit 100 --json number,title,labels
gh issue view 145 -R Harrys-HQ/ShinKu
gh issue view 94 -R Harrys-HQ/ShinKu
~~~

## Verificación del artefacto

Se escribió contenido sustantivo en secciones 0–6 y un borrador completo en inglés. No se abrieron issues ni comentarios. No se hicieron builds ni tests por instrucción expresa.
