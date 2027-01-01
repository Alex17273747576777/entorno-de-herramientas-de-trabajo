# entorno-de-herramientas-de-trabajo

*La caja de herramientas de La Bandita · abierta el sábado 8 de noviembre de 2026, Santo Domingo*

Esto no es un esqueleto. Son las herramientas que ya se usaron para medir, y que cualquiera puede repetir en su máquina sin instalar un solo paquete.

**Desde el 2026-11-13 esto ya no es sólo la caja de medición ni sólo un sitio de
publicación.** En [`proyectos/`](proyectos/) cada proyecto vivo tiene su directorio con
lo que no tiene casa en ningún otro repo: recetas de entorno, límites medidos de la
máquina, registro de fallas con su contraparte y registro de respaldos. El código de
cada proyecto sigue en su propio repo; aquí vive lo que se pierde cuando un contenedor
se recicla. Empieza por [`proyectos/README.md`](proyectos/README.md).

---

## 🗂️ Mega-Censo Unificado y reglas universales (2027-01-01)

El 2027-01-01 se ejecutó la fase 1 del Mega-Censo Unificado y quedó archivada en `taller-informes/`:

| Pieza | Dónde | Qué contiene |
|---|---|---|
| Censo de repos | `taller-informes/censo-universal-2027-01-01.md` | 11 repos git locales (45.973 tracked), remotes, HEADs y estados, con comandos exactos |
| Reglas universales | `taller-informes/reglas-universales-2027-01-01.md` | Lista RU-A a RU-G destilada de `reglas/` con fuentes exactas; manda el repo sobre la memoria Jarvis (truncada) |
| Auditoría Paso 1 | `taller-informes/auditoria-paso1.sh` + TSV por repo + `auditoria-paso1-resumen.md` | Ruta, tamaño, fecha, último commit y banderas por fichero versionado (sin Python) |
| Mapeo de remotos (Paso 2) | `taller-informes/mapeo-remotos-paso2.sh` + `mapeo-remotos-paso2.json` | 13 repos GitHub del dueño y 3 proyectos GitLab visibles, con ramas, PRs y releases |
| Verificación del chat anterior | `taller-informes/verificacion-chat-anterior-20270101.md` | Reconstrucción del contexto (88 bloques) y ambigüedades A1-A8; su limpieza Nox se commiteó en `la-bandita-archivo` (`5a7140591`, `1b07685ca`) |

El esquema y el mega-documento viven en `la-bandita-archivo/docs/` (`esquema-mega-censo-unificado.md` v1.0 y `mega-censo-unificado.md` en consolidación hasta cerrar el Paso 1 de ese repo).

---

## 🧰 Qué hay aquí

| herramienta | para qué | estado |
|---|---|---|
| `bin/medir-pieza` | mide una publicación: prosa real, relleno, caracteres útiles, veredicto | funcionando · 11 pruebas |
| `lib/medicion.py` | el motor de medición: párrafos, palabras, cuerpo sin encabezados | funcionando |
| `lib/auditoria.py` | detecta párrafos repetidos literalmente y muletillas de plantilla | funcionando |
| `docs/INFORME-31-40.md` | la auditoría de las publicaciones 31 a 40, con las cifras | listo |
| `muestras/` | los diez archivos auditados + la pieza 01 como molde | listo |
| `tests/pruebas.py` | once pruebas, sin frameworks, salida en verde | 11/11 |

---

## ⚡ En una página

Una publicación larga no es una publicación buena. Esta caja nace de un caso concreto: diez archivos que pesaban 46.300 bytes cada uno y que, al medirlos de verdad, tenían **27.400 caracteres útiles** y el **mismo párrafo repetido siete veces**.

El error de origen es contar bytes de archivo y llamarlo contenido. Así que la herramienta hace lo obvio y lo difícil: separa el **archivo** de la **prosa**, y separa la **prosa** de la **prosa que ya se había dicho**.

Tres números, y con eso se decide:

1. **prosa** — caracteres reales, sin encabezados `#`;
2. **relleno** — caracteres que están repetidos literalmente dentro del mismo archivo;
3. **útil** — la resta. Es el único número que importa.

Si el útil está por debajo de 45.000, la pieza no llega. Si el relleno pasa del 8 %, la pieza se devuelve aunque pese lo que tenga que pesar.

