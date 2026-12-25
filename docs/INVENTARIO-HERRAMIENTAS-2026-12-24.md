# INVENTARIO DE HERRAMIENTAS · 2026-12-24 (migracion a Rust)

Inventario generado por script sobre el repo, contando `taller-rust/*.rs` **y** `taller-rust/taller-cargo/src/bin/*.rs`.
CSV completo: `taller-informes/inventario-herramientas-2026-12-24.csv`.

## Resumen

| Estado | Piezas |
|---|---:|
| CON PAR | 45 |
| COPIA DE PROYECTO | 43 |
| SIN PAR · taller-cargo | 14 |
| ENVOLTURA/ENTORNO | 9 |
| SIN PAR | 8 |
| SUITE (oraculo Python) | 7 |
| INFRA | 2 |
| Demo de bindings | 1 |
| Rust sin origen Python (solo-Rust) | 35 |

## SIN PAR · taller-cargo (red/API)

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| entorno/buscar-v2.py | 98 |  |  | SI | red/API: destino cargo |
| entorno/medir-velocidad.py | 83 |  |  | SI | red/API: destino cargo |
| entorno/medir.py | 83 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/cierre.py | 252 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/espejar.py | 199 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/gh.py | 229 |  |  | SI | red/API: destino cargo |
| habilidades/kit/anotaciones.py | 138 |  |  | SI | red/API: destino cargo |
| habilidades/kit/idiosincrasia.py | 184 |  |  | SI | red/API: destino cargo |
| habilidades/kit/reanudar.py | 187 |  |  | SI | red/API: destino cargo |
| kit/clonar.py | 103 |  |  | SI | red/API: destino cargo |
| kit/reanudar.py | 187 |  |  | SI | red/API: destino cargo |
| taller-herramientas/censo-ecosistema.py | 164 |  |  | SI | red/API: destino cargo |
| taller-herramientas/censo_robusto.py | 168 |  |  | SI | red/API: destino cargo |
| taller-herramientas/generar-mega-censo.py | 123 |  |  | SI | red/API: destino cargo |

## SIN PAR (locales puras)

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| equipo/habilidades/escanear.py | 245 |  |  | no | local pura |
| equipo/habilidades/habilidades.py | 135 |  |  | no | local pura |
| equipo/habilidades/porton.py | 119 |  |  | no | local pura |
| equipo/habilidades/verificar_issues.py | 194 |  |  | no | local pura |
| kit/entorno.py | 301 |  |  | no | local pura |
| kit/validar_workflows.py | 116 |  |  | no | local pura |
| lib/auditoria.py | 52 |  |  | no | local pura |
| lib/medicion.py | 72 |  |  | no | local pura |

## ENVOLTURA/ENTORNO

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| bin/checkpoint.sh | 37 |  |  | no | shell de arranque; no migrable por diseno |
| bin/preparar-espacio-trabajo.sh | 75 |  |  | SI | shell de arranque; no migrable por diseno |
| bin/preparar-gradle.sh | 42 |  |  | no | shell de arranque; no migrable por diseno |
| entorno/gh-credential.sh | 10 |  |  | no | shell de arranque; no migrable por diseno |
| entorno/restaurar-toolchain-kotlin.sh | 83 |  |  | SI | shell de arranque; no migrable por diseno |
| equipo/habilidades/arranque.sh | 37 |  |  | no | shell de arranque; no migrable por diseno |
| equipo/habilidades/montar_entorno.sh | 57 |  |  | SI | shell de arranque; no migrable por diseno |
| taller-herramientas/vigilar-proceso.sh | 89 |  |  | no | shell de arranque; no migrable por diseno |
| taller-trabajo/reverificar.sh | 15 |  |  | no | shell de arranque; no migrable por diseno |

## SUITE (oraculo Python)

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| equipo/habilidades/test_guard.py | 99 |  |  | no | no es herramienta migrable |
| taller-herramientas/tests/test_censo_robusto.py | 161 |  |  | no | no es herramienta migrable |
| taller-herramientas/tests/test_revisar_contenido.py | 75 |  |  | no | no es herramienta migrable |
| taller-herramientas/tests/test_validar_publicacion.py | 155 |  |  | no | no es herramienta migrable |
| tests/pruebas.py | 71 |  |  | no | no es herramienta migrable |
| tests/test_espacio_trabajo.py | 50 |  |  | no | no es herramienta migrable |
| tests/test_pruebas_descubiertas.py | 59 |  |  | no | no es herramienta migrable |

## INFRA

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| lib/__init__.py | 3 |  |  | no |  |
| taller-herramientas/__init__.py | 2 |  |  | no |  |

## Demo de bindings

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| taller-rust/red-bindings/pruebas/demo.py | 42 |  |  | no | prueba de interoperabilidad, no herramienta |

