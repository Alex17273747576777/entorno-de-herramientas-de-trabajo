# taller-rust · migración del taller a Rust

Herramientas Rust del taller de La Bandita, con equivalencia demostrada frente a sus originales en Python.

## Estructura

```
taller-rust/
├── comun.rs                  biblioteca compartida (JSON, clasificador Meta, sistema)
├── Makefile                  compila y prueba todas las herramientas de la raíz
├── *.rs                      herramientas std-only (rustc a pelo, sin crates)
├── taller-cargo/             proyecto Cargo aparte, solo para herramientas con crates
│   ├── Cargo.toml            dependencias fijadas exactas
│   ├── Cargo.lock            build reproducible (--locked)
│   └── src/bin/hora_mundial.rs
├── red-bindings/             biblioteca C/Python del clasificador (red.h con cbindgen)
├── PLUGINS.md                API de plugins v1: manifiesto, CLI, tutorial y límites
└── PLAN-MIGRACION-RUST.md    plan, fases y benchmarks medidos
```

- **Raíz**: solo biblioteca estándar, compiladas con `rustc --edition 2021`.
- **`taller-cargo`**: crates externos aislados; si uno se rompe, no afecta al núcleo.
- **`red-bindings`**: expone el clasificador a C y Python (`ctypes`); su cabecera se genera con cbindgen y se verifica en las pruebas.
- **Regla**: ninguna versión Python se retira hasta que su equivalente Rust pase las mismas pruebas con la misma salida.

## Herramientas migradas