---

## 🛠️ Uso

No hay nada que instalar. Python 3.9 o superior, y ya.

```bash
# una pieza, en detalle
./bin/medir-pieza muestras/p31.md

# un lote, en tabla
./bin/medir-pieza muestras/p*.md --tabla

# para encadenar con otras herramientas
./bin/medir-pieza muestras/p31.md --json
```

Salida real, sin editar:

```
📄 p31.md
   archivo           46,420 bytes ·  45,540 caracteres
   prosa (sin #)   38,029 caracteres ·  6,457 palabras · 141 párrafos
   relleno         10,532 caracteres repetidos (27.7%) en 15 bloques
   ÚTIL REAL       27,497 caracteres
   estado         NO APTO · relleno: RELLENO
   ↳ repetido ×7 (226 car.) Cada release de Kototoro v2.3.12 y el ecosistema…
```

En lote:

```
pieza                                 prosa     útil  relleno    estado
-----------------------------------------------------------------------
p31.md                               38,029   27,497    27.7%   NO APTO
p32.md                               38,015   27,935    26.5%   NO APTO
...
p40.md                               38,002   27,387    27.9%   NO APTO
```

---

## 📐 Las reglas que aplica

| constante | valor | por qué |
|---|---|---|
| `MIN_FACEBOOK` | 45.000 caracteres | el mínimo declarado en CIMIENTOS |
| `MAX_SANO` | 62.000 caracteres | por encima, casi siempre es relleno |
| `RELLENO_TOLERADO` | 8,0 % | deja pasar el repaso deliberado, corta la plantilla |
| párrafo mínimo | 120 caracteres | ignora tablas y separadores decorativos |

Las tres son constantes de módulo, en `lib/medicion.py` y `lib/auditoria.py`. Si el criterio cambia, cambia en un sitio.

---

## ✅ Pruebas

```bash
python3 tests/pruebas.py
```

```
· medicion
  ok    cuenta caracteres
  ok    detecta párrafos
  ok    palabras > 0
· auditoria
  ok    sin repetición = limpio
  ok    detecta repetición
  ok    marca relleno
  ok    cuenta lo repetido
· veredicto
  ok    corto no apto
  ok    largo no apto
  ok    en banda apto
· cli
  ok    json corre

TODO BIEN
```

---

## 🚪 Lo que esta caja NO es

- **No es un generador de publicaciones.** Detecta y mide. No escribe prosa: escribir 46.000 caracteres que valgan la pena exige medir datos reales primero, y eso no se automatiza honestamente.
- **La caja mide texto; el repo también mide repos, pero fuera de `bin/`.** `bin/medir-pieza`
  sólo mide prosa. La medición contra la API vive en `entorno/medir.py` (y `entorno/medir-velocidad.py`),
  bajo `entorno/` y no bajo `bin/`, que es donde se busca. El `bin/medir-repo` prometido abajo
  **no existe**: lo que existe es ese script de `entorno/`, sin envoltorio en `bin/`.
  *(Corregido el 2026-11-27: este README decía que la caja «no consulta la API todavía» y era falso.)*
- **No tiene dependencias.** Ni `pip`, ni `requirements.txt`, ni entorno virtual. A propósito: la caja tiene que funcionar dentro de cinco años en una máquina ajena.

---

## 🗺️ Lo que viene

1. `bin/medir-repo` — mide un repositorio de GitHub contra la API: estrellas, licencia, entrega, descargas, huella.
2. `bin/traer-piezas` — descarga un rango de publicaciones del archivo y las mide en lote.
3. `bin/comparar-piezas` — mide una pieza contra el molde de las 1 a 30 y dice qué le falta, elemento por elemento de los siete.

---

*Cero paquetes alojados aquí. Cero cuentas. Cero telemetría. Todo lo que hace, se lo hace a un archivo que ya está en tu disco.*

---

## 🗺️ Mapa de carpetas raíz (2026-12-27)

La tabla de «Qué hay aquí» es de noviembre; este mapa es la declaración vigente de
destino por carpeta. **Nada se mueve sin actualizar sus referencias y con
`make todo` en verde** (varios scripts se invocan por ruta desde el Makefile).

