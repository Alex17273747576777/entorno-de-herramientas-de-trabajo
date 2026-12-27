# INVENTARIO DE HERRAMIENTAS · 2026-12-27 (generado por generar_inventario_set.rs)

Generado por script sobre el repo (no editar a mano: se regenera).
CSV completo: `taller-informes/inventario-herramientas-2026-12-24.csv`.

## Resumen

| Estado | Piezas |
|---|---:|
| CON PAR | 52 |
| COPIA DE PROYECTO | 39 |
| SIN PAR · taller-cargo | 16 |
| SUITE (oraculo Python) | 10 |
| ENVOLTURA/ENTORNO | 8 |
| INFRA | 2 |
| SIN PAR | 1 |
| Demo de bindings | 1 |

## CON PAR

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| armeria/herramientas/ojo.py | 372 | ojo | raiz | SI | par ojo.rs pendiente de cotejo de alcance (copia en armeria/) |
| bin/compuerta-canal-y-mision.py | 140 | compuerta_canal | raiz | no | PARCIAL: verificar alcance (canal y mision vs solo canal) |
| bin/medir-pieza | 83 | medir_pieza | raiz | no |  |
| bin/pruebas-descubiertas.py | 55 | pruebas_descubiertas | raiz | no |  |
| bin/trasladar-issues.py | 97 | trasladar_issues | raiz | SI |  |
| equipo/habilidades/escanear.py | 244 | escanear | raiz | no |  |
| equipo/habilidades/guard.py | 209 | guard | raiz | no |  |
| equipo/habilidades/habilidades.py | 134 | habilidades | raiz | no |  |
| equipo/habilidades/porton.py | 118 | porton | raiz | no |  |
| equipo/habilidades/verificar.py | 111 | verificar | raiz | SI |  |
| espacio-trabajo/espejos/plano.py | 185 | plano | raiz | no |  |
| habilidades/comparar.py | 144 | comparar | cargo | no |  |
| habilidades/localizar_riesgo.py | 62 | localizar_riesgo | raiz | no |  |
| habilidades/verificar_perfil.py | 154 | verificar_perfil | raiz | no |  |
| kit/validar_workflows.py | 115 | validar_workflows | raiz | no |  |
| lib/auditoria.py | 51 | medir_pieza | raiz | no | motor de medir_pieza (medicion equivalente; CLI distinta) |
| lib/medicion.py | 71 | medir_pieza | raiz | no | motor de medir_pieza (medicion equivalente; CLI distinta) |
| proyectos/equipo/herramientas/guard.py | 191 | guard | raiz | no |  |
| proyectos/kisara/comparar.py | 161 | comparar | cargo | no |  |
| proyectos/kisara/localizar_riesgo.py | 67 | localizar_riesgo | raiz | no |  |
| taller-herramientas/anotar_emojis.py | 50 | anotar_emojis | raiz | no |  |
| taller-herramientas/censo-fmhy.py | 173 | censo_fmhy | raiz | SI |  |
| taller-herramientas/clasificar_arbol.py | 51 | clasificar_arbol | raiz | no |  |
| taller-herramientas/clasificar_enlaces_meta.py | 114 | clasificar_enlaces_meta | raiz | SI |  |
| taller-herramientas/comparar.py | 174 | comparar | cargo | SI |  |
| taller-herramientas/consultar_forja.py | 126 | consultar_forja | cargo | SI |  |
| taller-herramientas/doctor.py | 96 | doctor | raiz | SI |  |
| taller-herramientas/empujar_carpeta.py | 165 | empujar_carpeta | cargo | SI |  |
| taller-herramientas/empujar_por_api.py | 104 | empujar_por_api | cargo | SI |  |
| taller-herramientas/escanear_linaje.py | 100 | escanear_linaje | raiz | no |  |
| taller-herramientas/generar-censo-appteka-md.py | 180 | generar_censo_appteka_md | raiz | no |  |
| taller-herramientas/generar-indice-publicaciones.py | 96 | generar_indice_publicaciones | raiz | no |  |
| taller-herramientas/generar_variantes.py | 186 | generar_variantes | raiz | SI |  |
| taller-herramientas/hora_mundial.py | 98 | hora_mundial | cargo | SI |  |
| taller-herramientas/inventario_entorno.py | 111 | inventario_entorno | raiz | SI |  |
| taller-herramientas/ojo_indices.py | 114 | ojo_indices | cargo | SI |  |
| taller-herramientas/portero-taller.py | 154 | portero-taller | raiz | SI |  |
| taller-herramientas/recortar_meta.py | 79 | recortar_meta | raiz | no |  |
| taller-herramientas/retomar.sh | 79 | retomar | cargo | no |  |
| taller-herramientas/revisar_contenido.py | 299 | revisar_contenido | raiz | no |  |
| taller-herramientas/sincronizar.sh | 93 | sincronizar | cargo | SI |  |
| taller-herramientas/tonos_200.py | 212 | tonos_200 | raiz | no |  |
| taller-herramientas/validar_publicacion.py | 219 | validar_publicacion | raiz | no |  |
| taller-herramientas/verificar_enlaces.py | 122 | verificar_enlaces | cargo | SI |  |
| taller/clasificar_arbol.py | 44 | clasificar_arbol | raiz | no |  |
| taller/doctor.py | 97 | doctor | raiz | SI |  |
| taller/empujar_carpeta.py | 112 | empujar_carpeta | cargo | SI |  |
| taller/empujar_por_api.py | 76 | empujar_por_api | cargo | SI |  |
| taller/inventario_entorno.py | 111 | inventario_entorno | raiz | SI |  |
| taller/ojo_indices.py | 113 | ojo_indices | cargo | SI |  |
| taller/sincronizar.sh | 78 | sincronizar | cargo | SI |  |
| taller/verificar_enlaces.py | 98 | verificar_enlaces | cargo | SI |  |