| Herramienta | Qué hace | Dónde |
|---|---|---|
| `contar_herramientas` | cuenta programas y módulos del taller | raíz |
| `clasificar_enlaces` | categoría de riesgo de cada URL | raíz |
| `revisar_texto` | ortografía determinista, emojis y dominios | raíz |
| `validar_publicacion` | el molde de La Bandita (C1–C22) | raíz |
| `recortar_meta` | recorta versiones Meta conservando el cierre | raíz |
| `anotar_emojis` | índice de emojis de cada pieza | raíz |
| `clasificar_arbol` | árbol de índices: actuales / anteriores / beta | raíz |
| `doctor` | diagnóstico del entorno del taller | raíz |
| `portero-taller` | precondiciones antes de trabajar | raíz |
| `inventario_entorno` | inventario real de comandos y paquetes | raíz |
| `portero-taller` | precondiciones del entorno antes de trabajar | raíz |
| `tonos_200` | léxico de 200 estilos de habla y su conteo | raíz |
| `base64` | codifica/decodifica base64 (RFC 4648) | raíz |
| `portero-taller` | precondiciones del entorno antes de trabajar | raíz |
| `tonos_200` | léxico de 200 estilos de habla y su conteo | raíz |
| `generar_variantes` | variantes META y PRIVADA de una publicación | raíz |
| `escanear_linaje` | anti-patrones y ficheros idénticos entre clones | raíz |
| `orquestar` | plan de tareas con dependencias, paralelo, reintentos y métricas | raíz |
| `clasificar_enlaces_meta` | CLI del clasificador de riesgo (con `--vivo`) | raíz |
| `tonos_200` | léxico de 200 estilos de habla y su conteo | raíz |
| `paleta` | escala de tonos, tokens de tema y contraste WCAG | raíz |
| `manifiesto` | tipo real, SHA-256 y media (ffprobe) para transiciones | raíz |
| `revisar_contenido` | comprobante completo: ortografía, tonos, emojis, puntos y densidad | raíz |
| `medir_pieza` | medición real de una pieza y auditoría de relleno | raíz |
| `ojo` | censo de issues: sellar, ver cambios y avisar de hilos pendientes | raíz |
| `compuerta_canal` | G18 (renderizado por canal) + G19 (misión de código abierto) | raíz |
| `trasladar_issues` | traslada issues del clon al original, con dedupe y borrado protegido | raíz |
| `permisos` | audita permisos abiertos de un árbol y los corrige a 600/700 si se pide | raíz |
| `metricas` | informe del taller: herramientas, pruebas declaradas, líneas y suites reales | raíz |
| `logs` | consolida logs en una línea de tiempo: niveles, dedupe, filtros y resumen | raíz |
| `duplicados` | ficheros idénticos por SHA-256, espacio recuperable y borrado opcional | raíz |
| `secretos` | credenciales filtradas con máscara (nunca imprime el secreto) | raíz |
| `regresion` | compara dos informes de ejecución: regresiones, mejoras, nuevas y desaparecidas | raíz |
| `base64` | codifica/decodifica base64 (RFC 4648) de ficheros o de la entrada estándar | raíz |
| `jsonl` | valida, deduplica por clave y convierte JSONL a array | raíz |
| `entropia` | entropía de Shannon por fichero (detecta comprimido/cifrado) | raíz |
| `csv` | CSV real (RFC 4180) a JSON con cabecera, separador y filas desalineadas declaradas | raíz |
| `tabla` | JSON/JSONL de objetos a tabla Markdown escapada y alineada | raíz |
| `plantilla` | rellena plantillas `{{clave}}` (y anidadas) con datos JSON | raíz |
| `fechas` | aritmética ISO: día de la semana, suma de días y diferencia | raíz |
| `buscar` | búsqueda literal en ficheros o carpetas, con contexto, recuento y JSON | raíz |
| `unir` | fusiona arrays u objetos JSON (y JSONL), declarando conflictos | raíz |
| `texto` | normaliza texto: BOM, CRLF, espacios finales y saltos de más | raíz |
| `contar` | líneas, palabras, caracteres (no bytes), párrafos y totales | raíz |
| `ordenar` | ordena líneas o JSONL por clave: numérico, reverso y únicos | raíz |
| `rango` | valida números contra rangos declarados (configuraciones) | raíz |
| `indice` | genera o inserta el índice de un Markdown con anclas estilo GitHub | raíz |
| `diff` | diferencia unificada de dos textos (LCS por líneas, contexto configurable) | raíz |
| `linea` | extrae líneas por rango (N..M), con numeración y JSON | raíz |
| `consulta` | valor de un JSON por ruta `a.b[0].c`, listado o comprobación | raíz |
| `historial` | mide un repo git: commits, autores y ficheros con más movimiento | raíz |
| `vulnerabilidades` | escáner estático de patrones inseguros por severidad | raíz |
| `plugins` | núcleo de plugins: registro, dependencias, ejecución aislada y métricas | raíz |
| `escenarios` | calculadora de escenarios de ingresos (no un pronóstico) | raíz |
| `censo_fmhy` | censo completo de enlaces de FMHY (`docs/**/*.md`) con cruce al catálogo | raíz |
| `comparar_arboles` | compara dos carpetas por contenido (SHA-256): igual, modificado, solo en A/B | raíz |
| `generar_censo_appteka_md` | genera el censo filtrado de Appteka (Markdown) desde los JSON de la cosecha | raíz |
| `guard` | guardián previo al push: credenciales, llaves sin cerrar y prosa donde va código | raíz |
| `generar_inventario_set` | el inventario del set de herramientas, generado y no recordado | raíz |
| `validar_workflows` | caza en los workflows lo que PyYAML no ve (uses+runs-on, continue-on-error, test -n) | raíz |
| `porton` | portón de entrada del turno: escanear + probar habilidades + plan (orquesta a los hijos Python hasta que se migren) | raíz |
| `habilidades` | maestro de habilidades: MEDIDA/DECLARADA/PAPEL/ROTA ejecutando las autoprueba del kit | raíz |
| `plano` | clones locales contra la foto del espejo: al día, distinto, sin clon o sin `.git` | raíz |
| `escanear` | escaneo previo del entorno: caja, taller, JDK, SDK, claves y habilidades, con línea base | raíz |
| `entorno` | capas del entorno con huella, verificación para compilar, perfil de memoria y tar de capas | raíz |
| `hora_mundial` | hora local/UTC/8 zonas y deriva del reloj | taller-cargo |
| `verificar_enlaces` | mide los enlaces de las fichas: repos de GitHub y URLs (HEAD→GET) | taller-cargo |
| `ojo_indices` | rastreo acotado y reanudable de índices | taller-cargo |
| `empujar_por_api` | sube ficheros con un commit por la API de git + lectura de vuelta | taller-cargo |
| `comparar` | compara local con el remoto (sha de blob), respeta `.gitignore`, sincroniza | taller-cargo |
| `empujar_carpeta` | sube una carpeta por lotes + lectura de vuelta + poda protegida | taller-cargo |
| `consultar_forja` | busca, ficha y baja ficheros de GitLab/Codeberg con sha256 | taller-cargo |
| `retomar` | portero + publicaciones en paralelo + checkpoint | taller-cargo |
| `sincronizar` | espejo de solo lectura con candado y estado reanudable | taller-cargo |
| `censo_ecosistema` | censo de recursos por la API de GitHub (ficha, forks y clonación medida) | taller-cargo |
| `censo_robusto` | motor del censo: registro JSONL, reintentos y checkpoints | taller-cargo |
| `generar_mega_censo` | informe legible del mega-censo desde su JSON | taller-cargo |
| `gh` | cliente de GitHub (errores 410/403 separados, runs y artefactos) | taller-cargo |
| `espejar` | publicar en GitHub/GitLab/Codeberg y comprobarlo leyendo de vuelta | taller-cargo |
| `verificar_issues` | verificar runs, rutas y cifras de un issue antes de publicarlo | taller-cargo |
| `cierre` | cierre de ciclo: guardián, commit/push, workflow, tests e issues | taller-cargo |
| `buscar_v2` | segunda pasada del buscador por segmentos exactos (9 repos) | taller-cargo |
| `medir` | mide 17 repos candidatos con la API de GitHub (JSON en `/opt/work`) | taller-cargo |
| `medir_velocidad` | indicios de velocidad Reikai/Komikku sin emulador (medición indirecta) | taller-cargo |
| `anotaciones` | por qué un job quedó `cancelled`, leído de las anotaciones del check-run | taller-cargo |
| `clonar` | trae un repo al taller con `--depth 1`, sin credenciales en el remoto | taller-cargo |
| `idiosincrasia` | en qué idioma está un repo, medido por artefactos (local y `--remoto`) | taller-cargo |
| `reanudar` | punto de control al abrir turno: entorno comprobado antes de trabajar | taller-cargo |
| `espejo` | foto diaria de los 13 repos seguidos: estado e historial de cambios | taller-cargo |
| `vigia_issues` | movimientos de `issues_abiertos` leídos del historial del espejo | taller-cargo |

