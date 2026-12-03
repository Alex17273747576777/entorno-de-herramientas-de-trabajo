# KOMIKKU ↔ KISARA · escaneo paralelo (2026-12-03)

*Komikku `09dbcbb` (2026-09-20, v1.14.2, rama `master`) contra Kisara `5fd681c`.
Komikku está **0 commits por detrás** de su remoto: el escaneo se hizo sobre lo último publicado.*

---

## 1 · El hallazgo que ordena todo: Kisara duplica el código y reduce los tests a la mitad

| | Komikku | Kisara | diferencia |
|---|---|---|---|
| ficheros `.kt` | 1.395 | **2.847** | **+1.452 (+104 %)** |
| líneas | 191.309 | **463.407** | **+272.098 (+142 %)** |
| ficheros de test | **21** | **10** | **−11** |
| `memoryCachePolicy(DISABLED)` | 5 | 8 | +3 |
| `runBlocking(` | 68 | 77 | +9 |
| `GlobalScope.launch` | 4 | 6 | **+2** |
| `TODO(` | 6 | 12 | +6 |
| `printStackTrace` | 8 | 9 | +1 |

**Doble código y la mitad de pruebas.** Cada línea nueva sin test es superficie donde la inestabilidad
crece sin que nadie la vea, y los indicadores crecen todos en la misma dirección.

**Subsistemas que Kisara añadió** (ficheros cuyo nombre los menciona):

| | Komikku | Kisara |
|---|---|---|
| novel | 0 | **619** |
| anime | 11 | **314** |
| player | 1 | **126** |
| translation | 0 | **119** |
| ocr | 0 | 4 |

Ahí está el peso: **novelas (619 ficheros) y traducción (119)** son lo que Kisara trae de nuevo.

---

## 2 · Corrección: mi primer recuento de `GlobalScope` estaba mal

Contaba `\bGlobalScope\b`, que captura también las **líneas de comentario** de
`CoroutinesExtensions.kt` («…memory leaks when GlobalScope is used»). Daba **13** donde hay **6**, y
hacía parecer que Kisara añadía sitios que ya están en Komikku.

Corregido a `GlobalScope.launch`. El resultado honesto:

**Los dos únicos que Kisara añadió de verdad:**

```
app/src/main/java/eu/kanade/tachiyomi/vpn/VpnDisconnectReceiver.kt:16
app/src/main/java/eu/kanade/tachiyomi/source/JarCatalogueSource.kt:67
```

Los otros 4 (`CoroutinesExtensions.kt` ×3, `RxCoroutineBridge.kt` ×1) son **idénticos en Komikku**:
helpers deliberados con su aviso en el KDoc. No son deuda del fork.

> Lección: **un patrón que captura comentarios infla el recuento y además falsea la atribución.**
> Contar usos, no menciones.

---

## 3 · La inestabilidad, localizada (no repartida)

### `GlobalScope` — 2 sitios, ambos del fork

| Fichero:línea | Por qué es riesgo |
|---|---|
| `VpnDisconnectReceiver.kt:16` | `BroadcastReceiver`: el scope sobrevive al receptor; si el proceso muere a mitad, la corrutina queda huérfana |
| `JarCatalogueSource.kt:67` | carga de catálogo JAR en `Dispatchers.IO` **sin ciclo de vida**: no se puede cancelar al cerrar |

### `memoryCachePolicy(CachePolicy.DISABLED)` — 4 sitios no intencionados

```
ui/reader/SaveImageNotifier.kt:42
presentation/manga/components/MangaCoverDialog.kt:209
presentation/entries/anime/components/AnimeImagesDialog.kt:176
presentation/entries/novel/components/NovelCoverDialog.kt:135
```

Los **3 de `ReaderPageImageView.kt` no se tocan**: son el modo de reintento con `BufferedSource`,
verificado en bloques anteriores.

### `runBlocking` — 77 en total, 58 fuera de `core/common`

**No se tocan en bloque.** La mayoría están en `exh/debug/DebugFunctions.kt` (código de depuración,
no de producción) y en utilidades que se ejecutan fuera del hilo principal. Necesitan revisión uno a
uno, y eso exige medir con dispositivo.

---

## 4 · Qué significa para el encargo

El encargo dice: *«mejorar significativamente el rendimiento de ShinKu, 16× velocidad y −8× consumo»*.
Kisara aporta tres cosas a ese plan:

1. **La lista de lo que no hay que copiar**: `GlobalScope` sin scope, caché de portadas apagada,
   `runBlocking` en el hilo de UI.
2. **La prueba de que el tamaño no es rendimiento**: Kisara tiene **+142 % de líneas** y **ninguna**
   mejora medible frente a Komikku en lo que se ha podido medir aquí.
3. **La evidencia de que sin tests no se sostiene**: 10 ficheros para 463.407 líneas.

Las cifras de 16× y −8× **no se pueden medir en este entorno**: exigen Macrobenchmark con dispositivo
o emulador, y sin KVM no hay emulador. Lo que sí se puede entregar, y es lo que haré con ShinKu:
**los sitios exactos, clasificados, y el plan de medición listo para correr en CI o en un móvil real.**

---

## 5 · Sincronización: cómo mantener esto al día

```bash
cd /var/tmp/taller/komikku && git pull --ff-only origin master      # upstream
cd /var/tmp/taller/kisara  && git fetch upstream master            # remoto 'upstream' ya añadido
python3 /var/tmp/taller/comparar.py komikku kisara                 # la tabla de arriba
```

`comparar.py` tiene `--autoprueba` (5 comprobaciones) y lee las **dos convenciones** de `compileSdk`
—`gradle/mihon.versions.toml` en Komikku, `buildSrc/AndroidConfig.kt` en Kisara—. Buscar sólo en una
daba `?` y eso se lee como «no lo declara», que es falso.

**Divergencia actual:** Kisara está **3 commits por delante** de su `main` remoto (ya empujados) y
**200+ por detrás** de Komikku, sin base común en el clon superficial. Un rebase real necesita el
historial completo: no se hace a ciegas.