## CON PAR (existe el .rs, en raiz o en taller-cargo)

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| bin/compuerta-canal-y-mision.py | 141 | compuerta_canal | raiz | no | PARCIAL: verificar alcance (canal y mision vs solo canal) |
| bin/medir-pieza | 84 | medir_pieza | raiz | no |  |
| bin/pruebas-descubiertas.py | 56 | pruebas_descubiertas | raiz | no |  |
| bin/trasladar-issues.py | 98 | trasladar_issues | raiz | SI |  |
| armeria/herramientas/ojo.py | 373 | ojo | raiz | SI | par ojo.rs pendiente de cotejo de alcance (copia en armeria/) |
| equipo/habilidades/guard.py | 210 | guard | raiz | no |  |
| equipo/habilidades/verificar.py | 112 | verificar | raiz | SI |  |
| habilidades/comparar.py | 145 | comparar | cargo | no |  |
| habilidades/localizar_riesgo.py | 63 | localizar_riesgo | raiz | no |  |
| habilidades/verificar_perfil.py | 155 | verificar_perfil | raiz | no |  |
| proyectos/equipo/herramientas/guard.py | 192 | guard | raiz | no |  |
| proyectos/kisara/comparar.py | 162 | comparar | cargo | no |  |
| proyectos/kisara/localizar_riesgo.py | 68 | localizar_riesgo | raiz | no |  |
| taller/clasificar_arbol.py | 45 | clasificar_arbol | raiz | no |  |
| taller/doctor.py | 98 | doctor | raiz | SI |  |
| taller/empujar_carpeta.py | 113 | empujar_carpeta | cargo | SI |  |
| taller/empujar_por_api.py | 77 | empujar_por_api | cargo | SI |  |
| taller/inventario_entorno.py | 112 | inventario_entorno | raiz | SI |  |
| taller/ojo_indices.py | 114 | ojo_indices | cargo | SI |  |
| taller/verificar_enlaces.py | 99 | verificar_enlaces | cargo | SI |  |
| taller-herramientas/anotar_emojis.py | 51 | anotar_emojis | raiz | no |  |
| taller-herramientas/censo-fmhy.py | 175 | censo_fmhy | raiz | SI |  |
| taller-herramientas/clasificar_arbol.py | 52 | clasificar_arbol | raiz | no |  |
| taller-herramientas/clasificar_enlaces_meta.py | 115 | clasificar_enlaces_meta | raiz | SI |  |
| taller-herramientas/comparar.py | 175 | comparar | cargo | SI |  |
| taller-herramientas/consultar_forja.py | 127 | consultar_forja | cargo | SI |  |
| taller-herramientas/doctor.py | 97 | doctor | raiz | SI |  |
| taller-herramientas/empujar_carpeta.py | 166 | empujar_carpeta | cargo | SI |  |
| taller-herramientas/empujar_por_api.py | 105 | empujar_por_api | cargo | SI |  |
| taller-herramientas/escanear_linaje.py | 101 | escanear_linaje | raiz | no |  |
| taller-herramientas/generar-censo-appteka-md.py | 181 | generar_censo_appteka_md | raiz | no |  |
| taller-herramientas/generar-indice-publicaciones.py | 97 | generar_indice_publicaciones | raiz | no |  |
| taller-herramientas/generar_variantes.py | 187 | generar_variantes | raiz | SI |  |
| taller-herramientas/hora_mundial.py | 99 | hora_mundial | cargo | SI |  |
| taller-herramientas/inventario_entorno.py | 112 | inventario_entorno | raiz | SI |  |
| taller-herramientas/ojo_indices.py | 115 | ojo_indices | cargo | SI |  |
| taller-herramientas/portero-taller.py | 116 | portero-taller | raiz | SI |  |
| taller-herramientas/recortar_meta.py | 80 | recortar_meta | raiz | no |  |
| taller-herramientas/revisar_contenido.py | 300 | revisar_contenido | raiz | no |  |
| taller-herramientas/tonos_200.py | 213 | tonos_200 | raiz | no |  |
| taller-herramientas/validar_publicacion.py | 220 | validar_publicacion | raiz | no |  |
| taller-herramientas/verificar_enlaces.py | 123 | verificar_enlaces | cargo | SI |  |
| taller/sincronizar.sh | 79 | sincronizar | cargo | SI |  |
| taller-herramientas/retomar.sh | 71 | retomar | cargo | no |  |
| taller-herramientas/sincronizar.sh | 94 | sincronizar | cargo | SI |  |

## Solo-Rust (sin origen Python en este repo)

`base64`, `buscar`, `clasificar_enlaces`, `comparar_arboles`, `comparar_kotlin`, `consulta`, `contar`, `contar_herramientas`, `csv`, `diff`, `duplicados`, `entropia`, `escenarios`, `fechas`, `historial`, `indice`, `jsonl`, `linea`, `logs`, `manifiesto`, `metricas`, `ordenar`, `orquestar`, `paleta`, `permisos`, `plantilla`, `plugins`, `rango`, `regresion`, `revisar_texto`, `secretos`, `tabla`, `texto`, `unir`, `vulnerabilidades`

## Herramientas usadas en los chats y su registro

- Del taller (con par): 59 herramientas en `taller-rust/` (raiz; 60 ficheros `.rs` incl. `comun.rs`) + 9 en `taller-cargo` — censos, mediciones, validadores y sincronizacion usados en los chats. Verificado el 2026-12-25: `make pruebas` 718 ejecuciones/0 fallos en raiz, `cargo test --locked` 52 pruebas/0 fallos y `red-bindings` 6 pruebas + demos C/Python en verde.
- **Fuera del repo (riesgo):** `$TMPDIR/clasificar_candidatos.py` (clasificacion 416, cerrada 24-dic) y scripts historicos de sincronizacion; pendiente P7: versionarlos o archivarlos con respaldo.
- `make prueba` (oraculo Python del repo) se mantiene hasta la decision final del dueno (regla del README: cero dependencias).