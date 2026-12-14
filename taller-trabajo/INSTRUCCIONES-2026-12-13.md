# Instrucciones de trabajo consolidadas · recibidas 2026-12-13

## v2 · 14-dic-2026 · deltas del «Documento maestro de trabajo»

Recibida la edición del 14-dic (fusión con el **Manual de Estilo y Operaciones v3.1**). Cambios anotados respecto a la v1:

1. **Cero X sale del encargo** por decisión del dueño: desaparecen su orden de producto y su repo de la auditoría, que pasa de **8 a 7 repos** (`anime-extensoes`, `AniZen`, `normas-de-diseno`, `gltools-reborn`, `entorno-de-herramientas-de-trabajo`, `la-bandita-archivo`, `ShinKu`).
2. **La regla «sin engaño» se queda** como estándar transversal: sin funciones simuladas, sin métricas inventadas, sin errores ocultos.
3. **Se integra el Manual v3.1** como doctrina operativa: vocabulario normativo (DEBE / NO DEBE / DEBERÍA / PUEDE), molde de pieza (cabecera, mapa, en una página, fichas, FAQ, enlaces, meme, firma textual + remate, notas al pie fechadas), tope de caracteres por plataforma (**WhatsApp ≤63k · Facebook ≤40k**), prohibiciones (superlativos, autoridad vacía, promesas de vigilancia, correcciones silenciosas).
4. **Precedencia:** el manual se subordina al Tratado, al Manual de Campo y al Libro 2; las órdenes al acta y a sus herramientas.
5. La fuente de v3.1 se clasifica como traspaso operativo: no es pieza del corpus, no se publica, no se numera.
6. Las cifras V01–V16 y del acta siguen siendo de tu workspace (se citan con su origen, no re-medidas aquí).

**Molde mejorado derivado:** `~/projects/guia-bandita/00-MOLDE-MEJORADO.md`.

**Origen:** documento pegado en el chat por el dueño (versión ampliada de la mega lista).
**Vigencia:** «será nuestro trabajo hasta finalizar el año».
**Qué es:** la fusión de la mega lista de órdenes verificadas y el encargo expandido del proyecto ShinKu + ecosistema de repositorios.

> **Nota de honestidad:** las cifras de la verificación V01–V16 (16/16 en verde) y el acta
> (62 entradas · 57 CUMPLIDO · 3 BLOQUEADO · 1 PENDIENTE) son **de la fuente**, medidas en SU
> workspace que yo no tengo montado. No las he re-medido aquí y no las doy por buenas: se citan
> con su origen. Lo que sí he medido yo en este taller está en `_informes/00-INDICE.md`.

## 0 · Las cuatro reglas que gobiernan todo

1. Ninguna cifra va de memoria: sale de un fichero o de un comando, con fecha; si no, «no medido».
2. Ninguna sub-opción se inventa: cada alternativa cita algo que existe.
3. Lo parcial se declara, no se disfraza.
4. Una orden sin herramienta que la mida es una promesa, y las promesas no entran en el acta.

**Vocabulario de estados:** CUMPLIDO (medido, en verde, con fecha) · BLOQUEADO (razón medida al lado) · PENDIENTE de firma (trabajo hecho, falta decisión ajena) · Decisión del dueño (hay caminos contradictorios) · Caché/reversible (infraestructura que se repone).

## 1 · Mapa de dependencias (secuencia y por qué)

| Fase | Qué | Por qué en ese orden |
|---|---|---|
| 1 · Suelo | Almacenamiento bajo umbral → entorno → verificación | Con el suelo roto, todo lo demás se pierde entre sesiones |
| 2 | Lecciones, Pieza 01, Lote 01–70 (+ Q1) | Es la doctrina y el molde: contaminan lo que se apoye en ellos |
| 3 | Issue OOM (streaming), compatibilidad de formatos, firma del #68 | Código sobre suelo sano; el #68 solo espera firma |
| 4 | Cero X y evolución de la preview 2.8.5 | Producto: necesita el molde cerrado |
| 5 | Continuidad: workflow diario, `retomar.sh`, latido | Infraestructura entre sesiones |
| Transversal | Auditoría de 8 repos, FMHY, ruta de aprendizaje | Corre en paralelo |

