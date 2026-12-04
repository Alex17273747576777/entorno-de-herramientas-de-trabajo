# ISSUE 5 · 9 de 12 módulos no tienen ni un solo test (la mitad del código no está protegida)

**Etiqueta propuesta:** `testing` `discussion`

---

## Qué pasa

El proyecto tiene **12 módulos**. Se probaron uno por uno, cada uno con su propia invocación de Gradle.
Resultado medido el 2026-12-04 sobre `67434a0`:

| módulo | estado | tests | tiempo |
|---|---|---|---|
| `:domain` | **VERDE** | **184** | 2m 05s |
| `:app` | **VERDE** | **142** | (ver nota) |
| `:core:common` | **SIN TESTS** | 0 | 25s |
| `:i18n` | **SIN TESTS** | 0 | 17s |
| `:i18n-sy` | **SIN TESTS** | 0 | 16s |
| `:core-metadata` | **SIN TESTS** | 0 | 30s |
| `:data` | **SIN TESTS** | 0 | 19s |
| `:source-api` | **SIN TESTS** | 0 | 18s |
| `:source-local` | **SIN TESTS** | 0 | 18s |
| `:presentation-core` | **SIN TESTS** | 0 | 20s |
| `:presentation-widget` | **SIN TESTS** | 0 | 22s |

**«SIN TESTS» no es «verde»**: la tarea existe, se ejecuta y devuelve `NO-SOURCE`, porque no hay ni un
fichero en `src/test`. Contarlo como éxito sería el verde falso más fácil de todos.

## Reproducción

```bash
git clone --depth 1 https://github.com/Alex17273747576777/ShinKu.git && cd ShinKu

for m in domain core:common i18n i18n-sy core-metadata data source-api source-local \
         presentation-core presentation-widget; do
  echo "=== :$m"
  ./gradlew ":$m:test" --console=plain 2>&1 | grep -E "NO-SOURCE|BUILD"
done
```

Los módulos Android necesitan `testDebugUnitTest` en lugar de `test`; con `test` Gradle responde
`NO-SOURCE` sin avisar de que la tarea correcta tiene otro nombre.

## Por qué importa: dónde vive el riesgo

Los 9 módulos sin tests **no son código accesorio**. Por orden de lo que contienen:

- **`:data`** — el módulo de datos: descargas, respaldo, caché de traducción, diagnósticos de fuentes.
  Cero tests.
- **`:source-local`** — el lector de archivos locales: EPUB, ZIP, CBZ, gestión de portadas.
  Cero tests. Un fallo aquí es «mi cómic no abre», el peor tipo de fallo para un lector.
- **`:source-api`** — la **API pública de extensiones**. Cero tests. Si cambia sin querer, rompe
  extensiones de terceros ya instaladas en móviles ajenos.
- **`:presentation-widget`** — los widgets de pantalla de inicio. Cero tests.
- **`:core-metadata`** — lectura de metadatos (ComicInfo). Cero tests.

Y los dos módulos que sí tienen tests están bien cubiertos: `:domain` 184, `:app` 142. **El patrón no es
«no se testea»: es que se testea la lógica y nunca la E/S.** Ahí es donde aparecen los fallos que el
usuario nota.

## Por qué ha pasado (causa probable, a confirmar por quien mantiene)

Es herencia, no descuido nuevo: los 9 módulos vienen de la estructura de Mihon/Tachiyomi, donde
tradicionalmente la cobertura se concentró en `domain` y `app`. **No puedo demostrar la intención**, solo
la ausencia, que es lo que se mide arriba.

## Arreglo propuesto, por orden de retorno

No propongo «escribir tests para todo»: eso es un deseo, no un plan. Propongo empezar por donde el fallo
duele y es barato de probar en JVM, sin dispositivo:

1. **`:source-local`** — `Archive.kt` y `Format.kt` son funciones puras sobre bytes: un ZIP de prueba de
   3 ficheros y comprobar el orden de páginas. Es el test de mayor retorno del proyecto.
2. **`:core-metadata`** — un `ComicInfo.xml` de ejemplo y comprobar el parseo. Determinista, sin Android.
3. **`:source-api`** — un test de contrato que fije las firmas públicas de `HttpSource`,
   `CatalogueSource` y `SourceFactory`. No para probar lógica: para que un refactor no rompa a terceros
   sin que nadie se entere.
4. **`:data`** — empezar por `TranslationDiskCache` y el código de respaldo: tienen entrada y salida
   claras y ya existen tests equivalentes en `domain` de los que copiar el estilo.

## Cómo se verifica que quedó arreglado

| Antes | Objetivo |
|---|---|
| 9 módulos `NO-SOURCE` | cada módulo arreglado deja de responder `NO-SOURCE` |
| 326 tests | el total sube, y el CI (issue #1) los ejecuta |
| módulos sin test = 9 | bajar a 5 con los 4 primeros arreglados |

Y el criterio de aceptación honesto: **un test que no puede fallar no cuenta**. Para cada uno de los
cuatro primeros, el PR debe incluir la prueba de que rompe algo al romperlo (cambiar el código a
propósito y ver el test en rojo).

## Lo que NO pido

- No pido cobertura del 80 %: pido cubrir la E/S.
- No pido tocar los 9 a la vez.
- No pido tests de UI (`androidTest`): esos necesitan emulador y son otro problema.
