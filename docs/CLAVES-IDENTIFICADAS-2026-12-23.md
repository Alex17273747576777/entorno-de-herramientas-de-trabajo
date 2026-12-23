# Identificación de claves · 2026-12-23

**Esto no guarda claves.** Guarda solo la clasificación (prefijo → proveedor). Las claves completas están expuestas en el chat y deben revocarse; no se escriben en disco ni se vuelven a imprimir.

## Mejor identificación posible (sin probarlas contra ningún servicio)

| Prefijo | Proveedor probable | Confianza | Por qué |
|---|---|---|---|
| `sk-ant-…` | **Claude** (Anthropic) | Alta | prefijo de Anthropic; la forma no es la clásica `sk-ant-api03-…` |
| `sk-proj-…` | **OpenAI** | Alta | prefijo de proyecto de OpenAI |
| `8ef6c2bf…` | sin identificar | Baja | formato `<hex>.<sufijo>`: no coincide con los formatos clásicos de la lista |
| `lms-sk-…` | **LM Studio** | Media | el propio prefijo empieza por `lms` |
| `f3dd0836…` | sin identificar | Baja | mismo formato que la anterior |
| `mstrl_…` | **Mistral** | Media-alta | `mstrl` es la abreviatura de Mistral |
| `8ef6c2bf…-kXfg` | sin identificar | Baja | variante del mismo formato `<hex>.<sufijo>` |
| `sk-a806…` | **DeepSeek** u otro compatible con OpenAI | Baja | `sk-` + 32 hex; no es OpenRouter (`sk-or-v1-…`) |
| `gsk_…` | **Groq** | Alta | prefijo de Groq |
| `AQ.Ab8R…` | **Gemini** (Google) | Media | es la única con forma de clave de Google, aunque no es el clásico `AIza…` |

**Sin representar de su lista:** OpenRouter (ninguna clave empieza por `sk-or-v1-`) y Ollama (normalmente no usa clave). Las tres de formato `<hex>.<sufijo>` podrían ser de un mismo proveedor que no está en la lista.

**Por qué no hay certeza:** sin enviar cada clave a su servicio (lo que no haré) solo se puede juzgar el formato, y dos proveedores pueden usar formas parecidas.

## Recordatorio de seguridad

- Revóquelas y cree otras nuevas en cada panel.
- Guárdelas donde se configuren: los ajustes de proveedores de la app (almacén cifrado) o un gestor de contraseñas, nunca en un fichero del taller ni en un chat.
