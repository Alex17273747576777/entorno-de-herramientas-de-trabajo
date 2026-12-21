# Spike · Media3 frente a MediaPlayer en ShinKu · 2026-12-21

**Pregunta (ADR-A4):** ¿hace falta añadir Media3 (ExoPlayer) a ShinKu para la música de fondo, o basta `MediaPlayer`?
**Versión medida:** Media3 **1.11.2** (última estable de Google Maven; la 1.12.0 es rc).
**Código base:** ShinKu `5f13e55`. **No se ejecutó la app**: este spike mide tamaño, dependencias y compilación; la reproducción queda declarada como no medida.

## 1 · Módulos necesarios y tamaño

Para ExoPlayer + fuentes progresivas + caché + OkHttp:

| Módulo | AAR (bytes) | classes.jar (bytes) |
|---|---:|---:|
| media3-exoplayer | 1.704.064 | 1.782.660 |
| media3-extractor | 823.954 | 877.203 |
| media3-common | 644.494 | 673.229 |
| media3-datasource | 168.578 | 180.163 |
| media3-container | 67.351 | 71.984 |
| media3-decoder | 19.422 | 20.461 |
| media3-datasource-okhttp | 9.814 | 9.299 |
| media3-database | 7.197 | 6.622 |
| **Total** | **3.444.874** | **3.621.621** |

Dependencias declaradas por `media3-exoplayer`: los seis módulos media3 de arriba, más `androidx.annotation:annotation:1.6.0` y `androidx.exifinterface:exifinterface:1.3.6` (runtime). `media3-datasource-okhttp` añade `okhttp 4.12.0` y `kotlin-stdlib`.

**Guava:** ExoPlayer referencia clases de Guava. ShinKu ya declara `kotlinx-coroutines-guava` (`gradle/libs.versions.toml:74`), que depende de Guava: **no sería una dependencia nueva**, aunque su versión resuelta habría que confirmarla con Gradle.

## 2 · Impacto en el ejecutable (medido con d8 y con R8)

Se compiló una clase Java real que usa `ExoPlayer.Builder`, `AudioAttributes`, `CacheDataSource.Factory`, `SimpleCache` y `ProgressiveMediaSource` contra los AAR y `android-36/android.jar`: **javac, 0 errores**.

- **`d8` (sin optimizar), `--release --min-api 21`:** classes.dex de **2.923.860 bytes · 21.251 métodos** (límite superior: d8 no elimina código).
- **`R8` 9.6.3** (descargado de Google Maven), con Guava 33.8.0-jre y conservando solo la clase de prueba: **228.868 bytes · 1.792 métodos** (límite inferior para esta superficie mínima; una app que use más APIs conservará más).
- El tamaño real del APK de ShinKu queda **entre esos dos extremos** y solo se sabrá con un build de la app con R8. Lo que sí queda demostrado: la API compila y el orden de magnitud no es despreciable.

## 3 · Lo que no se midió

- **Reproducción real de MP3 y OGG**: exige compilar la app y ejecutarla en el dispositivo. No se hizo.
- **Consumo de batería y memoria**: exige ejecución.

## 4 · Decisión propuesta

- **Fase 1 (música local del usuario + refactor del ambiente): `MediaPlayer`. No se añade Media3.** Coste: 0 bytes. `MediaPlayer` reproduce MP3/OGG locales en bucle, que es todo lo que hace falta.
- **Fase 3 en adelante (cues por página, archivos comprimidos, caché con cuota): Media3 está justificado** por su `Cache`, sus `DataSource` y su `ProgressiveMediaSource`; el código de la máquina de cues no depende del reproductor, así que la decisión se puede tomar entonces.
- **Antes de adoptarlo**: un build real con R8 que mida el APK final y una prueba de reproducción de MP3 y OGG en el dispositivo. Sin esos dos datos, la decisión es una hipótesis documentada, no un hecho.

## 5 · Reproducir la medición

```bash
V=1.11.2
for m in exoplayer extractor common datasource container decoder datasource-okhttp database; do
  curl -sLO "https://dl.google.com/android/maven2/androidx/media3/media3-$m/$V/media3-$m-$V.aar"
done
# compilar la clase de prueba con javac -classpath "*.jar:android.jar" y medir con d8 --release --min-api 21
```

## 6 · Revisión de dependencias y manifiestos (21-dic)

| Aspecto | Medido | Veredicto |
|---|---|---|
| Licencia | Los 8 POM declaran **Apache-2.0** | Compatible con el proyecto |
| `minSdk` de Media3 | **23** | ShinKu tiene **26** (`buildSrc/.../AndroidConfig.kt:10`): no sube el mínimo |
| Permisos que se fusionan | `ACCESS_NETWORK_STATE` (common y exoplayer) y **`WAKE_LOCK`** (exoplayer) | Son normales, no de tiempo de ejecución, pero **se añaden al manifiesto final**: hay que declararlo en la ficha de la app |
| `annotation` | Media3 pide 1.6.0; ShinKu usa **1.9.1** | Gradle resuelve 1.9.1; compatible hacia atrás |
| `exifinterface` | Media3 pide 1.3.6; ShinKu usa **1.3.7** | Ídem |
| OkHttp | `datasource-okhttp` pide **4.12.0**; ShinKu usa **5.5.1** | **Riesgo real**: Gradle resolverá 5.5.1. Probar antes, o usar `DefaultDataSource` sin ese módulo |
| Guava | Referenciada por ExoPlayer; entra por `kotlinx-coroutines-guava` | No es dependencia nueva |

**Conclusión de la revisión:** la dependencia es licenciable y compatible en `minSdk`, pero añade dos permisos normales y exige verificar OkHttp 5 antes de usar `media3-datasource-okhttp`. Ningún dato se da por bueno sin esa prueba.
