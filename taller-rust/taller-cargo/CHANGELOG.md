# Registro de cambios · taller-cargo

## 0.3.0 · 2026-12-18

- **NUEVAS herramientas**: `consultar_forja` (GitLab/Codeberg: buscar, ficha y fichero con
  sha256 + registro), `retomar` (portero + validación paralela + checkpoint) y
  `sincronizar` (espejo de solo lectura con candado, extracción aparte y estado reanudable).
- `sincronizar`: el temporal es único por llamada (un contador atómico evita carreras entre
  pruebas en paralelo).
- Verificado: `cargo test --locked` y `cargo build --locked` sin avisos.

## 0.2.0 · 2026-12-18

- **NUEVO `lib.rs`**: API compartida del taller (`Api`, `ApiRemota`, `FalloApi`,
  `ClienteApi` y `token()`), y `comun` declarado como módulo público **una sola vez**
  (`#[path]` a `../../comun.rs`).
- **Refactor de unicidad**: los 6 binarios importan del paquete. Eliminadas
  3 copias de `FalloApi`, 2 de `Api` + `ClienteApi`, 1 de `ApiRemota` + `ClienteReal`
  y 6 inclusiones directas de `comun`.
- **Sin cambios de comportamiento**: mismas salidas y mismas pruebas.
- Suite: 35 ejecuciones de prueba en verde (antes 63 por duplicación de `comun`).

## 0.1.0

- Versión inicial del proyecto Cargo: `hora_mundial`, `verificar_enlaces`,
  `ojo_indices`, `empujar_por_api`, `comparar` y `empujar_carpeta`.
