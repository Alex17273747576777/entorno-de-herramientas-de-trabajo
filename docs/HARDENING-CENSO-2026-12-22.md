# Endurecimiento del censo · 2026-12-22

**Qué se pidió:** registro extremadamente detallado, hashes y firmas, alertas a Slack/PagerDuty/Jira, checkpoints en S3, pruebas >90 %, simulaciones de red y disco, equipo y métricas.
**Qué se ha hecho aquí, qué no existe y qué no se hará**, separado sin adornos.

---

## 1 · Implementado hoy

`taller-herramientas/censo_robusto.py` + `taller-herramientas/tests/test_censo_robusto.py`:

| Pieza pedida | Lo que hay |
|---|---|
| Registro detallado | **JSONL** con marca ISO-8601 **con zona** (`2026-12-22T14:35:42.123-04:00`), **`run_id` UUID v4**, nivel (`DEBUG`/`INFO`/`WARN`/`ERROR`), evento y campos (intento, ms, código de salida) |
| Niveles | `--nivel` filtra lo que se escribe |
| Reintentos exponenciales | 1, 2, 4, 8 s con **jitter ±10 %** (`backoff_segundos`, probado con 200 muestras por intento) |
| Timeout | tiempo máximo por comando; se registra como `timeout` y se reintenta |
| Checkpoints | escritura **atómica** (`.tmp` + `os.replace`), estado en JSON, prueba de que no queda temporal |
| Integridad | **SHA-256** de ficheros y del resultado final (probado contra un vector conocido) |
| Combinación de partes | `combina()` une por clave sin duplicados y conserva el registro más reciente |
| Pruebas | **15 pruebas**, todas en verde |
| Cobertura | **99 %** de líneas del módulo (medida con `coverage`; la única línea sin cubrir es el arranque `__main__`) |
| Lint | `ruff`: limpio |

### Flujo de estados (implementado)

```
START → RUNNING → (SUCCESS | ERROR) ── si quedan intentos ──→ RETRY → RUNNING
                                   └─ sin intentos ──────────→ FALLO definitivo
```
- `RETRY` espera `2^intento` segundos con jitter.
- Un timeout cuenta como fallo y reintenta.
- Cada transición queda en el log con su `intento` y su `ms`.

### Variables de configuración reales

| Parámetro | Dónde | Valor |
|---|---|---|
| `MAX_REINTENTOS` | `censo_robusto.MAX_REINTENTOS` | 4 |
| `LOG_LEVEL` | `--nivel` | `INFO` por defecto |
| `CHECKPOINT` | `--checkpoint` | ruta del estado |
| `--hash` | CLI | fichero a resumir con sha256 |

## 2 · Lo que no existe en este entorno (no se finge)

| Pedido | Por qué no | Qué haría falta |
|---|---|---|
| S3 con SSE-KMS y versionado | No hay credenciales ni cliente de AWS | Una cuenta y sus claves (que **no** se piden aquí) |
| Firmas PGP | No hay clave del proyecto y crear una es una decisión del dueño | Una clave y su custodia |
| Slack `#infra-alerts`, PagerDuty, correo, Jira, ServiceNow | No están conectados; el webhook de ejemplo es un marcador | Sus integraciones y credenciales |
| Jenkins / Kubernetes | No hay servidor ni CI propio; el CI real es GitHub Actions | Un clúster o servidor |
| Equipo Ana/Luis/María/Javier | **No existen**: el propio mensaje lo reconoce («el equipo soy solo yo») | Personas reales |
| Simulación de red con `tc` | Requiere root y un kernel con `netem` | Root del dispositivo (no se usa sin permiso) |
| Fallos de disco, cuota S3, OAuth expirado | Requieren montar volúmenes o servicios | Infraestructura de pruebas |
| Cobertura >90 % *de todo el pipeline* | Se mide el módulo nuevo (99 %); el resto del taller no tiene instrumentación | Instrumentar todo el árbol |

## 3 · Lo que no se hará, y por qué

**No se registran variables de entorno ni cabeceras `Authorization`.** Un `GITHUB_TOKEN` o `AWS_SECRET_ACCESS_KEY` en un log es una fuga, aunque el log sea privado: los logs se copian, se suben y se comparten. La regla de la casa es que los secretos nunca se imprimen, y el detector de `secretos` del taller existe precisamente por eso. Se registra *qué comando* se ejecutó, cuánto tardó y qué código devolvió; nunca con qué token.

## 4 · El canal real de escalado

No hay Slack ni PagerDuty conectados. El canal real, como el mensaje reconoce al final, es este chat y las automatizaciones de la app:
- **Automatización de disponibilidad de MusicBrainz** cada 8 h (`aut_29d84eb7e001320nGHY1zs5vj5`), que avisa aquí si falla de forma consecutiva.
- **Automatización trimestral del ecosistema** (`aut_295d6060a001wZ6302L8l2LVOt`).
- Cualquier incidencia del censo se reporta en esta conversación.

## 5 · Métricas de éxito: lo que se puede medir hoy

| Métrica | Valor medido hoy |
|---|---|
| Pruebas del módulo | 15/15 |
| Cobertura del módulo | 99 % |
| Lint | ruff limpio |
| Tiempo de la suite del módulo | ~7,6 s |
| Tasa de fallos de las pruebas | 0 |

Las demás (MTTR, latencia de notificaciones, checkpoints por ejecución en S3, p95 de duración) no tienen infraestructura que las mida: no se inventan.

## 6 · Siguiente paso y responsables

- El único responsable real de este entorno es el dueño, conmigo como ejecutor. No se asignan módulos a personas inexistentes.
- Propuesta para el próximo censo: usar `censo_robusto` como motor (registro + checkpoint + hash) en lugar del script anterior, cuando termine la ejecución en curso.
- Revisión mensual: reprogramar el censo y comparar el nuevo JSON con el anterior por hash.
