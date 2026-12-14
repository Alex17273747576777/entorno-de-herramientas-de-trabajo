# Auditoría · normas-de-diseno

**Fecha:** 2026-12-12 · **Commit:** clon superficial (tarball, HEAD de `main`) · **Licencia:** MIT desde 2026-11-27
**Tamaño:** 47 archivos · 3,4 MB (dos censos `.json.gz` son casi todo el peso)

## Qué es

Base universal de diseño e ingeniería para todos los proyectos de la casa, presentes y
futuros. Su **Regla 0**: ninguna interfaz puede parecer una página HTML, plantilla o panel
genérico. Si el diseño propio no está a la altura, se copia la **estructura** de una app bien
hecha y se refina (nunca marca, iconos, fuentes ni recursos ajenos).

## Reglas encontradas (documento por documento)

| Fichero | Qué regla aporta |
|---|---|
| `NORMAS-DE-DISENO.md` (316 líneas) | La norma completa v2.0: diagnóstico de 8 causas del "aspecto plantilla", evidencia 2026 (Liquid Glass vs M3 Expressive), **14 normas N1–N14**, método obligatorio de 6 pasos (concepto → 3 direcciones → elegir → componer → crítica → refinar), lista de crítica de 18 puntos, referencias aceptadas y fuentes. |
| `REGLAS.md` (96 líneas) | La ley corta para GLTools Reborn: lista de prohibiciones (glifos como iconos, tarjetas idénticas, degradados decorativos, vidrio en contenido, violeta de plantilla…), obligaciones, reglas de superficie/color, y cómo se vigila con pruebas. |
| `REGLAS-OBLIGATORIAS.md` (134 líneas) | **12 reglas de operación** (no de diseño), cada una con el fallo real que la originó: limpiar el entorno, subir versión en los 3 sitios, commit/push/release en el mismo turno, incidencia por pendiente, ninguna afirmación sin prueba, ejecutar los procedimientos, no copiar recursos, toda regla de diseño con su prueba, responder en español y breve, **compilar sólo en la nube**, no guardar nada que no sea token, disco y repositorio sincronizados. |
| `SKILLS.md` (250 líneas) | 9 habilidades destiladas de GLTools Reborn: publicar APK firmado, diseñar UI que no parezca HTML, navegación de 5 destinos, probar sin teléfono, honestidad, datos reales sin relleno, Android sin root, errores ya cometidos y checklist de cierre. |
| `README-NORMAS.md` | Cómo aplicar la norma a un proyecto nuevo y a uno que ya existe. |
| `README.md` | Resumen de las 14 normas, por qué existen y cómo se hace cumplir. |

## Habilidades (`habilidades/`, 9 skills + kit) — leídas todas

| Skill | Regla en una línea |
|---|---|
| `diseno-ui` | Obligatoria antes de cualquier pantalla: concepto → 3 direcciones → jerarquía → rejilla 4/8 → 6 tamaños → iconos dibujados → superficies → color al final → muelle → estados → crítica. Prohibiciones duras: glifos, «No hay datos», degradado sin función, vidrio sobre vidrio, radios iguales, 3 botones iguales. |
| `honestidad-tecnica` | Lo no probado se dice; etiquetas VERIFICADO/PARCIAL/SIN_VERIFICAR; nunca fingir IMEI/MAC/serie; nunca decir root cuando hay Shizuku; «aplicado» sin aplicar es el peor fallo; se cree al usuario cuando dice que no funciona. |
| `empaquetar-y-publicar-apk` | Orden obligatorio pruebas→lint→APK normal→APK crudo→sumas→release→descargar y verificar; misma clave de firma siempre; el commit antes de la release. |
| `datos-reales-sin-relleno` | robots.txt antes de rastrear; manifiesto.json con origen/licencia/fecha por bloque; campos ausentes vacíos, no inventados; modo avión funciona; comprimir ≠ rellenar. |
| `pruebas-sin-dispositivo` | Lógica pura fuera de @Composable; JavaExec `pruebasNucleo`; pruebas que leen el código fuente; sabotea siempre; el número de comprobaciones nunca baja. |
| `android-compose` | Theme primero; una pantalla = un composable que recibe datos y callbacks; nunca LazyColumn anidado; nunca `by lazy` como arreglo; `org.json` sólo en pruebasJson; todo lo que lanza va envuelto. |
| `android-shell-shizuku` | Tabla de qué se puede sin root y qué no; Shizuku = permisos de adb shell; sin vía = rojo; casilla gris explicada; cada escritura anotada antes y deshecha si muere. |
| `estudio-y-documentacion` | Fuente primaria → licencia → copiar sólo texto con PROCEDENCIA.md → 3 pasadas → conclusión dentro del proyecto → marcar lo no entendido; nada de texto ajeno en el APK. |
| `limpieza-y-cierre` | Verificar primero, luego borrar temporales y clones; no se borran claves; sólo la página de la versión vigente. |