| carpeta | destino declarado | nota |
|---|---|---|
| `bin/ lib/ tests/ muestras/` | **conservar** (núcleo) | medir-pieza original, su motor y sus pruebas; los usa `make prueba`/`medir` |
| `taller-rust/` | **conservar** (núcleo) | los pares Rust del taller (59 raíz + 9 cargo + bindings) |
| `taller-herramientas/` | **conservar** | originales Python del taller y lanzadores (`retomar.sh` ya prefiere Rust) |
| `taller-informes/` | **conservar** | informes generados y versionados (métricas, regresión, índices) |
| `taller-trabajo/` | **conservar** | artefactos de trabajo del taller (revisiones, inventarios de issues) |
| `docs/` | **conservar** | auditorías, planes e informes fechados del repo |
| `proyectos/` | **conservar** | capa de proyectos con `MANIFIESTO.sha256` por copia (ver sección de abajo) |
| `reglas/` | **conservar** | normas duras locales (espejo de `normas-de-diseno`) |
| `equipo/` | **conservar** | equipo/habilidades: lo ejecuta `make guard-tests`; no mover sin tocar el Makefile |
| `entorno/` | **conservar** | scripts de entorno (`buscar-v2.py`, credencial gh, investigación) |
| `armeria/` | **conservar** | índice/reglamento y copia de `ojo.py` cotejada en el inventario |
| `kit/` | **conservar** (unificado 2026-12-27) | kit único de arranque; absorbió los ficheros únicos de la antigua `habilidades/kit/` |
| `habilidades/` | **conservar** | solo los originales con par Rust (`comparar.py`, `localizar_riesgo.py`, `verificar_perfil.py`); su subcarpeta `kit/` se fusionó en `kit/` el 2026-12-27 |
| `proyectos/<repo>/` (antes `espacio-unico/`) | **conservar** (migrado 2026-12-27) | borradores de issues e informes por proyecto (anizen, equipo, kototoro, shinku), junto a los demás papeles de cada proyecto |
| `proyectos/nox/` | **conservar** (migrado 2026-12-27 desde `nox/`) | informe de Nox y el issue de módulos sin tests, junto al resto de Nox |
| `docs/piezas-historicas/` | **conservar** (migrado 2026-12-27 desde `piezas/`) | piezas y mediciones históricas (nov-2026) |
| `proyectos/kisara/` | **conservar** (migrado 2026-12-27 desde `kisara/`) | verificación de Komikku junto a los demás papeles de kisara en `proyectos/` |

Los repos propios y sus normas de commits están en
[`docs/REORGANIZACION-REPOS-2026-12-27.md`](docs/REORGANIZACION-REPOS-2026-12-27.md).

### Reorganización 2027-01-01 (cimientos primero)

La carpeta suelta `taller/` —confusa frente a las cuatro `taller-*`— se disolvió en sus dos
sitios propios, y el par suelto de respaldo salió de la raíz. Ningún fichero se perdió ni se
borró (hashes idénticos tras el movimiento); el detalle completo está en
[`taller-informes/REORGANIZACION-2027-01-01.md`](taller-informes/REORGANIZACION-2027-01-01.md).

| se mudó | a | por qué |
|---|---|---|
| `taller/sincronizar.sh` | `taller-herramientas/sincronizar-v1.sh` | versión anterior de la herramienta (la vigente es `taller-herramientas/sincronizar.sh`); la tabla del inventario Rust ya apunta a la ruta nueva |
| `taller/INVENTARIO-ENTORNO.md` (2026-12-13) | `taller-informes/INVENTARIO-ENTORNO-2026-12-13.md` | es un informe fechado; el inventario vigente vive junto a su generador en `taller-herramientas/` |
| `RESTORE-respaldo-2026-11-17.md` + `respaldo-2026-11-17.tar.xz.sha256` | `docs/respaldo-2026-11-17/` | el par de restauración, junto y fuera de la puerta; sus nombres internos no cambian |