## COPIA DE PROYECTO

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| proyectos/biblioteca-masiva/mediciones/compatibilidad_esquema_tabs.py | 53 |  |  | no |  |
| proyectos/biblioteca-masiva/mediciones/medida_sql.py | 33 |  |  | no |  |
| proyectos/biblioteca-masiva/mediciones/validar_migracion.py | 63 |  |  | no |  |
| proyectos/biblioteca-masiva/validar_sql.py | 59 |  |  | no |  |
| proyectos/biblioteca-masiva/vigilar-frentes.sh | 71 |  |  | no |  |
| proyectos/cero-X/herramientas/auditar-referencias.py | 535 |  |  | no |  |
| proyectos/cero-X/herramientas/bajar-referencias.sh | 157 |  |  | no |  |
| proyectos/cero-X/herramientas/comprobar_entorno.py | 130 |  |  | no |  |
| proyectos/cero-X/herramientas/latido.py | 505 |  |  | no |  |
| proyectos/cero-X/herramientas/preparar-entorno-android.sh | 101 |  |  | no |  |
| proyectos/cero-X/herramientas/rearmar-git.sh | 208 |  |  | no |  |
| proyectos/comprobar-copias.sh | 205 |  |  | no |  |
| proyectos/equipo/herramientas/cerrar-turno.sh | 80 |  |  | no |  |
| proyectos/equipo/herramientas/montar_entorno.sh | 47 |  |  | no |  |
| proyectos/equipo/herramientas/tokens.py | 89 |  |  | no |  |
| proyectos/gltools-reborn/herramientas/auditar_releases.py | 135 |  |  | no |  |
| proyectos/gltools-reborn/herramientas/censo_apk.py | 101 |  |  | no |  |
| proyectos/gltools-reborn/herramientas/preparar_firma.py | 122 |  |  | no |  |
| proyectos/gltools-reborn/herramientas/verificar_version.py | 83 |  |  | no |  |
| proyectos/kisara/comprobar_tests.py | 110 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/ENTORNO-DE-TRABAJO/bin/checkpoint.sh | 36 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/ENTORNO-DE-TRABAJO/bin/reaplicar-estructura.sh | 57 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/casa-sellada-2026-11-15/autoprueba.py | 149 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/derivar_plataformas.py | 127 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/reaplicar-estructura.sh | 67 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/vara.py | 651 |  |  | no |  |
| proyectos/la-bandita-archivo/reestructura-idiomas/vara_idiomas.py | 80 |  |  | no |  |
| proyectos/la-bandita/manual-v0.0.1/guarda_lote.py | 306 |  |  | no |  |
| proyectos/la-bandita/manual-v0.0.1/vara_bandita.py | 230 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/01-censar-catalogo-appteka.py | 153 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/02-elegir-y-desmontar.sh | 59 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/03-cerrar-tramo.sh | 181 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/04-incidencias.sh | 99 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/06-auditar-publicado.sh | 144 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/06-auditar-reglas.sh | 103 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/07-diff-de-censos.py | 279 |  |  | no |  |
| proyectos/normas-de-diseno/herramientas/auditar_diseno_generico.py | 691 |  |  | no |  |
| proyectos/restaurar-toolchain-kotlin.sh | 65 |  |  | no |  |
| proyectos/shinku-harness/run.py | 55 |  |  | no |  |