## 2 · Las cinco órdenes y su estado

| Orden | Estado | Razón medida |
|---|---|---|
| E1/E2/E7 · trabajar 10 h seguidas | BLOQUEADO | no hay proceso que sobreviva entre turnos (`/var/tmp` se borró entre mensajes) |
| F1 · clonar 11 repos | BLOQUEADO por tamaño | 2.799 MB vs 128 MB de tope; se clona podado por sesión |
| F5 · seguir sin supervisión | Resuelto en parte | estado en disco + workflow sí; proceso vivo no |
| SHINKU-68 · responder la issue | CUMPLIDO en medición · PENDIENTE en firma | es issue de otra persona |
| ANDROID-37.1 · plataforma | CUMPLIDO en el entorno | APK mínimo compilado; la app entera muere por memoria |

## 3 · Pendientes anteriores que bloquean el cierre

- **Lecciones**: 18 declaradas, 15 visibles → completar las 3 con contenido verificado o declararlas ausentes con método y fecha (no inventar).
- **Pieza 01**: factuales, cronología, recuento de sustancias, cierre con firma, remate y meme.
- **Lote 01–70**: promover las fusiones con los 5 requisitos (URL abierta, fuente fechada, licencia leída, descripción citada, notas de la casa) o declararlas.

## 4 · Matriz de decisiones que esperan tu palabra

| ID | Decisión | Caminos en conflicto |
|---|---|---|
| Q1 | ¿Reabrir los 5 «bloqueados por compilar»? | reabrir como banco vs. dejarlos cerrados |
| Firma | Publicar el borrador del ShinKu#68 | publicar / acortar / traducir / archivar / descartar |
| CI | ¿Verificador y compilación en el runner? | verde público y APK vs. minutos de CI |
| Máquina | ¿Más RAM o compilar tú? | techo local vs. coste o tu tiempo |
| Noche | ¿Turnos encadenados o cron en tu máquina? | continuidad real vs. «toda la noche» de verdad |

## 5 · Modos de fallo medidos y su contramedida

| Fallo | Contramedida en pie |
|---|---|
| El guardado omite rutas en silencio al pasar el tope | cachés y toolchain fuera; tope respetado |
| `/var/tmp` se borra entre sesiones | instalador (20 s) + buscar rutas, no recordarlas |
| OOM local (1.982 MB, 0 swap) | swap de 4 GB + compilar en runner; techo declarado |
| Espejo que falla en silencio | `leidoEn` por repo, `parcial: true`, latido |
| Rutas por memoria | búsqueda por buscador en los scripts |
| El acta que miente a su favor | recuento y `--comprobar` en cada pasada |
| Issue citado de memoria | `plan.py` / `vigia_issues.py` |
| El volumen vacío | regla editorial: el residuo se corta |

## 6 · Lo que NO se acepta como cierre

«Se avanzó» sin desglose · «se limpió» sin cifras · «se auditó» sin las 7 dimensiones · «se investigó» sin fuentes · «se clonó» sin remoto · «se completó la ruta» con enlaces · «se trabajó toda la noche» cuando es reanudable · «se compiló» sin módulo y comando · cualquier tarea transferida sin declarar.

## 7 · Cómo lo trabajo yo en este taller

- Lo que puedo cerrar aquí (medir, corregir, verificar, subir) se hace y se verifica leyendo de vuelta.
- Lo que depende de tu palabra se pregunta como cuestionario y se sigue con lo demás mientras.
- Lo que el entorno bloquea (daemon de Gradle por RAM, binarios x86-64) se documenta con su causa medida.
