# Feed de novedades de ShinKu (Crismón) · opciones evaluadas y propuestas

**Fecha:** 2026-12-21 · **Código leído:** `Harrys-HQ/ShinKu` @ `5f13e55` (2.8.12) y `Kototoro-app/Kototoro` @ `1e6857c`, clones locales.
**Regla:** lo que ya existe se dice con su fichero; lo que no se encontró se declara «no encontrado», no «ausente»; lo que no se puede hacer bien, se dice y no se promete.

## 1 · Lo que ShinKu ya tiene (medido, para no duplicar)

| Capacidad | Dónde | Estado |
|---|---|---|
| Feed unificado con fuentes, categorías y búsquedas guardadas | `ui/browse/feed/FeedScreenModel.kt`, `FeedTab.kt`, `presentation/browse/components/FeedCategoryTabs.kt` | **Existe** |
| Filtro del feed por fuente e idioma | `presentation/browse/components/FeedFilterDialog.kt:68-70` | **Existe** |
| Sugerencias personalizadas (franquicia · similitud · fuente · etiqueta) | `ui/browse/feed/PersonalizedSuggestions.kt` | **Existe** |
| Alias de géneros | `ui/browse/feed/GenreFilterHelper.kt` | **Existe** |
| Búsqueda con IA (Gemini, opcional) | `FeedScreenModel.kt:99` (`GeminiVibeSearch`) | **Existe** |
| Pantalla de actualizaciones de la biblioteca | `presentation/updates/UpdatesScreen.kt`, `ui/updates/UpdatesScreenModel.kt` | **Existe** |
| Temas: Monet dinámico, AMOLED, 17+ paletas con nombre | `domain/ui/model/AppTheme.kt`, `domain/ui/UiPreferences.kt:30-37` | **Existe** |
| Modo incógnito | 20 ficheros usan `incognito` | **Existe** |
| Bloqueo biométrico | `ui/security/UnlockActivity.kt`, `util/system/AuthenticatorUtil.kt` | **Existe** |
| Protección de capturas (`FLAG_SECURE`) | `util/view/WindowExtensions.kt` | **Existe (utilidad)** |
| Categorías de biblioteca · manga personalizado | `ui/category/CategoryScreen.kt`, `ui/library/LibraryScreenModel.kt` | **Existe** |
| Estadísticas de lectura (pantalla y modelo) | `ui/stats/StatsScreenModel.kt`, `ui/more/MoreTab.kt:105` | **Existe** |
| Etiquetas personalizadas del usuario | — | **No encontrado** (`grep customTag` → 0) |
| Detección de contenido generado por IA | — | **No encontrado** (`grep isAiGenerated` → 0) |
| Filtros de tipo multimedia, calificación o recuento previo | — | **No encontrado** en el browse |

## 2 · Veredicto por opción

| Opción pedida | Veredicto | Por qué |
|---|---|---|
| Feed único de todas las fuentes | **Ya existe** | Feed con fuentes y categorías; se puede mejorar, no crear |
| Recomendaciones locales con peso a lo reciente | **Parcial** | Hay sugerencias por etiqueta/franquicia; falta puntuación ponderada y explicable |
| Etiquetas con autocompletado, categorías y conteo | **Nueva (núcleo)** | Base para la mitad de lo demás |
| Filtros por foto/vídeo/GIF, calificación, idioma | **Parcial y dependiente de la fuente** | Solo se puede filtrar lo que cada fuente declara |
| Ordenación: fecha, nota, lecturas, aleatorio, tendencia, emergente | **Parcial** | Fecha y aleatorio sí; tendencia/emergente necesitan datos que el dispositivo no tiene |
| Ocultar IA por etiquetas y metadatos | **Nueva, con límite duro** | Las etiquetas se pueden filtrar; «detectar» IA no es fiable |
| Interruptor «ferry/antro/feral» | **Reformular** | Son tus términos, no estándares: se hace con reglas del usuario |
| Modos seguros (+18, furry, mixto) | **Nueva** | `furry` solo aparece en los diccionarios de MangaDex |
| Etiquetas personalizadas estilo Kototoro + JSON | **Nueva** | ShinKu no las tiene |
| Escaneo continuo + push con acciones | **Nueva, pesada** | Requiere WorkManager, permisos y reglas; por fases |
| Resúmenes de capítulos / categorización automática | **Parcial** | Hay IA opcional en la app; resumen local fiable es otra cosa |
| Carpetas de favoritos, notas, arrastrar | **Parcial** | Categorías sí; notas privadas no encontradas |
| Estadísticas por personaje/artista + pesos | **Parcial** | Hay pantalla de estadísticas; falta el desglose por etiquetas y pesos |
| Ocho paletas, Monet, AMOLE, alto contraste | **Parcial** | Ya hay 17+ paletas y Monet; **AMOLE no existe** |
| Barra flotante en tablets | **Nueva** | Solo hay tamaños adaptativos de tarjetas |
| Privacidad por defecto | **Casi todo existe** | Incógnito, biométrico y FLAG_SECURE; proponer solo lo que falte |

