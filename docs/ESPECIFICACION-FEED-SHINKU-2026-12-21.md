# Feed de novedades y filtros de ShinKu (Crismón) · especificación técnica

**Versión 2 · revisión senior · 2026-12-21**
Sustituye a la primera propuesta (`docs/SUGERENCIAS-FEED-SHINKU-2026-12-21.md`), que se conserva como registro.
**Código base:** `Harrys-HQ/ShinKu` @ `5f13e55` (2.8.12). Todo lo que se afirma de ShinKu se midió en ese árbol y se cita con su fichero.
**Propuestas publicadas:** Harrys-HQ/ShinKu [#88](https://github.com/Harrys-HQ/ShinKu/issues/88) (perfil), [#89](https://github.com/Harrys-HQ/ShinKu/issues/89) (filtros), [#90](https://github.com/Harrys-HQ/ShinKu/issues/90) (recomendación) y [#93](https://github.com/Harrys-HQ/ShinKu/issues/93) (interfaz).

---

## 0 · Resumen ejecutivo

El feed de ShinKu ya existe y está bien encaminado: agrega fuentes, tiene categorías, búsquedas guardadas, filtros por fuente e idioma y sugerencias personalizadas. Lo que falta no es «otro feed»: es la **capa de control del usuario** sobre lo que entra (etiquetas y reglas propias), unos **filtros que digan la verdad sobre los datos que las fuentes no traen**, y una **recomendación explicable** en vez de una caja negra.

La propuesta se divide en tres entregables independientes:

1. **Perfil de contenido** (etiquetas + reglas + JSON): la base de todo lo demás.
2. **Filtros y modos seguros** que se apoyan en ese perfil.
3. **Recomendación explicable** con peso temporal y pesos ajustables.

Se descarta explícitamente cualquier «detección de IA» automática: no es medible con fiabilidad y prometerla sería mentir. Se hace por etiquetas y metadatos declarados.

---

## 1 · Alcance

**Dentro:** el feed de descubrimiento (`ui/browse/feed`), la pantalla de actualizaciones (`ui/updates`), la biblioteca en cuanto a filtrado y las preferencias relacionadas. **Fuera:** el lector, las fuentes remotas y cualquier servicio de servidor (no hay backend propio).

**Partes interesadas:**
- **Lector:** quiere encontrar lo que le interesa y no ver lo que no.
- **Harrys (mantenedor):** quiere cambios revisables, con pruebas y sin deuda oculta.
- **Comunidad:** quiere que sus etiquetas se compartan sin enviar datos de nadie.

---

## 2 · Estado actual verificado

| Pieza | Evidencia | Lectura |
|---|---|---|
| Feed unificado con fuentes y categorías | `ui/browse/feed/FeedScreenModel.kt`, `FeedTab.kt`, `presentation/browse/components/FeedCategoryTabs.kt` | Existe; no se recrea |
| Filtro por fuente e idioma | `presentation/browse/components/FeedFilterDialog.kt:68-70` | Existe; sin etiquetas ni calificación |
| Sugerencias personalizadas | `ui/browse/feed/PersonalizedSuggestions.kt` (secciones por franquicia, similitud, fuente y etiqueta) | Existe; sin puntuación explicable |
| Alias de géneros | `ui/browse/feed/GenreFilterHelper.kt` | Existe |
| Búsqueda con IA opcional | `FeedScreenModel.kt:99` (`GeminiVibeSearch`) | Existe; opcional |
| Actualizaciones de biblioteca | `presentation/updates/UpdatesScreen.kt`, `ui/updates/UpdatesScreenModel.kt` | Existe |
| Historial y estadísticas locales | `FeedScreenModel.kt:97` (`GetReadingStats`), `ui/stats/StatsScreenModel.kt` | Existe |
| Base de datos | 26 ficheros `.sq` (SQLDelight) y migraciones en `core/migration` | Existe |
| DI y navegación | Injekt (256 ficheros), Voyager (128) | Existe |
| Etiquetas personalizadas | `grep customTag` → 0 resultados | **No encontrado** |
| Detección de contenido IA | `grep isAiGenerated` → 0 | **No encontrado** |

> «No encontrado» no es «no existe»: se buscó por los nombres habituales. Es un supuesto a confirmar con Harrys (ver §3).

---

## 3 · Supuestos validados (y los que se caen)

| # | Supuesto de la propuesta inicial | Cómo se comprobó | Resultado |
|---|---|---|---|
| S1 | El feed agrega varias fuentes en una pantalla | Lectura de `FeedTab.kt` y `FeedScreenModel.kt` | **Cierto** (con pestañas y categorías) |
| S2 | Las fuentes declaran calificación y tipo multimedia | `grep contentRating` → solo DTO/parser de MangaDex; `mediaType` no aparece en el browse | **Falso en general**: el filtro debe admitir «sin dato» |
| S3 | Hay historial y estadísticas locales para recomendar | `GetReadingStats` inyectado en feed y stats | **Cierto** |
| S4 | Se puede usar SQLite/SQLDelight para el perfil | 26 `.sq` y migraciones existentes | **Cierto** |
| S5 | Hay etiquetas personalizadas hoy | `grep customTag` → 0 | **No encontrado**: se asume que faltan, a confirmar |
| S6 | Kototoro sirve de referencia para etiquetas | `grep customTag|userTag` en Kototoro @ `1e6857c` → 0 | **No encontrado**: necesitamos que se concrete qué pantalla de Kototoro se quiere imitar |
| S7 | El tema ya soporta Monet y AMOLED | `AppTheme.kt`, `UiPreferences.kt:30-37` | **Cierto** (AMOLE no existe) |
| S8 | La privacidad base ya está resuelta | Incógnito (20 ficheros), `UnlockActivity`, `WindowExtensions` | **Cierto**: solo se propone no añadir permisos |

**Consecuencia de S2 y S5-S6:** el diseño debe funcionar aunque la fuente no declare nada, y la primera tarea es una reunión/asunto con Harrys para confirmar qué hay y qué se quiere de Kototoro.

---

## 4 · Requisitos

### 4.1 Funcionales (resumen; los detalles en §7)

- **FR-1** El usuario puede crear etiquetas propias con categoría y color, y asignarlas a obras.
- **FR-2** Puede definir reglas de mostrar/ocultar por etiqueta, globales o por fuente.
- **FR-3** Puede importar y exportar su perfil en JSON versionado.
- **FR-4** El feed y las actualizaciones aplican el perfil y permiten ver el conteo por etiqueta de lo cargado.
- **FR-5** Los filtros (idioma, calificación, tipo) muestran una vista previa del resultado y marcan «sin dato».
- **FR-6** Tres presets de seguridad editables (seguro · mixto · solo +18) con explicación de lo que habilitan.
- **FR-7** El contenido IA se puede ocultar solo por etiqueta/metadato, declarando su cobertura.
- **FR-8** La recomendación muestra por qué sugiere cada título y permite ajustar pesos.
- **FR-9** Las ordenaciones nuevas se limitan a lo que se puede calcular en el dispositivo.

### 4.2 No funcionales

- **NFR-1 Privacidad:** cero telemetría; todo local. El perfil JSON no incluye historial.
- **NFR-2 Rendimiento:** aplicar el perfil no debe añadir más de 50 ms al p95 de apertura del feed con 500 elementos (presupuesto a medir con benchmark).
- **NFR-3 Memoria:** sin cargar cuerpos de imagen; solo metadatos.
- **NFR-4 Accesibilidad:** objetivos de 48 dp, escala de texto al 200 %, contraste ≥ 4,5:1, descripciones para lectores de pantalla.
- **NFR-5 Internacionalización:** cadenas en `i18n` (moko), ES y EN como mínimo.
- **NFR-6 Offline:** todo el perfil y la recomendación funcionan sin red.
- **NFR-7 Compatibilidad:** respetar el `minSdk` del proyecto y no añadir permisos nuevos.
- **NFR-8 Mantenibilidad:** cada regla con prueba; migraciones hacia delante y hacia atrás probadas en copia.

### 4.3 Anti-requisitos (lo que NO se hará)

- No se enviará ningún dato a servidores.
- No se detectará IA de forma automática.
- No se añadirán permisos de ubicación, contactos ni identificadores publicitarios.
- No se bloquearán contenidos por una lista cerrada de palabras del desarrollador: las listas son del usuario.
- No se promete «tiempo real»: el feed se refresca cuando se refresca.

---

## 5 · Arquitectura y puntos de integración

Capas actuales: `domain` (modelos e interactores), `data` (SQLDelight, repositorios), `app` (UI Compose + Voyager), `core` (utilidades y migraciones), `i18n`.

Lo nuevo se reparte así:

```
domain/
  contentprofile/  modelo (Etiqueta, Regla, Perfil) + interactores
  recommendations/ puntuación explicable
data/
  contentprofile/  .sq (etiquetas, reglas, asignaciones) + repositorio + JSON
  recommendations/ pesos y señales
app/
  presentation/browse/components/  chips, conteos, editor de reglas
  presentation/more/settings/      import/export, presets
  ui/browse/feed/                  aplicación del perfil
  ui/library/                      aplicación del perfil
```

- **Migraciones:** nueva tabla = nueva migración en `core/migration`; se prueba sobre una base real copiada y con `Migrator` (ida y vuelta con la copia de seguridad existente).
- **Copia de seguridad:** las etiquetas y reglas deben entrar en el backup/restore de la app (hay restauradores en `data/backup`); si no, se pierde el perfil al cambiar de teléfono.
- **DI:** fábrica de singletons en `di/AppModule` como las demás.
- **i18n:** todas las cadenas nuevas por `MR`/`SYMR`.

---

## 6 · Decisiones de arquitectura (ADR)

**ADR-01 · Solo local, sin servidor.**
Contexto: no hay backend propio y la app presume de privacidad.
Decisión: perfil, pesos y recomendación en el dispositivo.
Consecuencias: sin sincronización entre dispositivos salvo el JSON manual; menos superficie de ataque.

**ADR-02 · Las etiquetas son entidades, no filtros de texto.**
Contexto: un filtro de texto no se puede contar, agrupar ni exportar bien.
Decisión: tablas `etiqueta` y `regla` con id estable y alias.
Consecuencias: migración y más código; a cambio, conteos exactos y listas blancas.

**ADR-03 · Regla específica gana a global; permitir gana a bloquear.**
Decisión: así el usuario puede bloquear algo general y permitir una excepción por fuente.
Consecuencias: hay que documentarlo en la UI o parecerá un error.

**ADR-04 · Nada de detección de IA.**
Contexto: cualquier detector automático produce falsos positivos y negativos y no se puede auditar.
Decisión: solo etiquetas y metadatos declarados; la UI muestra la cobertura.
Consecuencias: menos protección de la prometida, pero honesta.

**ADR-05 · Filtros que admiten «sin dato».**
Contexto: la mayoría de fuentes no declaran calificación ni tipo (S2).
Decisión: un elemento sin dato se muestra con la marca o se filtra según una preferencia explícita, nunca se adivina.
Consecuencias: el conteo es «de lo cargado», y se dice.

**ADR-06 · La recomendación explica su decisión.**
Decisión: cada sugerencia lleva la señal que la justificó y el usuario puede ajustar su peso.
Consecuencias: más UI y pruebas; menos sensación de caja negra.

**ADR-07 · JSON versionado con esquema publicado.**
Decisión: `{version, etiquetas, reglas, pesos}`; al importar, si la versión es mayor, se rechaza con mensaje.
Consecuencias: compatibilidad futura sin romper perfiles.

---

## 7 · Diseño detallado

### 7.1 Modelo de datos (SQLDelight, esquema propuesto)

```sql
CREATE TABLE etiqueta (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  nombre TEXT NOT NULL UNIQUE,
  categoria TEXT NOT NULL,        -- genero | tematica | autor | estado | editorial | propia
  color INTEGER,
  creada INTEGER NOT NULL
);

CREATE TABLE etiqueta_alias (
  etiqueta_id INTEGER NOT NULL REFERENCES etiqueta(id) ON DELETE CASCADE,
  alias TEXT NOT NULL,
  PRIMARY KEY (etiqueta_id, alias)
);

CREATE TABLE regla (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  etiqueta_id INTEGER NOT NULL REFERENCES etiqueta(id) ON DELETE CASCADE,
  ambito TEXT NOT NULL,           -- "global" o "fuente:<id>"
  accion TEXT NOT NULL,           -- "bloquear" | "permitir"
  prioridad INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE obra_etiqueta (     -- asignación manual o importada
  manga_id INTEGER NOT NULL,
  etiqueta_id INTEGER NOT NULL,
  origen TEXT NOT NULL,           -- manual | fuente | importada
  PRIMARY KEY (manga_id, etiqueta_id)
);
```

La aplicación efectiva: `bloqueada = existe una regla bloquear que casa y ninguna permitir de ámbito igual o más específico`.

### 7.2 Formato JSON del perfil (v1)

```json
{
  "version": 1,
  "generado": "2026-12-21T00:00:00Z",
  "etiquetas": [
    {"nombre": "furry", "categoria": "tematica", "alias": ["anthro", "kemono"]},
    {"nombre": "ai", "categoria": "tematica", "alias": ["ai-generated", "stable diffusion", "midjourney"]}
  ],
  "reglas": [
    {"etiqueta": "furry", "ambito": "global", "accion": "bloquear"},
    {"etiqueta": "ai", "ambito": "global", "accion": "bloquear"}
  ],
  "pesos": {"favorito": 3.0, "busqueda": 2.0, "descarga": 2.5, "abierto": 1.5, "terminado": 2.0, "vida_media_dias": 30}
}
```

**No contiene** historial de lectura ni títulos vistos: solo etiquetas, reglas y pesos.

### 7.3 Presets de seguridad

| Preset | Reglas que aplica | Qué queda habilitado |
|---|---|---|
| Seguro | bloquea `+18`, `furry` | Todo lo demás |
| Mixto | bloquea `+18` | Lo no adulto, incluido furry no adulto |
| Solo +18 | permite `+18`, bloquea el resto de lo marcado | Lo adulto etiquetado |

Cada preset muestra sus reglas y su **cobertura**: «N de M obras de lo cargado declaran la etiqueta; el resto no se puede clasificar».

### 7.4 Recomendación explicable

```
puntuación(obra) = Σ señalᵢ × pesoᵢ × e^(−ln(2) · díasᵢ / vida_media)
```

- `señal` ∈ {favorito, búsqueda, descarga, abierto, terminado}; `días` es la antigüedad de esa señal.
- La vida media (30 días por defecto) y los pesos son editables.
- La sugerencia se muestra con su razón: «porque terminaste *X*» o «porque buscas *Y*».
- Se calcula en `Dispatchers.Default` sobre los candidatos ya cargados; sin red.

### 7.5 Ordenaciones

| Orden | ¿Posible? | Cómo |
|---|---|---|
| Fecha | Sí | campo de la fuente |
| Valoración | Sí | si la fuente la da; si no, se oculta |
| Lecturas | Sí | historial local |
| Aleatorio | Sí | semilla reproducible |
| Tendencia semanal | No global | se ofrece «tendencia en tu biblioteca» |
| Creador emergente | No global | se ofrece «autor emergente en lo que sigues» |

---

## 8 · Riesgos

| Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|
| El perfil se pierde al cambiar de teléfono | Media | Alto | incluirlo en backup/restore y exportar JSON |
| Los filtros parecen rotos por datos ausentes | Alta | Medio | marca «sin dato» y cobertura visible |
| La recomendación se siente intrusiva | Media | Medio | pesos visibles, explicación y desactivación |
| Rendimiento en bibliotecas grandes | Media | Medio | medir con 500 y 5.000 elementos; aplicar en consulta SQL, no en memoria |
| Conflictos con otra sesión que trabaje en el mismo repo | Media | Alto | rama propia y coordinación antes de tocar ficheros compartidos |

---

## 9 · Estrategia de pruebas

- **Unitarias:** prioridad de reglas, blanca sobre negra, alias, decaimiento, explicación, parser JSON.
- **De migración:** base real copiada → migrar → perder nada; importar un backup antiguo.
- **De propiedades:** para listas aleatorias de reglas, el resultado es el mismo aplicando las reglas en cualquier orden (si no, hay un bug).
- **Golden files:** un perfil JSON de ejemplo y su resultado filtrado esperado.
- **UI:** Compose tests de chips y conteos; accesibilidad con TalkBack y escala 200 %.
- **Rendimiento:** benchmark del feed con 500 y 5.000 elementos; presupuesto NFR-2.
- **Control negativo:** una obra sin datos no debe ocultarse por el preset «Seguro» sin avisar de la cobertura.

---

## 10 · Fases y criterios de éxito

| Fase | Entrega | Éxito medible |
|---|---|---|
| 0 | Confirmación con Harrys de S5/S6 y del esquema | Documento firmado en un issue |
| 1 | Perfil (tablas, JSON, import/export, UI de etiquetas) | Crear, exportar, importar y ver el conteo |
| 2 | Reglas y presets aplicados al feed y biblioteca | Bloquear una temática y que desaparezca |
| 3 | Filtros con «sin dato» y conteo | El conteo coincide con lo mostrado |
| 4 | Recomendación explicable y pesos | Cambiar un peso cambia el orden |

**Métrica de éxito global (sin telemetría):** un usuario puede crear su perfil, compartirlo por JSON y reproducir el mismo feed en otro dispositivo.

---

## 11 · Preguntas abiertas para Harrys

1. ¿Existen hoy etiquetas de usuario con otro nombre? ¿Dónde?
2. ¿Qué pantalla exacta de Kototoro se quiere imitar? (No encontramos `customTag` en su árbol.)
3. ¿El backup actual soporta tablas nuevas sin romper versiones antiguas?
4. ¿Acepta añadir el filtro de calificación solo para fuentes que lo declaran, con «sin dato»?
5. ¿Un issue de diseño o varios issues por propuesta?

---

## 12 · Huecos declarados

- No se ejecutó la app: todo es lectura estática.
- No se midió rendimiento real.
- Los supuestos S5 y S6 están sin confirmar por el mantenedor.
