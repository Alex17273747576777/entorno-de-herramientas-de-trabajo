# Catálogo de conectores del espacio de trabajo · probado 2026-12-13

Cada conector se probó con **una llamada real de solo lectura** (no con una suposición).
Un fallo se reporta como fallo.

| # | Conector | Herramientas | Prueba | Resultado |
|---|---|---:|---|---|
| 1 | `notes_mcp` | 9 | `notes_list` | ✓ 0 notas (vacío real) |
| 2 | `theme_mcp` | 12 | `theme_list` | ✓ tema en system · sunny_sky / moonlit_lake |
| 3 | `language_mcp` | 14 | `language_list` | ✓ en pantalla `repo.es` |
| 4 | `network_mcp` | 31 | `net_status` | ✓ captura OFF · sesión s1 · certificado sin instalar |
| 5 | `jarvis_mcp` | 61 | `jarvis_status {text}` | ✓ pide un argumento `text`; con él responde ok |
| 6 | `browser_mcp` | 18 | `browser_list_tabs` | ✓ 1 pestaña abierta (github.com/antigem) |
| 7 | `terminal_mcp` | 6 | `terminal_list_sessions` | ✓ 0 sesiones |
| 8 | `mini_app_developer_mcp` | 19 | `miniapp_list` | ✓ modo desarrollo · sin apps · sin clave aún |
| 9 | `custom_plugin_developer_mcp` | 12 | `webview_extension_list` | ✓ extensiones listadas (2D Video Editing Studio…) |
| 10 | `android_automation_mcp` | 19 | `android_get_status` | ✓ Android 13 (API 33) · TECNO BG7 · 720x1612 |
| 11 | `pet_mcp` | 15 | `pet_list` | ✓ en uso `marea-67d48589` |
| 12 | `stitch` | 17 | `list_projects` | ✗ **Unauthorized**: requiere la sesión de Stitch del dueño |

**Total: 233 herramientas en 12 conectores.** 11 de 12 probados en verde; 1 rojo real
(`stitch`), que no es un falso positivo: es falta de autenticación de la cuenta del dueño.

## Cómo se usa cada uno en el taller

- **Notas / Temas / Idioma** (`notes_mcp`, `theme_mcp`, `language_mcp`): leer y escribir notas,
  temas e idiomas de la app. Son mutadores: se prueban con lecturas antes de tocar.
- **Red** (`network_mcp`): capturar y analizar tráfico de apps propias. Necesita `net_capture` arrancado.
- **Jarvis** (`jarvis_mcp`): controlar la app; `jarvis_status` exige `text`.
- **Navegador** (`browser_mcp`): abrir y operar páginas en el navegador de la app.
- **Terminal** (`terminal_mcp`): sesiones de terminal persistentes.
- **Mini apps / Plugins / Mascotas** (`mini_app_developer_mcp`, `custom_plugin_developer_mcp`, `pet_mcp`):
  crear, probar e instalar los productos de la app (ya se usaron para la mascota Marea).
- **Automatización Android** (`android_automation_mcp`): pantalla virtual, toques, UI tree,
  `adb shell` con el acceso que elija el dueño.
- **Stitch**: diseño de UI; pendiente de la cuenta del dueño.

## Reglas del taller para estos conectores

1. Primero se lee (lista/estado), luego se actúa.
2. Un fallo de autenticación se dice con su nombre, no se disfraza.
3. Ninguna prueba es un falso positivo: cada línea de arriba es una llamada que ocurrió hoy.
