# Música de fondo y pistas personalizadas en el lector de ShinKu (Crismón) · especificación técnica

**Versión 1 · 2026-12-21**
**Código base:** `Harrys-HQ/ShinKu` @ `5f13e55` (2.8.12) · **referencia:** `hazptr/neiro` @ `dfd777f` (2026-12-21), clonado y leído.
Cada afirmación sobre ShinKu o neiro sale de su fichero, citado abajo.
**Propuestas publicadas:** Harrys-HQ/ShinKu [#91](https://github.com/Harrys-HQ/ShinKu/issues/91) (foco y música propia) y [#92](https://github.com/Harrys-HQ/ShinKu/issues/92) (cues de capítulo y caché). **Spike de Media3:** `docs/SPIKE-MEDIA3-2026-12-21.md`.

---

## 0 · Resumen ejecutivo

ShinKu ya reproduce **sonido ambiental** en el lector: un `MediaPlayer` en bucle, ocho paisajes sonoros elegidos por género, con caché y descarga desde un host propio (`AtmosphericAudioManager`). No tiene, en cambio, música de fondo del usuario, ni pistas por página, ni mezcla, ni foco de audio, ni controles en el lector más allá de lo que expone la pantalla de ajustes.

La propuesta es **no sustituir** ese sistema, sino ampliarlo con una separación limpia: un **coordinador de audio** que posee el foco, un **reproductor ambiental** (el actual, refactorizado) y un **reproductor musical** para pistas del usuario o del capítulo. El patrón de referencia es el de neiro, que ya resuelve el caso difícil (pistas por página con caché, cola, silencio y reanudación) con una máquina de decisiones probada en JVM.

Se entrega en fases y con una decisión pendiente que exige medir: **Media3 (ExoPlayer) frente a `MediaPlayer`**. Hoy ShinKu no tiene Media3; añadirlo es una decisión de peso que debe justificarse con números, no con moda.

---

## 1 · Estado actual de ShinKu (medido)

`ui/reader/audio/AtmosphericAudioManager.kt` (422 líneas):

| Aspecto | Cómo está hoy |
|---|---|
| Reproductor | `android.media.MediaPlayer`, uno solo, `isLooping = true` |
| Catálogo | `enum class AmbientTrack`: 8 pistas (ACTION, HORROR, CYBERPUNK, MYSTERY, HISTORICAL, CAFE, RAIN, FOREST) |
| Elección | `forGenres`: puntúa etiquetas del manga (alta +30, secundaria +10) y suma `basePriority`; empate → RAIN |
| Origen del audio | Descarga HTTP desde `atmosphericAudioHostUrl` (por defecto, un repo de assets de GitHub) a `filesDir/atmosphere_audio`; si no hay caché, un `R.raw` de reserva |
| Ajustes | `ShinKuPreferences` (`domain/.../ShinKuPreferences.kt:23-32`): activado (por defecto **false**), volumen 0–100 (30), anfitrión, pista forzada («auto» o id) |
| UI | Pantalla de ajustes (`SettingsShinKuSettingsScreen.kt` ~630–700): interruptor, volumen, vibra, descargar todo, borrar caché |
| Ciclo de vida | `ReaderViewModel` llama a `play`/`pause`/`resume`/`stop` (líneas 381–403) |
| Registro | Singleton en `di/AppModule.kt:203` |

**Límites reales de la implementación actual** (leídos del código, no supuestos):

- **No pide foco de audio** (`grep requestAudioFocus` → 0 en el fichero): puede solaparse con otras apps.
- **No hace ducking ni mezcla**: un reproductor, un volumen.
- **No hay pistas del usuario ni por capítulo**: el catálogo es un enum cerrado.
- **No hay controles en el lector**: para cambiar de pista hay que salir a ajustes.
- **La caché no tiene cuota** ni política de expulsión: crece con las 8 pistas.
- **No sobrevive al segundo plano**: el `ReaderViewModel` lo para; no hay servicio ni sesión de medios.

---

## 2 · Referencia: cómo lo hace neiro (medido)

neiro es un fork de Mihon (1.814 ficheros) con un subsistema de BGM propio y separado. Lo relevante:

| Pieza | Fichero | Aportación |
|---|---|---|
| Modelo | `neiro/bgm/BgmTrack.kt` (25 l.) | `id`, `page`, `localUri`; igualdad por id+uri |
| Máquina de decisiones | `BgmCueMachine.kt` (212 l.) | **Sin dependencias de Android**, probada en JVM: retardo de asentamiento de 250 ms (no suena si pasas rápido), supremacía de la última pista, habilitar/deshabilitar, bucle, silencio con «deuda» de arranque, estado de carga |
| Reproductor | `ChapterBgmPlayer.kt` (313 l.) | ExoPlayer (Media3), **foco de audio manual** con `AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK` (atenúa, no detiene lo demás), fundido de salida, pausa/reanudación por ciclo de vida, silencio |
| Caché | `BgmCache.kt` (265 l.) | `Cache` de Media3, `streamUri`, precalentado, registro de fallos recientes |
| Origen de datos | `MusicDataSource.kt`, `ArchiveTrackDataSource.kt` | Cabeceras de la fuente y lectura de pistas dentro de archivos comprimidos |
| Soporte de capítulo | `ChapterAudioSupport.kt` (294 l.) | Precarga, modo offline, descarga, lectura de `bgm.json` |
| Formato | `BgmInfo.kt` (25 l.) | `bgm.json` v1: `files` (id → nombre) y `cues` (nombre de imagen → id), **clave por nombre de imagen, no por índice de página** (un índice se desalinea al partir páginas) |
| Controlador/UI | `ReaderBgmController.kt` (144 l.), `ReaderBgmOverlay/Pane/Controls` | Estado y controles en el lector |
| Pruebas | `BgmCueMachineTest`, `BgmCacheTest`, `BgmStreamsTest`, `MusicKeyTest`, `BgmLoadingIndicatorTest` | La lógica difícil queda probada sin dispositivo |

**Qué se toma:** la separación «máquina de decisión pura + reproductor que la obedece», las claves por nombre de imagen, el foco con MAY_DUCK, la caché y el estado de carga.
**Qué no se copia:** su estructura de fork ni su UI. ShinKu tiene su propia arquitectura (Injekt, Voyager, `presentation/...`).

---

## 3 · Requisitos

### 3.1 Funcionales

- **FR-1** Mantener el sonido ambiental actual, con su selección por género y su caché.
- **FR-2** Reproducir pistas musicales del usuario (un fichero o una lista) en el lector, desde el selector de documentos del sistema (SAF), sin copiar los archivos salvo que el usuario lo pida.
- **FR-3** Volumen independiente para ambiente y música, con silencio rápido.
- **FR-4** Mezcla: las dos suenan a la vez, con una política de atenuación (ducking) cuando hay otra app o una notificación.
- **FR-5** Foco de audio único: lo pide un coordinador, y solo uno.
- **FR-6** Pausa y reanudación al salir y volver del lector, sin perder la posición de la música.
- **FR-7** (Fase 2) Pistas por página desde `bgm.json` del capítulo, en local o en archivo comprimido, con la máquina de cues de neiro.
- **FR-8** (Fase 2) Caché con cuota y expulsión para las pistas de red.
- **FR-9** Controles en el lector: reproducir/pausar, siguiente/anterior, silencio, y selector de pista.
- **FR-10** La configuración se conserva entre sesiones y entra en la copia de seguridad.

### 3.2 No funcionales

- **NFR-1** Sin red para pistas del usuario: se reproducen desde su URI.
- **NFR-2** Consumo: dos reproductores simultáneos no deben duplicar el gasto del lector más de lo medido y declarado (se mide con `dumpsys media.audio_flinger` o batería antes/después).
- **NFR-3** Memoria: la música no debe cargar el capítulo en memoria (streaming o descriptores).
- **NFR-4** Latencia de cambio de pista < 250 ms percibidos, con fundido de 150–300 ms.
- **NFR-5** Accesibilidad: controles de 48 dp, con descripción, y sin depender solo del color.
- **NFR-6** i18n por `MR`/`SYMR`.
- **NFR-7** Sin permisos nuevos (SAF no los necesita; la música de la app no exige `READ_MEDIA_AUDIO` si se abre por el selector).
- **NFR-8** El vídeo/no-audio (si algún día entra) tiene prioridad absoluta sobre música y ambiente.

### 3.3 Anti-requisitos

- No se empaqueta música con derechos de autor: solo pistas del usuario o las que la fuente del capítulo declare.
- No se reproduce audio fuera del lector (sin servicio en segundo plano en la fase 1).
- No se usa `VIBRATE`, `MODIFY_AUDIO_SETTINGS` ni capturas de audio.
- No se envía a ninguna parte qué escucha el usuario.

---

## 4 · Supuestos validados

| # | Supuesto | Comprobación | Resultado |
|---|---|---|---|
| A1 | El sonido ambiental ya funciona y es mejorable | Lectura completa de `AtmosphericAudioManager.kt` | **Cierto** |
| A2 | No hay foco de audio hoy | `grep requestAudioFocus` en ese fichero → 0 | **Cierto** |
| A3 | No hay Media3 en el proyecto | `grep media3|exoplayer` en Gradle → 0 | **Cierto** |
| A4 | No hay otro reproductor que compita (TTS, vídeo) | `grep TextToSpeech|VideoView|ExoPlayer` → solo `MediaPlayer` en el manager | **Cierto hoy** |
| A5 | La lógica de cues de neiro es portable | Leído `BgmCueMachine.kt`: sin imports de Android | **Cierto** |
| A6 | El usuario puede elegir ficheros sin permisos | SAF (`ACTION_OPEN_DOCUMENT`) con permiso persistible | **Cierto por diseño de Android** |
| A7 | Conviene Media3 | No se ha medido aún el coste (tamaño de APK, compilación) | **Pendiente de medir** (spike) |

---

## 5 · Arquitectura propuesta

```
                 ┌──────────────────────────────┐
                 │        AudioCoordinator      │  <- ÚNICO que pide foco
                 │  prioridad: video/TTS > música >
                 │            ambiente          │
                 └───────┬──────────────┬───────┘
                         │              │
               ┌─────────▼────┐  ┌──────▼─────────┐
               │ AmbientPlayer│  │   MusicPlayer  │
               │ (el actual,  │  │ (usuario o     │
               │  refactor)   │  │  capítulo)     │
               └─────────┬────┘  └──────┬─────────┘
                         │              │
                 ┌───────▼──────────────▼───────┐
                 │        CueMachine            │  (lógica pura, JVM)
                 │ asentar · suceder · silencio │
                 └──────────────┬───────────────┘
                                │
                 ┌──────────────▼───────────────┐
                 │ ChapterAudioSupport          │
                 │ bgm.json · archivo · descarga│
                 └──────────────┬───────────────┘
                                │
                 ┌──────────────▼───────────────┐
                 │  ReaderViewModel / ReaderAudioController │
                 │        estado para la UI      │
                 └──────────────────────────────┘
```

Componentes nuevos o refactorizados:

| Componente | Responsabilidad | Reutiliza |
|---|---|---|
| `AudioCoordinator` | Pedir y abandonar el foco; decidir la atenuación; parar por pérdida | Nuevo |
| `AmbientPlayer` | La reproducción ambiental actual | `AtmosphericAudioManager` refactorizado |
| `MusicPlayer` | Pistas del usuario o del capítulo, con fundido | Nuevo |
| `CueMachine` | Decidir qué pista toca, sin Android | Patrón de `BgmCueMachine` |
| `BgmCache` | Caché con cuota para pistas de red | Solo si se adopta Media3 |
| `ChapterAudioSupport` | `bgm.json`, archivo comprimido, descarga/offline | Patrón de neiro |
| `ReaderAudioController` | Estado y eventos para la UI | Nuevo |

---

## 6 · Modelo de datos

### 6.1 `bgm.json` del capítulo (v1, compatible con neiro)

```json
{
  "version": 1,
  "files": {"tema-1": "bgm_3f2a.mp3", "tema-2": "bgm_9c11.ogg"},
  "cues": {"0001.jpg": "tema-1", "0002.jpg": "tema-1", "0003.jpg": "tema-2"}
}
```

- `files`: id de pista → nombre del fichero guardado junto a las imágenes.
- `cues`: **nombre de imagen** → id. Nunca índice de página (lección de neiro, `BgmInfo.kt:10-12`).
- Si falta el fichero de una pista, se declara y no se reproduce.

### 6.2 Preferencias nuevas (en `ShinKuPreferences`)

| Clave | Tipo | Defecto | Para qué |
|---|---|---|---|
| `pref_music_enabled` | bool | false | música activada |
| `pref_music_volume` | int 0–100 | 40 | volumen de música |
| `pref_music_ducking` | bool | true | atenuar al recibir foco |
| `pref_music_playlist` | string (JSON) | `[]` | URIs SAF con nombre visible |
| `pref_music_loop` | bool | true | repetir lista |
| `pref_music_fade_ms` | int | 250 | fundido entre pistas |

La lista de reproducción guarda **URIs con permiso persistente** (`takePersistableUriPermission`), no copias.

---

## 7 · Decisiones (ADRs)

**ADR-A1 · Un solo dueño del foco de audio.**
Contexto: hoy no lo pide nadie; si dos componentes lo piden, se pelean.
Decisión: solo `AudioCoordinator` llama a `requestAudioFocus`; los reproductores obedecen.
Consecuencias: una política central y testeable; hay que pasarle todas las pausas.

**ADR-A2 · Foco `AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK` para la música de fondo.**
Contexto: la música de fondo no debe matar el pódcast del usuario; debe atenuarlo.
Decisión: se pide MAY_DUCK (como neiro, `ChapterBgmPlayer.kt`), y con `AUDIOFOCUS_LOSS` se para; con `LOSS_TRANSIENT` se pausa.
Consecuencias: convivencia con otras apps; en altavoz externo puede sonar mezclado (aceptado).

**ADR-A3 · Dos reproductores independientes, no uno con mezcla interna.**
Contexto: ambiente y música tienen fuentes y volúmenes distintos.
Decisión: dos instancias con volúmenes propios; el coordinador los mezcla a nivel de sistema (volumen, no DSP).
Consecuencias: más consumo (se mide, NFR-2); a cambio, se puede silenciar uno sin tocar el otro.

**ADR-A4 · `MediaPlayer` primero; Media3 solo si se mide que hace falta.**
Contexto: ShinKu no tiene Media3 (A3); `MediaPlayer` basta para ficheros locales y bucles.
Decisión (medida el 21-dic, `docs/SPIKE-MEDIA3-2026-12-21.md`): fase 1 con `MediaPlayer` (música local y ambiente), **sin añadir Media3**. Spike hecho con Media3 1.11.2: 8 módulos, **3.444.874 bytes de AAR**, **3.621.621 bytes de classes.jar** y, con `d8` sin R8, **2.923.860 bytes de dex y 21.251 métodos** (límite superior). La clase de prueba usando `ExoPlayer.Builder`, `CacheDataSource.Factory` y `ProgressiveMediaSource` **compila con javac, 0 errores** contra los AAR y `android-36/android.jar`. Guava ya entra por `kotlinx-coroutines-guava` (`libs.versions.toml:74`).
Lo que no se pudo medir: el tamaño real en el APK de la app (R8 da entre 228.868 y 2.923.860 bytes de dex según la superficie usada) ni la reproducción real de MP3/OGG (exige ejecutar la app). Sin esos dos datos, adoptar Media3 sería una hipótesis.
Consecuencias: la fase 3 (cues de capítulo, archivo comprimido, caché) es la que justificaría Media3 por su `Cache`/`DataSource`/`ProgressiveMediaSource`; la máquina de cues no depende del reproductor, así que la decisión puede esperar a un build medido.

**ADR-A5: pistas del usuario por SAF, sin copiar.**
Decisión: se guarda la URI con permiso persistente; si el usuario quiere una copia para offline, se le ofrece.
Consecuencias: si borra el fichero, la pista falla y se declara; no hay permisos nuevos.

**ADR-A6 · La prioridad del audio es explícita.**
Decisión: video/TTS (si existen) > música > ambiente. Si el lector abre un vídeo, música y ambiente se pausan.
Consecuencias: una sola función de política, con pruebas.

**ADR-A7 · Sin sesión de medios ni notificación en la fase inicial.**
Contexto: el audio solo suena con el lector en primer plano.
Decisión: se pospone; si se pide escucha en segundo plano, eso exige servicio en primer plano y notificación (otra fase, con su revisión de permisos).

---

## 8 · Riesgos

| Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|
| Consumo de batería por dos reproductores | Media | Medio | medir (NFR-2), parar el ambient si la música está silenciada, liberar al salir |
| Contenido con derechos de autor | Media | Alto | solo ficheros del usuario; ninguna música empaquetada |
| Permiso SAF perdido tras reinicio | Baja | Medio | comprobar al abrir y volver a pedir el selector con aviso |
| Desalineación de pistas por índice de página | Alta si se usa índice | Alto | claves por nombre de imagen (ADR de neiro) |
| Media3 infla el APK o rompe el build | Media | Medio | spike medido antes de adoptarlo (ADR-A4) |
| Conflicto con otra sesión en el mismo repo | Media | Alto | rama propia y coordinación |

---

## 9 · Estrategia de pruebas

- **Unitarias JVM de la máquina de cues** (patrón de `BgmCueMachineTest`): asentamiento de 250 ms, paso rápido no suena, superación, silencio con deuda, bucle, deshabilitar, fin de pista.
- **De `bgm.json`:** parseo, versión desconocida rechazada, cue sin fichero declarado.
- **De archivo comprimido:** leer una entrada de prueba y comparar bytes con el original.
- **De política de audio:** con un `AudioManager` falso, MAY_DUCK atenúa, LOSS pausa, LOSS_TRANSIENT pausa, GAIN reanuda solo si no lo paró el usuario.
- **De mezcla:** los dos volúmenes son independientes; silencio no para la otra pista.
- **De SAF:** URI persistente simulada; fichero borrado → error declarado.
- **En dispositivo:** abrir/cerrar el lector 20 veces sin fugas (`dumpsys media.player`), cambiar de capítulo, rotar, matar el proceso.
- **Control negativo:** sin foco, la música no arranca y la UI lo muestra.

---

## 10 · Fases

| Fase | Entrega | Éxito medible |
|---|---|---|
| 0 | Spike Media3 vs MediaPlayer: tamaño, compilación, reproducir un MP3 y un OGG | Números en un informe; decisión ADR-A4 |
| 1 | `AudioCoordinator` + foco + refactor del ambiente + controles de volumen y silencio | Otra app se atenúa en vez de morir; los controles funcionan |
| 2 | Música del usuario por SAF: lista, siguiente/anterior, fundido, persistencia | Cerrar y volver conserva la pista y la posición |
| 3 | `bgm.json` por capítulo y máquina de cues (local) | Pista por página, sin desalinear al partir páginas |
| 4 | Archivo comprimido y caché con cuota (si hay red) | Reproducir una pista dentro de un CBZ, con cuota y expulsión |

---

## 11 · Preguntas para Harrys

1. ¿La música de fondo es del usuario o debe venir del capítulo (como en neiro), o ambas?
2. ¿Acepta añadir Media3 si el spike demuestra que hace falta?
3. ¿Quiere controles en el lector o basta con ajustes?
4. ¿La BGM debe entrar en la copia de seguridad (pistas y cues) o solo la configuración?
5. ¿Cómo se etiqueta en la UI el origen de una pista (usuario · capítulo · red) para no confundirlos?

---

## 12 · Huecos declarados

- No se ejecutó ShinKu ni neiro: todo es lectura estática.
- No se ha medido el consumo real de dos reproductores ni el tamaño de Media3 en este APK: es la fase 0.
- No se sabe todavía si las fuentes de ShinKu entregan `bgm.json`: el formato es una propuesta compatible con el de neiro.