## SIN PAR · taller-cargo

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| entorno/buscar-v2.py | 97 |  |  | SI | red/API: destino cargo |
| entorno/medir-velocidad.py | 82 |  |  | SI | red/API: destino cargo |
| entorno/medir.py | 82 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/cierre.py | 251 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/espejar.py | 198 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/gh.py | 228 |  |  | SI | red/API: destino cargo |
| equipo/habilidades/verificar_issues.py | 193 |  |  | SI | red/API: destino cargo |
| espacio-trabajo/espejos/espejo.py | 234 |  |  | SI | red/API: destino cargo |
| espacio-trabajo/espejos/vigia_issues.py | 119 |  |  | SI | red/API: destino cargo |
| kit/anotaciones.py | 137 |  |  | SI | red/API: destino cargo |
| kit/clonar.py | 102 |  |  | SI | red/API: destino cargo |
| kit/idiosincrasia.py | 183 |  |  | SI | red/API: destino cargo |
| kit/reanudar.py | 186 |  |  | SI | red/API: destino cargo |
| taller-herramientas/censo-ecosistema.py | 163 |  |  | SI | red/API: destino cargo |
| taller-herramientas/censo_robusto.py | 167 |  |  | SI | red/API: destino cargo |
| taller-herramientas/generar-mega-censo.py | 122 |  |  | SI | red/API: destino cargo |

## SUITE (oraculo Python)

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| equipo/habilidades/test_guard.py | 98 |  |  | no | no es herramienta migrable |
| proyectos/gltools-reborn/herramientas/test_censo_apk.py | 100 |  |  | no | no es herramienta migrable |
| proyectos/gltools-reborn/herramientas/test_preparar_firma.py | 78 |  |  | no | no es herramienta migrable |
| proyectos/la-bandita/manual-v0.0.1/test_cierre_editorial.py | 73 |  |  | no | no es herramienta migrable |
| proyectos/la-bandita/manual-v0.0.1/test_guarda_lote.py | 117 |  |  | no | no es herramienta migrable |
| proyectos/la-bandita/manual-v0.0.1/test_manual_coverage.py | 50 |  |  | no | no es herramienta migrable |
| proyectos/la-bandita/manual-v0.0.1/test_vara_bandita.py | 104 |  |  | no | no es herramienta migrable |
| taller-herramientas/tests/test_censo_robusto.py | 160 |  |  | no | no es herramienta migrable |
| taller-herramientas/tests/test_revisar_contenido.py | 74 |  |  | no | no es herramienta migrable |
| taller-herramientas/tests/test_validar_publicacion.py | 154 |  |  | no | no es herramienta migrable |

## ENVOLTURA/ENTORNO

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| bin/checkpoint.sh | 36 |  |  | no | shell de arranque; no migrable por diseno |
| bin/preparar-espacio-trabajo.sh | 74 |  |  | no | shell de arranque; no migrable por diseno |
| bin/preparar-gradle.sh | 41 |  |  | no | shell de arranque; no migrable por diseno |
| entorno/gh-credential.sh | 9 |  |  | no | shell de arranque; no migrable por diseno |
| entorno/restaurar-toolchain-kotlin.sh | 82 |  |  | no | shell de arranque; no migrable por diseno |
| equipo/habilidades/arranque.sh | 36 |  |  | no | shell de arranque; no migrable por diseno |
| equipo/habilidades/montar_entorno.sh | 56 |  |  | no | shell de arranque; no migrable por diseno |
| taller-herramientas/vigilar-proceso.sh | 88 |  |  | no | shell de arranque; no migrable por diseno |

## INFRA

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| lib/__init__.py | 2 |  |  | no |  |
| taller-herramientas/__init__.py | 1 |  |  | no |  |

## SIN PAR

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| kit/entorno.py | 300 |  |  | no |  |

## Demo de bindings

| herramienta | lineas | par_rust | origen_par | red | nota |
|---|---|---|---|---|---|
| taller-rust/red-bindings/pruebas/demo.py | 41 |  |  | no | prueba de interoperabilidad, no herramienta |
