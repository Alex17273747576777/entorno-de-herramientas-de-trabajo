# Informe del ecosistema · 2026-12-20

**Alcance de esta pasada:** metadatos vivos de los repositorios clave vía la API de GitHub,
más el registro de lo que este taller ha aportado a cada proyecto. No se declara nada que no
se haya medido.

## 1 · Metadatos medidos (API, 2026-12-20)

| Repositorio | ★ | Licencia | Último push | Archivado | Issues abiertos | Lenguaje |
|---|---:|---|---|---|---:|---|
| Harrys-HQ/ShinKu | 61 | Apache-2.0 | 2026-12-19 | no | 9 | Kotlin |
| salmanbappi/AniZen | 209 | Apache-2.0 | 2026-12-20 | no | 45 | Kotlin |
| Kototoro-app/Kototoro | 774 | Apache-2.0 | 2026-12-20 | no | 41 | Kotlin |
| miyomiorg/Miyomi | 228 | NOASSERTION | 2026-12-20 | no | 3 | TypeScript |
| PineappleTwilight/hyoukan | 68 | Apache-2.0 | 2026-12-20 | no | 2 | Kotlin |
| NuvioMedia/NuvioMobile | 5.183 | GPL-3.0 | 2026-12-19 | no | 733 | Kotlin |
| ifritraen/kisara | 2 | Apache-2.0 | 2026-10-01 | no | 6 | Kotlin |

Lectura: el linaje Tachiyomi/Mihon (ShinKu, AniZen, Kototoro, kisara, hyoukan…) es Kotlin y
comparte Apache-2.0; Miyomi es un catálogo web en TypeScript con licencia sin declarar
(NOASSERTION); Nuvio es el de mayor escala (5.183 ★ y 733 issues abiertos); kisara lleva
desde el 1 de octubre sin push.

## 2 · Diagrama de arquitectura (descrito desde lo medido)

```
                 TachiyomiSY / Mihon (linaje base, Kotlin, Apache-2.0)
                    │
        ├── ShinKu (Harrys-HQ) ── 9 issues abiertos
        ├── AniZen (salmanbappi) ── 45 issues abiertos
        ├── Kototoro (Kototoro-app) ── 41 issues abiertos
        ├── kisara (ifritraen) ── sin push desde 2026-10-01
        └── hyoukan (PineappleTwilight) ── 2 issues abiertos

        Miyomi (miyomiorg) ── catálogo web (TypeScript), licencia sin declarar
        NuvioMobile (NuvioMedia) ── 5.183 ★ · GPL-3.0 · 733 issues
```

## 3 · Registro de lo aportado por este taller (incidencias)

Trasladadas a sus repositorios originales el 2026-12-20, con su lectura de vuelta:

- **ShinKu**: #81–#86 (6 informes con evidencia medida).
- **AniZen**: #134–#141 (8 informes).
- **Kototoro**: #1173–#1185 (13 informes).
- **kisara**: #4–#7 (4 informes; uno cerrado por duplicado de #2).
- **Miyomi**: #96 (modo claro ilegible) y #97 (4 apps ausentes del catálogo), abiertos y a la espera de su administrador.
- **antigem**: #365 (límite real de Flutter en Termux: glibc vs bionic).

## 4 · Métricas de desempeño disponibles

Las únicas medibles desde aquí son las del taller (no hay forma de ejecutar las apps en este
entorno): 55 herramientas Rust, 261 pruebas únicas en la raíz (572 ejecuciones), más 52 del
proyecto Cargo, con benchmarks documentados (clasificador ~8,9×; validador ~4,9×; recorte ~4,5×;
emojis ~7,9×; comprobante ~1,9×).

## 5 · Recomendaciones personalizadas

- **ShinKu**: es el de menor número de issues abiertos (9) y el más receptivo a nuestros
  informes recién trasladados; priorizar allí el seguimiento de #81–#86 y responder a #68.
- **AniZen** y **Kototoro**: muchos issues abiertos (45 y 41); nuestras aportaciones deben
  enlazarse a los hilos existentes antes de abrir otros (la lección del duplicado de kisara).
- **Miyomi**: su licencia no está declarada; conviene pedir que la aclaren (es un catálogo, no
  código de app) y seguir #96/#97.
- **Nuvio**: escala alta; cualquier propuesta debe ir con evidencia y su plantilla, o se pierde.
- **kisara**: casi sin actividad; antes de proponer, comprobar si el proyecto sigue vivo.
- **Regla para todos**: leer las guías del repo antes de proponer y enlazar a lo ya abierto.

## 6 · Huecos declarados (no se inventan)

- **Sin escáner de vulnerabilidades**: no hay herramienta de ese tipo en este entorno ni clones
  locales de las apps sobre los que correrla.
- **Sin auditoría manual de expertos**: no hay equipo humano aquí; lo que hay es una revisión
  automatizada y documentada.
- **Sin revisiones trimestrales programadas**: no hay calendario en este entorno; pueden
  programarse con la herramienta de automatización de la app si se desea.
- **Sin informe de rendimiento de las apps**: no se pueden ejecutar en este dispositivo.
- El escaneo de linaje real exige clonar los repos (`escanear_linaje` está listo para ello).
