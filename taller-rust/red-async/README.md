# red-async · red asíncrona con pool y carga medida

Implementación de la fase 3 del taller Rust: sockets asíncronos, pool de conexiones y carga de
10.000 peticiones **contra el propio teléfono** (127.0.0.1). No apunta a servidores ajenos: enviar
10.000 peticiones a un tercero sería abusivo, y esta casa no lo hace.

## Qué incluye

- `servidor`: HTTP mínimo en localhost (tokio), con trabajo simulado de 2 ms y keep-alive.
- `Pool`: conexiones reutilizables (Mutex de libres + contador de creadas).
- `carga(n, concurrencia)`: lanza N peticiones con un Semaphore y recoge latencias.
- Métricas: peticiones, concurrencia, errores, conexiones creadas, tiempo total, throughput y
  latencia p50/p95/máx.

## Instalación (con red)

```bash
cargo build --release     # descarga tokio y compila
cargo test                # 2 pruebas
cargo run --release -- 10000 200
```

Las dependencias se bajan de crates.io (índice `index.crates.io`, verificado 200 en este entorno).

## Resultado medido (2026-12-17, TECNO BG7)

```
peticiones          10000
concurrencia         200
errores                0
conexiones creadas   200
tiempo total        3316 ms
throughput        3016 pet/s
latencia p50        45913 µs
latencia p95       108238 µs
latencia máx      832683 µs
```

## Cómo se lee

- **0 errores**: las 10.000 respuestas llegaron.
- **200 conexiones para 10.000 peticiones**: 50 usos por conexión: el pool cumple su función.
- **Latencia p50 46 ms y máx 833 ms**: la cola con 200 concurrentes en un teléfono modesto: el máximo es la espera, no un fallo.
- **3.016 pet/s**: el servidor duerme 2 ms por petición; con 200 concurrentes el techo teórico es 200/0,002 = 100.000 pet/s, pero el aparato y la cola dan 3.016: medido, no supuesto.

## Límites declarados

- Solo localhost (por diseño).
- No mide consumo de memoria por petición (el entorno no trae `/usr/bin/time -v`).
- Bindings a otros lenguajes: pendientes (requieren `cbindgen`/`bindgen`).

## Pruebas

- `una_peticion_funciona`: la latencia se mide.
- `el_pool_reutiliza_conexiones`: la segunda petición no abre conexión nueva (esto cazó un defecto real: el servidor cerraba tras una respuesta; se corrigió con keep-alive).