## 3 · Las propuestas seleccionadas (ampliadas)

### P0-1 · Sistema de etiquetas personalizadas, con listas blancas y negras

**Qué:** un registro propio de etiquetas del usuario, con reglas que deciden qué se muestra, y perfiles exportables en JSON.

**Modelo (local, SQLite):**
- `etiqueta(id, nombre, categoria, color, alias[])` — categorías: género, temática, autor, estado, editorial…
- `regla(id, etiqueta_id, ambito, accion)` — `ambito`: global o `fuente_id`; `accion`: bloquear o permitir.
- `perfil(nombre, version, json)` — exporta etiquetas + reglas + pesos, con `version` para que pueda migrarse.

**Aplicación:** en el feed, en actualizaciones y en la biblioteca. Prioridad: una regla específica de fuente gana a la global; `permitir` gana a `bloquear` (la lista blanca manda), y se dice en la interfaz.

**UI:** chips con autocompletado agrupadas por categoría y **conteo visible** de obras que llevan cada etiqueta (se calcula de lo ya cargado y se marca como «en lo cargado», no del catálogo entero). Import/export desde ajustes.

**Privacidad:** nada sale del dispositivo; el JSON no contiene historial, solo etiquetas y reglas.
**Pruebas:** regla global vs de fuente; blanca gana; import/export ida y vuelta; conteo correcto con duplicados.
**Éxito:** puedo bloquear una temática y desaparece en el feed y en la biblioteca sin tocar la fuente.

### P0-2 · Filtros de contenido unificados, solo con datos declarados

**Qué:** un panel único con: idioma, calificación de contenido, tipo (foto/vídeo/GIF si la fuente lo da), y **vista previa del número de resultados antes de aplicar**.

**Realidad medida:** la calificación existe en los DTO de MangaDex (`contentRating`), pero la mayoría de fuentes no la declaran. El filtro se aplica a lo que hay y **la pieza declara «sin dato»** en lugar de fingir que cumple.

**Mapeo honesto:** MangaDex usa *safe · suggestive · erotica · pornographic*; no se traduce a PG-13/R/NC-17 como si fuera equivalente: se muestran sus etiquetas y una explicación.
**Conteo previo:** se calcula en el dispositivo sobre los elementos cargados; si el feed pagina, el número es «de lo cargado», y se dice.
**Pruebas:** un ítem sin calificación entra en «sin dato»; el conteo coincide con lo filtrado; no se rompe con etiquetas vacías.

### P0-3 · Modos seguros configurables (adulto · furry · mixto)

**Qué:** presets sobre las reglas anteriores, no interruptores mágicos:
- **Seguro:** bloquea `+18` y `furry`.
- **Mixto:** oculta `+18` pero deja el resto (incluido furry no adulto).
- **Solo +18:** permite `+18` y bloquea el resto de lo marcado.
Cada preset muestra **qué queda habilitado**, con su lista de reglas, y se puede editar.

**Por qué así:** `furry` hoy solo existe como etiqueta textual en los diccionarios de MangaDex; muchas obras no la traen. El preset filtra por etiqueta y declara su cobertura: «3 de cada 10 obras no declaran esta etiqueta».
**Pruebas:** los tres presets aplican y revierten; la cobertura se declara.

### P0-4 · Ocultar contenido IA por etiquetas y metadatos (con límite declarado)

**Qué:** una regla más del sistema (P0-1), con un paquete por defecto: etiquetas con `AI`, `AI-generated`, `stable diffusion`, `midjourney`, `novelai`… y metadatos del fichero cuando existan (XMP/PNG `tEXt`, comentarios de generador).

**El límite, dicho claro:** esto **no detecta** contenido generado por IA. Solo oculta lo que su autor o su etiqueta declaran. Un detector automático daría falsos positivos y falsos negativos; no se promete lo que no se puede medir.
**Pruebas:** una etiqueta `AI` oculta; una obra sin etiqueta no se oculta; el JSON de reglas es editable.

### P1-5 · Recomendación local explicable y con peso temporal

**Qué:** sustituir el peso plano de las sugerencias actuales por una puntuación explícita:

`puntuación = Σ (señal × peso) × e^(−λ · días)`

- Señales: favorito (3), búsqueda (2), descarga (2,5), abierto reciente (1,5), terminado (2).
- `λ` configurable (por defecto, media vida de 30 días) y pesos editables.
- Cada sugerencia muestra **por qué**: «porque buscas X», «porque terminaste Y».

