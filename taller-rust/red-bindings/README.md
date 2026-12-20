# red-bindings · la clasificación de URLs con ABI de C

Expone el clasificador real de `../clasificar_enlaces.rs` como una biblioteca que
pueden usar C y Python (`ctypes`). No copia la lógica: la incluye con `#[path]`.

## Contrato (`red.h`)

`red.h` **se genera con cbindgen** desde `src/lib.rs` (`make cabecera`). La suite
comprueba que la cabecera commiteada no derive de lo que cbindgen genera hoy
(`cabecera-verificada`).

| Función | Devuelve |
|---|---|
| `int32_t red_clasificar(const char *url)` | `0` seguro · `1` revisar · `2` alto riesgo · `-1` puntero nulo o no UTF-8 |
| `const char *red_categoria(const char *url)` | `SEGURO` / `REVISAR` / `ALTO RIESGO` / `NULL` |
| `const char *red_version(void)` | versión del paquete |

Las cadenas devueltas son estáticas: **no se liberan**.

## Compilar y probar

```bash
make todo      # cargo build --release  (cdylib + staticlib)
make pruebas   # cargo test + demo en C compilada con gcc + demo en Python con ctypes
```

La prueba en C usa `red.h` tal cual y la de Python carga `libred_bindings.so`
con `ctypes`.

## Qué no hace

- No descarga nada ni consulta la red: clasifica texto.
- No valida que una URL exista; eso es de `verificar_enlaces`.

## Sobre `bindgen`

`bindgen` traduce cabeceras de C a Rust (dirección C → Rust). Lo que este
cimiento necesita es lo contrario, Rust → C/Python, y eso lo cubren el header
`red.h` y `ctypes`, probados de extremo a extremo. No se usa `bindgen` porque no
aporta nada a esta dirección; si algún día se consume una biblioteca C desde
Rust, tendrá su propio proyecto.