**Diccionario de la raíz.** Puerta y núcleo: `bin/ lib/ tests/ muestras/`, README y Makefile.
Ley: `reglas/`. Taller, con un propósito por carpeta: `taller-herramientas/` (herramientas),
`taller-rust/` (pares Rust), `taller-informes/` (informes generados) y `taller-trabajo/`
(artefactos de trabajo). Datos por proyecto: `proyectos/` (no se toca por dentro: sus
`MANIFIESTO.sha256` custodian las copias). Documentación del repo: `docs/`. Entorno y equipo:
`entorno/ equipo/ habilidades/ kit/ armeria/ espacio-trabajo/` —rutas vivas del Makefile, los
tests y el workflow de espejo, no se mueven—. `_trabajo/` tampoco: `taller-herramientas/retomar.sh`
escribe ahí sus salidas (`portero-ultimo.log`, `publicaciones-ultimo.txt`).

---

## 📁 Capa de proyectos (2026-11-13)

| ruta | qué |
|---|---|
| `proyectos/README.md` | la convención: qué entra aquí y qué no, y por qué ninguna copia de herramienta entra sin su contraparte |
| `proyectos/comprobar-copias.sh` | la contraparte de **todas** las copias: recorre los `MANIFIESTO.sha256` y sale 1 si algo derivó, 2 si no había nada que comprobar |
| `proyectos/LICENCIAS.md` | la licencia medida de cada fuente (GPL-3.0, Apache-2.0, MIT, sin declarar) y qué implica para las copias |
| `proyectos/fallas-comunes/` | 12 fallas del modo de trabajar, no de un proyecto (C1-C11, con C7b); ocho son la misma clase: el éxito que no lo es, C10 es la inversa: el rojo que no lo es, y C11 es el arreglo aplicado a medias |
| `proyectos/cero-X/herramientas/` | `latido.py`, `comprobar_entorno.py`, `preparar-entorno-android.sh`, `low-memory.gradle` |
| `proyectos/gltools-reborn/herramientas/` | censo del APK, auditoría de releases, preparación de firma, verificación de versión + 7 y 15 comprobaciones |
| `proyectos/normas-de-diseno/herramientas/` | 5 procedimientos: censar catálogo, elegir y desmontar, cerrar tramo, incidencias, auditar reglas |
| `proyectos/bandwidth-hero-proxy2/` | registro sin copias, con el motivo medido |
| `proyectos/la-bandita-archivo/` | registro sin copias: 182 herramientas archivadas por etapas |
| `proyectos/cero-X/entorno/` | límites medidos del sandbox (sin KVM, 2 CPU, 1,9 GiB de RAM, techo de Robolectric en API 36) y receta de rearme |
| `proyectos/cero-X/fallas/` | 20 fallas reales con la comprobación que las caza ahora; cinco son la misma clase: el cero silencioso, dos más (17-18) son el verde que no ejecutó nada, y las últimas dos (19-20) son la inversa: el rojo que no significaba nada |
| `proyectos/cero-X/RESPALDOS.md` | fusión de la divergencia con el remoto Git (PR #7, `merged=True`, `main` en `2dc023e`), el detalle histórico de los conflictos, y las copias en Drive con sus hashes |

---

## Licencia de este repositorio

**GPL-3.0** (ver [`LICENSE`](LICENSE)), decidida el 2026-11-13 por compatibilidad: el
repo ya contiene copias de herramientas GPL-3.0 de `cero-X-app`, y las fuentes
Apache-2.0 y MIT de las que también se copia son compatibles en esa dirección. Una
licencia permisiva no habría sido válida: no se puede relicenciar como permisivo el
código GPL-3.0 que ya está dentro. Procedencia de cada copia y razonamiento completo en
[`proyectos/LICENCIAS.md`](proyectos/LICENCIAS.md).

Los repos de la cuenta son **públicos por decisión del dueño** —nueve al corte del
2026-11-27: seis propios y tres forks—, lo que obliga a que ninguno contenga jamás un secreto.
El número no se escribe de memoria: `entorno/repositorios.json` declara los cuatro que se
preparan en el espacio de trabajo y la API devuelve el total. Cuando este README decía «seis»
ya eran nueve; y de los tres repos borrados el 2026-11-21 (`cero-X-app`, `gltools-reborn`,
`bandwidth-hero-proxy2`) sólo quedan sus herramientas copiadas en `proyectos/`.
[`docs/POLITICA-DE-ALMACENAMIENTO.md`](docs/POLITICA-DE-ALMACENAMIENTO.md).
