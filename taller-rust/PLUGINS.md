# Plugins del taller · API v1

`plugins.rs` convierte el taller en un **núcleo con plugins**: programas externos descritos por un manifiesto JSON que el núcleo registra, valida, ejecuta y mide. Cargar o descargar un plugin es registrar o quitar su manifiesto: **el núcleo no se reinicia**.

## Qué es y qué no es

- **Es** aislamiento de *dependencias y entorno*: cada plugin es un proceso con su propio `PATH`, `HOME` y `TMPDIR` mínimos, y su propio ciclo de vida.
- **No es** una caja de seguridad: un plugin corre con los permisos del usuario. Un plugin de confianza, no un desconocido descargado.
- **No** carga código nativo dentro del proceso (eso exigiría una ABI estable y `dlopen`). La «carga en caliente» es de manifiestos y procesos.

## Arquitectura

```
                 ┌───────────────────────────────┐
                 │           Núcleo              │
                 │  Registro (manifiestos)       │
                 │   · validar versiones         │
                 │   · resolver dependencias     │
                 │   · métricas persistentes     │
                 └───────┬───────────────────────┘
                         │  ejecutar(nombre, entrada JSON)
                 ┌───────▼───────────────────────┐
                 │  Proceso del plugin (sh -c)   │
                 │  entorno mínimo · cwd propio  │
                 │  stdin JSON → stdout JSON     │
                 └───────┬───────────────────────┘
                         │
                 ┌───────▼───────────────────────┐
                 │  Métricas: ejecuciones, fallos│
                 │  ms totales, último estado    │
                 └───────────────────────────────┘
```

## Manifiesto

Un fichero `<nombre>.json` por plugin en la carpeta de plugins:

```json
{
 "nombre": "eco",
 "version": "1.0.0",
 "comando": "sh eco.sh",
 "capacidades": ["texto"],
 "requiere": [],
 "timeout_ms": 3000
}
```

| Campo | Obligatorio | Significado |
|---|---|---|
| `nombre` | sí | identificador único: letras, dígitos, `-`, `_`, `.` |
| `version` | sí | SemVer del plugin (`MAYOR.MENOR.PARCHE[-pre]`) |
| `comando` | sí | orden que se pasa a `sh -c`, con el directorio de plugins como `cwd` |
| `capacidades` | no | etiquetas libres de lo que ofrece |
| `requiere` | no | nombres de otros plugins que deben existir y cargarse antes |
| `timeout_ms` | no | tiempo máximo; por defecto 10 000 |

## Versionado semántico de la API

- `API_MAYOR = 1` en el núcleo.
- Un plugin cuya **mayor** no coincida con la de la API se rechaza al cargar (con mensaje).
- **Mayor**: cambios incompatibles en el manifiesto, la CLI o el protocolo de entrada/salida.
- **Menor**: campos o subcomandos nuevos, compatibles hacia atrás.
- **Parche**: correcciones sin cambio de interfaz.
- El registro de cambios de la API vive en este documento y en `PLAN-MIGRACION-RUST.md`; cada release anota lo que cambia.

## CLI

```bash
plugins [--dir CARPETA] list                 # orden de carga y métricas
plugins [--dir CARPETA] validar              # versiones, dependencias y ciclos
plugins [--dir CARPETA] metricas [--json]    # estado persistido
plugins [--dir CARPETA] salud [--max-media-ms N] [--max-fallos N]  # umbrales; sale 1 si hay alerta
plugins [--dir CARPETA] registrar MANIFIESTO.json
plugins [--dir CARPETA] quitar NOMBRE        # descarga en caliente
plugins [--dir CARPETA] run NOMBRE '{"json": 1}'
```

`--dir` por defecto: `plugins` (relativo al directorio actual).

## Cómo se ejecuta un plugin

1. Se comprueba que existe y que sus dependencias están registradas.
2. Se lanza `sh -c comando` con `cwd` en la carpeta de plugins, **entorno limpio** (`PATH`, `HOME`, `TMPDIR` mínimos) y stdin/stdout/stderr por tubería.
3. La entrada JSON se escribe en stdin; la salida debe ser **JSON por stdout**.
4. Si tarda más que `timeout_ms`, se mata su grupo de procesos (nietos incluidos) y se registra el fallo.
5. Se apuntan las métricas y se persisten en `.metricas.json`.

