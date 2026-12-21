# Material para la publicación de La Bandita · 2026-12-21

**Qué es:** la verificación del estado del proyecto y el material reunido hoy de las fuentes del ecosistema (Miyomi, Appteka Store, Orion Store y FMHY), listo para escribir la publicación. **No es todavía la publicación**: es su suelo, con cada dato y su enlace.
**Regla:** cada cifra lleva su fuente y su fecha; lo que no se pudo leer se declara.

---

## 1 · Verificación de pendientes (medida hoy)

| Frente | Estado real |
|---|---|
| Taller `entorno-de-herramientas-de-trabajo` | `main` = `origin/main` (`646f37c`); suite completa **50 suites · 621 ejecuciones · 0 fallos** |
| Pieza **14** | **COMPLETA**: pública 50.648 · privada 50.723 · Meta 47.341, las tres VERDE; fusionada a `main` de `guia-bandita` (`34d1d0d`) |
| Pieza **06** y su privada | **PENDIENTES**: 27.784 y 19.791 caracteres (mínimo 50.000). Las lleva la conversación original sobre el mismo clon |
| Issues nuevos (#88–#97, #1197–#1198, #142–#144) | 16 abiertos, **sin respuesta todavía** de los mantenedores |
| Issues trasladados ayer | ShinKu: 6 completados · Kototoro: 2 abiertos, 2 completados, 7 no planificados, 2 duplicados · AniZen: 8 abiertos · kisara: 3 abiertos, 1 no planificado |
| Automatización trimestral | `aut_295d6060a001wZ6302L8l2LVOt` activa; próxima 2027-01-01 |
| `la-bandita-archivo` | Repo remoto perdido (404); **contenido editorial preservado** (427 piezas .md, respaldo de 14,9 MB con sha256 verificado); las fichas `guia-maestra/datos/apps` no se encontraron |

**Conclusión honesta:** no está todo cerrado. Lo que depende de este entorno está cerrado y en verde; siguen abiertos la 06 (otra sesión), las respuestas de terceros y el archivo perdido. Se puede preparar la publicación, pero no presentarla como acabada.

---

## 2 · Fuentes sincronizadas hoy

### Miyomi (`miyomi.app`)
- API pública: **185 apps · 67 extensiones · 38 guías · 15 FAQ · 1 tema · 0 avisos · 10 colaboradores · 6 grupos · 21 entradas de blog** (la última, del 19-dic).
- Canales: sitio y blog legibles; Telegram público y YouTube RSS legibles; **X, Facebook y Discord no legibles** (login o contenido privado).
- Material: fichas de apps del linaje (ShinKu, AniZen, Kototoro, Neiro, Mihon, Usagi…) con `repoUrl`, `forkOf`, `platforms`, `tags` y `compatibleWith`.

### Appteka Store
- API viva: `https://appteka.store/api/proxy/list` (GET, 96 entradas por página; la consulta con `open_source=1` declaró **351.919** en `total`).
- No se hizo el censo completo (unas 381 páginas): es una operación larga y no hace falta para esta ronda. La herramienta existe (`01-censar-catalogo-appteka.py`) y el censo histórico está en el repo remoto: `censo-2026-11-08.json.gz` y `censo-2026-11-17.json.gz`, con `07-diff-de-censos.py`.
- Ejemplo de entrada: categoría multilingüe («Education»), campos `package`, `author`, `downloads`, `rating`, `origin`.

### Orion Store (`orion-catalogo-audit`)
- Repo activo (último push 2026-11-30), con `datos/`, `herramientas/`, `pruebas/`, `informe/`.
- Sus datos ya **cruzan Appteka y FMHY**: `appteka-open-source.json`, `fmhy-cruce.json`, `fmhy-repos.json`, `bandita-registro.json`, `cruce.json`, `envios-historial.json`.
- Informe: `informe/INFORME-ORION.md`.

### FMHY (`fmhy/edit`)
- Repo muy activo hoy (13.378★, push del 21-dic). Documentos relevantes: `mobile.md`, `reading.md`, `storage.md`.
- Muestra de `mobile.md`: directorio de APKs con advertencia de nombres falsos, consejo de instalar un bloqueador y verificar al subidor; con enlaces directos (Mobilism, 4PDA, RockMods…).

---

## 3 · Qué se puede y qué no se puede escribir con este material

**Se puede** (todo con fuente y enlace): qué es una tienda frente a un repositorio de extensiones; cómo comprobar una app antes de instalarla; la diferencia entre contenido declarado y contenido verificado; guías de lectura; seguridad y privacidad; el taller propio y sus medidas.

**No se puede**: reproducir entero el texto de FMHY o de Miyomi (se resume y se enlaza); contar noticias de X, Facebook o Discord que no se pueden leer; ver los vídeos explicativos (solo enlazarlos si su fuente los da); presentar un censo de Appteka que no se ejecutó.

---

## 4 · Plan de la publicación (borrador por rondas)

| Ronda | Contenido | Fuente |
|---|---|---|
| 1 | Cómo se elige una app: tienda, repositorio, firma y permisos | FMHY `mobile.md`, Miyomi apps, Appteka |
| 2 | Tiendas y catálogos: qué declara cada uno | Miyomi (185), Appteka (API), Orion |
| 3 | Lectura: manga, novela y formatos | FMHY `reading.md`, Miyomi |
| 4 | Seguridad y privacidad al instalar | FMHY `mobile.md`, nuestro `secretos`/`vulnerabilidades` |
| 5 | El taller: herramientas propias y cómo se miden | este repo |

Cada ronda: reunir fuente → escribir sección → validar con el molde → anotar lo no medido. Sin relleno.

---

## 5 · Plan de herramientas (mejoras y nuevas)

**Mejoras de las existentes**
- `plugins`: integración de `salud` en el gate; límites en servidor documentados (hecho).
- `validar_publicacion`: casos de borde ya cubiertos; siguiente: mensaje por sección cuando una fuente no declara rating.
- `metricas`: separar bibliotecas y subproyectos (hecho) y añadir el desglose de ejecuciones.

**Nuevas (de los issues abiertos)**
- P0: perfil de contenido (tags + reglas + JSON) · filtros honestos con «sin dato» · modos seguros.
- P1: recomendación explicable · OCR · PDF · TTS.
- P2: cues de audio · servidores autoalojados · AMOLE y barra flotante.

**Hitos y responsables**
- No hay equipo humano en este entorno ni calendario real: los hitos son *por ronda entregada*, no fechas fingidas. Responsable de cada módulo en este entorno: yo; en sus repos, Harrys (ShinKu), salmanbappi (AniZen) y skepsun (Kototoro).
- Documentación: `taller-rust/PLUGINS.md`, `taller-rust/README.md`, las especificaciones del feed y del audio y los relevos de piezas.

**Pruebas en varios dispositivos y versiones de Android:** no disponibles aquí. Se declaran; no se simulan.

---

## 6 · Lo que no se pudo hacer en esta ronda

- Ejecutar la app en dispositivos ni medir batería o memoria reales.
- Censo completo de Appteka (se hizo una sola consulta).
- Leer X, Facebook o Discord de Miyomi.
- Ver los vídeos explicativos: solo se pueden enlazar.
- Terminar la 06: la lleva la otra conversación.

## 7 · Enlaces usados

- Miyomi: `https://miyomi.app` · API `https://miyomi.app/api/apps` (y `extensions`, `guides`, `faqs`, `blog`).
- Appteka: `https://appteka.store/api/proxy/list`.
- Orion: `https://github.com/Alex17273747576777/orion-catalogo-audit`.
- FMHY: `https://github.com/fmhy/edit` (docs `mobile.md`, `reading.md`, `storage.md`).
- Guía de La Bandita: `~/projects/guia-bandita` (rama `fork/14-brujula` fusionada a `main`).