**Datos:** todo del dispositivo (`GetReadingStats` y el historial ya existen: `FeedScreenModel.kt:97`).
**Rendimiento:** se calcula sobre los candidatos cargados, en segundo plano; sin red.
**Pruebas:** la recencia cambia el orden; un favorito pesa más que un abierto; la explicación coincide con la señal que decidió.
**Éxito:** el usuario puede ajustar un peso y ver el cambio en el orden.

### P1-6 · Ordenaciones: lo que se puede y lo que no

- **Se puede hoy:** fecha (ascendente/descendente), valoración local de la comunidad si existe, número de lecturas de tu historial, aleatorio con semilla.
- **No se puede sin datos que no tenemos:** «tendencia semanal» y «creador emergente» exigen popularidad global o un servidor. Alternativa honesta: «tendencia *en tu biblioteca*» y «autor emergente *en lo que sigues*», calculados con tu historial y declarados como tales.
**Pruebas:** cada orden es estable; el aleatorio con la misma semilla repite.

### P1-7 · Estadísticas personales ampliadas

Ya hay pantalla (`ui/stats/StatsScreenModel.kt`). Añadir: influencia de cada etiqueta en el feed (con su peso), actividad por día y hora, y gráficos de barras y líneas. Sin telemetría: solo local. El usuario puede ajustar el peso de cada etiqueta desde el mismo panel.

### P2-8 · Barra flotante en tablets y plegables

Barra inferior flotante que se oculta al desplazar y reaparece con un gesto, con accesos a Inicio · Buscar · Favoritos · Perfil. Se decide por ancho de ventana (`screenWidthDp >= 600`, el mismo criterio que ya usa `DiscoverComponents.kt:297`). Prueba: no tapa contenido, se recupera el estado del feed al volver.

### P2-9 · AMOLE: modo cálido intermedio, medido

No es un modo «entre claro y oscuro» al 50 % (rompería el contraste). Se define como **variante oscura cálida** (fondo marrón muy oscuro, texto cálido) con contraste WCAG medido y declarado para cada par. Se suma a Monet/AMOLED y a las variantes de alto contraste. Prueba: todo texto ≥ 4,5:1 o se avisa.

### P2-10 · Favoritos: notas privadas y organización

Las categorías ya existen. Añadir: **nota privada por favorito** (local, en la base de datos cifrada), arrastrar y soltar entre categorías, y orden alfabético o por fecha de incorporación. Exportable en la copia de seguridad existente.

### P2-11 · Escaneo continuo con notificaciones accionables (por fases)

Fase 1: un `WorkManager` periódico (mínimo 15 min, respetando ahorro de batería) que solo consulta las fuentes con reglas activas, con límite de peticiones y respeto del `robots`/rate limit de cada fuente.
Fase 2: notificación con «Ver» e «Ignorar», agrupable por fuente, **opt-in por regla** (nunca por defecto) y permiso `POST_NOTIFICATIONS` explicado.
Límite: no es «tiempo real»; Android decide cuándo ejecuta el trabajo.

### P2-12 · Resúmenes de capítulos

Un resumen extractivo local (primeras frases, nombres propios repetidos) es posible pero limitado; un resumen generativo exige un modelo. Se propone: resumen **local y declarado como extractivo**, o usar la IA opcional que ya tiene la app (Gemini) solo si el usuario la activa. Nunca enviar texto a un servicio sin consentimiento explícito.

## 4 · Lo que se descarta o se reformula

- **«Detección automática de IA sin intervención»**: no se puede prometer. Se hace por etiquetas y metadatos (P0-4).
- **Interruptor fijo «ferry/antro/feral»**: son tus palabras; se implementa como reglas tuyas (P0-1), no como código con una lista cerrada.
- **«Tiempo real» en el feed**: las fuentes son HTTP bajo demanda; se refresca al abrir o al refrescar, no en vivo.
- **Calificaciones PG-13/R/NC-17**: no son el estándar de estas fuentes; se usan sus ratings y se explican.
- **Notificaciones de contenido no deseado por defecto**: serían spam; opt-in por regla.

## 5 · Cómo continuar

Orden propuesto: **P0-1 → P0-2 → P0-3 → P0-4** (forman un solo sistema) y después **P1-5**. Es trabajo de varias rondas, con pruebas en cada una.

Para llevarlo a Harrys: se puede abrir **un issue de diseño** con este documento como cuerpo, o **un issue por propuesta** con la etiqueta `enhancement`. No he abierto ninguno: publicar en el repositorio de otro requiere tu confirmación. Dímelo y lo hago con su plantilla.

## 6 · Huecos declarados

- No se ejecutó la app: todo es lectura estática del código.
- No se midió rendimiento en el dispositivo.
- Lo «no encontrado» se buscó con `grep` por nombres habituales; podría existir con otro nombre.