**Salida de ejemplo real** (demo del 21-dic):

```
$ plugins --dir /tmp/plugins-demo run eco '{"hola": "mundo", "n": 2}'
{
 "hola": "mundo",
 "n": 2
}
$ plugins --dir /tmp/plugins-demo metricas
  eco                  ejecuciones: 1 · fallos: 0 · media: 88.0 ms · último: 88 ms (ok)
```

## Tutorial: el primer plugin

1. Crea la carpeta y el programa:

```bash
mkdir -p ~/plugins-demo && cd ~/plugins-demo
cat > eco.sh <<'EOF'
#!/bin/sh
# Devuelve la entrada tal cual.
cat
EOF
chmod +x eco.sh
```

2. Escribe el manifiesto `eco.json`:

```json
{"nombre": "eco", "version": "1.0.0", "comando": "sh eco.sh", "capacidades": ["texto"]}
```

3. Regístralo y pruébalo (desde donde tengas el binario `plugins`):

```bash
plugins --dir ~/plugins-demo registrar ~/plugins-demo/eco.json
plugins --dir ~/plugins-demo run eco '{"hola": "mundo"}'
plugins --dir ~/plugins-demo metricas
```

4. Para descargarlo sin reiniciar nada:

```bash
plugins --dir ~/plugins-demo quitar eco
```

## Pruebas

```bash
cd taller-rust && rustc --edition 2021 --test plugins.rs -o bin/test-plugins && ./bin/test-plugins
```

Cubren: SemVer (orden, pre-release, incompatibilidad), validación de manifiestos, carga/descarga en caliente, nombres duplicados, dependencias y ciclos, ejecución real con JSON, **no herencia del entorno del núcleo**, timeout con métrica de fallo, **muerte del nieto tras el timeout**, salida no JSON y error del plugin, acumulación y persistencia de métricas, rechazo de otra mayor y **carga de 30 ejecuciones con su media medida**.

## Aislamiento y límites: lo que hay y lo que no

**Implementado aquí (y probado):**

- El plugin corre en su **propio grupo de procesos**; al vencer el tiempo se mata el grupo entero, no solo al intérprete (prueba: un nieto lanzado por el plugin ya no existe después del timeout).
- **Tope de CPU** con `ulimit -t` (heredado por los hijos), además del tiempo de pared del núcleo.
- **Entorno limpio**: no hereda variables del núcleo (prueba incluida).
- **Métricas persistentes** por plugin y subcomando `salud`, que sale con código 1 si se superan los umbrales (`--max-fallos`, `--max-media-ms`): ese código es el gancho para una alerta.
- **Prueba de carga ligera**: 30 ejecuciones seguidas, medidas en cada pasada (en este equipo, 73,4 ms de media por ejecución el 21-dic-2026).

**Las estrategias propuestas que este entorno no puede aplicar:**

| Estrategia | Aquí | En un despliegue de servidor |
|---|---|---|
| 1 · Contenedores ligeros | No disponible: Android/Termux no tiene Docker | Imagen mínima con solo `sh` y el plugin |
| 2 · Sandboxing (firejail, nsjail, gvisor) | No disponible: exige namespaces/root | `nsjail`/`bwrap` con red y FS restringidos |
| 3 · cgroups (CPU, memoria, E/S) | No disponible: sin permisos | `systemd-run --scope -p CPUQuota=… MemoryMax=…` |
| 4 · Límites de pod (Kubernetes) | No aplica: no hay clúster | `requests`/`limits` en el manifiesto |
| 5 · Monitoreo continuo | Parcial: métricas en disco + `salud` | Exportarlas a Prometheus/Grafana |
| 6 · Alertas automáticas | Parcial: `salud` devuelve 1 | Enganchar ese código a Slack/PagerDuty |

## Límites declarados

- El JSON se valida al entrar y al salir; no hay esquema por plugin (las capacidades son etiquetas).
- La cobertura instrumentada sigue sin medirse (no hay build instrumentado); la carga medida es la del arranque de procesos, no la de un plugin pesado.
- Un plugin puede escribir en la carpeta que se le da (`cwd`): el aislamiento es de entorno y de proceso, **no de permisos**.
- El tope de CPU depende de que el `sh` del sistema soporte `ulimit -t` (si no, se ignora y se declara).