El `kit-base` incluye código listo para copiar (`Tema.kt`, `Iconos.kt`, `Movimiento.kt`,
`diseno.md`, `prueba-diseno.kt`, `README.md`).

## Procedimientos y pruebas

9 procedimientos en `procedimientos/`: censar catálogo Appteka, elegir y desmontar apps,
cerrar tramo (probar/firmar/publicar), crear incidencias por API, guía de diseño
imitar-y-mejorar, auditar publicado, auditar reglas (numeración sin saltos + disco/remoto),
diff de censos y auditor genérico de diseño.

4 ficheros de pruebas en `tests/` (auditor "muerde", habilidades, kit de diseño con
paleta accesible AA, procedimientos con guardas de secretos).

## Comprobación ejecutada

`python -m unittest discover -s tests -v` → **39 pruebas, OK** (27,4 s) en este entorno Android.

## Hallazgos y observaciones

1. **Coherencia de contexto**: el repo se declara universal, pero `REGLAS.md` y `SKILLS.md`
   están escritos para GLTools Reborn (versiones 1.7.1/1.8.1, rutas `/home/user`, suite de
   283 comprobaciones). Es documentación histórica útil, no un defecto funcional, pero
   mezcla norma universal con material de un proyecto concreto.
2. **Rutas inconsistentes con este dispositivo**: `/opt/android-sdk`, `/home/user/.firma`,
   `/tmp/proy` (en Android no existen; aquí el temporal es `$TMPDIR`).
3. Los dos censos `.json.gz` (2,9 MB) son datos históricos de Appteka; no son código.
4. `REGLAS-OBLIGATORIAS.md` #11 (no guardar nada que no sea token) choca con el hábito de
   dejar clones en `~/projects/audit`: conviene borrarlos al cerrar el trabajo.
5. **Inconsistencia en el kit-base**: `Tema.kt` e `Iconos.kt` declaran
   `package io.github.labandita.glreborn.ui`, pero `Movimiento.kt` declaraba `package ui`.
   Al copiar el kit tal cual, ese fichero no compila junto a los otros sin ajustar el paquete.
   **RESUELTO el 2026-12-13**: unificado el paquete en los tres ficheros, 39 pruebas en verde y
   empujado al original (commit `3219b84`), leído de vuelta desde raw.githubusercontent.
6. `Tema.kt` documenta una corrección de accesibilidad real: `textoTenue` pasó de `#667085`
   (2,91:1, por debajo de AA en las seis superficies) a `#8B93A3` (4,68:1 en la peor).
   Coherente con la norma N6.

## Cobertura

Leídos a fondo: los 5 documentos rectores, las 9 habilidades completas, el código del
kit-base (`Tema.kt`, `Iconos.kt`, `Movimiento.kt`) y el README. Inventariados: los 47
archivos con listado completo. Pendiente de lectura línea a línea: los 9 procedimientos
(propósitos ya extraídos de sus cabeceras), los 4 tests (ejecutados y en verde), los
informes/estudios y los censos comprimidos.