## Instalación (Termux / Android)

```bash
pkg install rust git make        # rustc + cargo (los binarios de la raíz no necesitan más)
cd taller-rust && make todo      # compila las herramientas std-only de la raíz
cd taller-cargo && cargo build --locked   # las de red, con crates fijados
```

## Ejemplos de uso

```bash
# Compilar y probar las herramientas de la raíz
cd taller-rust && make todo && make pruebas

# Validar una publicación (0 = verde · 1 = rojo · 2 = uso)
./bin/validar_publicacion ~/projects/guia-bandita/publicaciones/01-empezar-aqui.md whatsapp

# Generar sus variantes Meta y privada (no toca la original)
./bin/generar_variantes ~/projects/guia-bandita/publicaciones/01-empezar-aqui.md --forzar

# Diagnóstico del entorno y del taller
./bin/doctor --raiz "$HOME/projects/entorno-de-herramientas-de-trabajo"
./bin/portero-taller

# Inventario del entorno (se genera, no se recuerda)
./bin/inventario_entorno --salida INVENTARIO-ENTORNO.md

# Hora del mundo y comprobación del reloj (proyecto Cargo)
cd taller-cargo && cargo run --locked --bin hora_mundial -- --comprobar
```

## Diagrama de flujo · `generar_variantes`

```
PIEZA.md (pública, no se toca)
   │
   ├─► extraer URLs ──► clasifica() de comun ──► SEGURO / REVISAR / ALTO RIESGO
   │
   ├─► META: cada URL ──► su nombre de dominio
   │         neutraliza_dominios()  (dos pasadas)
   │         reemplazar sección de enlaces ──► «📤 Compartir sin enlaces»
   │         hashtags() ──► recortar_meta::recortar() hasta 48.000
   │         ──► PIEZA-META.md ──► validar_publicacion::validar()
   │
   └─► PRIVADA: solo se conservan las URLs SEGURO; el resto, por nombre
             ──► PIEZA-PRIVADA.md ──► validar_publicacion::validar()
```

## API de `comun.rs`

| Símbolo | Firma | Para qué |
|---|---|---|
| `Json` | `enum` con `parse(&str)`, `to_pretty()`, `get(clave)`, `as_str()`, `as_i64()` | JSON mínimo, misma salida que `json.dumps(indent=1)` |
| `Json::obj` / `Json::str` / `Json::int` | constructores | armar informes |
| `clasifica` | `(&str) -> (&'static str, &'static str)` | categoría Meta de una URL y su motivo |
| `cual` | `(&str) -> Option<PathBuf>` | buscar en PATH (`shutil.which`) |
| `permisos` | `(&Path) -> u32` | permisos octales (0o600…) |
| `libre_kb` | `(&Path) -> u64` | espacio libre en KB (`df -k`) |
| `corre` | `(&str, &[&str]) -> (bool, Vec<String>)` | ejecutar y capturar la primera línea |

`comun` es la única fuente de estas utilidades; cada herramienta lo incluye con `mod comun;` (o `#[path]` desde `taller-cargo`). Sus propias pruebas corren dentro de cada herramienta que lo incluye.

## Convenciones

- Edición 2021. En la raíz, cero dependencias externas.
- Cada herramienta: pruebas unitarias, equivalencia con Python y benchmark medido antes de darla por migrada.
- Los binarios no se suben: `make limpiar` los regenera.
- Lo no medido se declara: nunca se aprueba por silencio.
