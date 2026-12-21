# Análisis estático · 2026-12-21

Registro de las herramientas instaladas esta ronda, de lo que encontraron y de lo que se hizo con cada hallazgo. Todo se ejecutó sobre el repositorio (no sobre las apps), sin compilar ni ejecutar la aplicación.

## Herramientas y verificación de la transferencia

| Herramienta | Versión | Registro |
|---|---|---|
| shellcheck | 0.12.0 | `shfmt-paquete.txt` (SHA256 del paquete Termux: `6c14567b…`) |
| shfmt | 3.15.0 | `shfmt-paquete.txt` (SHA256 `a9595312…`) |
| yamllint | 1.38.0 | `wheels.sha256` |
| radon | 6.0.1 | `wheels.sha256` |
| bandit | 1.9.4 | `wheels.sha256` |
| vulture | 2.16 | `wheels.sha256` |

Las ruedas descargadas se conservan fuera del repositorio; aquí queda su `sha256` para poder volver a comprobarlas.

## Resultados y qué se hizo

| Herramienta | Hallazgos | Estado |
|---|---:|---|
| shellcheck | 17 | **7 corregidos** en guiones propios; 7 quedan solo en copias vendadas (se corrigen en su origen) |
| shfmt | 650 líneas de diferencia de formato | **No aplicado**: el proyecto usa espacios y shfmt tabula por defecto; reformatear sería ruido. Registrado |
| yamllint | 12 | **0** tras añadir `.yamllint` (reglas documentadas: `on:` válido, sin `---`, 120 columnas) |
| radon | complejidad media **B (5,47)** | **Registrado, no refactorizado**: `validar_publicacion.validar` F(47), `escanear_linaje.main` D(28), `comparar.main` D(23), `empujar_carpeta._empujar_una_vez` D(22) |
| bandit | 1 alto · 9 medios | **Alto: 0** (`sha1(..., usedforsecurity=False)` en `comparar.py`, verificado contra `git hash-object`). Medios (B310 `urlopen`): 2 mitigados con guarda de esquema en `verificar_enlaces`; el resto son URLs https construidas internamente → aceptado con motivo |
| vulture (confianza 80) | 0 | limpio |

## Issues creados para revisión (9)

Con las propuestas P-1…P-6 repartidas por app:

- **Harrys-HQ/ShinKu**: [#94 OCR](https://github.com/Harrys-HQ/ShinKu/issues/94) · [#95 PDF](https://github.com/Harrys-HQ/ShinKu/issues/95) · [#96 perfil interoperable](https://github.com/Harrys-HQ/ShinKu/issues/96) · [#97 TTS](https://github.com/Harrys-HQ/ShinKu/issues/97)
- **Kototoro-app/Kototoro**: [#1197 perfil interoperable](https://github.com/Kototoro-app/Kototoro/issues/1197) · [#1198 servidores autoalojados](https://github.com/Kototoro-app/Kototoro/issues/1198)
- **salmanbappi/AniZen**: [#142 perfil interoperable](https://github.com/salmanbappi/AniZen/issues/142) · [#143 TTS](https://github.com/salmanbappi/AniZen/issues/143) · [#144 cast a TV](https://github.com/salmanbappi/AniZen/issues/144)

Los de ShinKu de esta ronda se suman a los seis anteriores (#88–#93).

## Lo que no se midió

Rendimiento, carga, estrés, latencia, CPU, memoria y cobertura instrumentada: exigen ejecutar las apps. No se inventa ningún valor.
