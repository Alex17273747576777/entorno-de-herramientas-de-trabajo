# F · Revisión del piloto del feed bajo el alcance corregido (2026-12-29)

**Piloto revisado:** `taller-informes/lote-c-d-e-f-2026-12-29/`
(`PILOTO.md`, `feed_antigem.xml`, `piloto.db`, `registro_errores.*`, `MATRIZ-COBERTURA-12x9.*`).
**Alcance corregido (doc E):** el piloto **no** era solo para Miyomi ni para
AniZen/ShinKu: debía servir como base de sugerencias de mejora de los feeds de
**ShinKu, AniZen, Yugen y Kototoro**, construido desde **todas** las fuentes del
censo/piloto. Documento hermano: `taller-informes/feed-arquitectura-E-2026-12-29.md`.

## 1 · Re-verificación ejecutada hoy (2026-12-29)

```bash
python3 -c "
import xml.etree.ElementTree as ET, sqlite3
t=ET.parse('taller-informes/lote-c-d-e-f-2026-12-29/feed_antigem.xml')
outs=t.getroot().findall('.//outline'); print(len(outs))
print([(c.get('text'), len(list(c))) for c in outs if c.get('type') is None])
c=sqlite3.connect('taller-informes/lote-c-d-e-f-2026-12-29/piloto.db')
print(c.execute('PRAGMA integrity_check').fetchall(), c.execute('select count(*) from repos').fetchone())
print(c.execute(\"select count(*) from repos where repo in ('cranci1/sora','kodjodevf/mangayomi','kodjodevf/mihon')\").fetchone())"
# → outlines 11471 · cats: miyomi 174, fmhy 4802, megacenso 5532, appteka 959
# → integrity [('ok',)] · repos (11113,) · excluidos_404 (0)
sqlite3 …/piloto.db "select fuentes,count(*) from repos group by fuentes order by 2 desc"
# → solo-megacenso 5352, solo-fmhy 4703, solo-appteka 817, solo-miyomi 5, y
#   solapes (p. ej. fmhy+megacenso+miyomi 20; los cuatro 20). corrida=(1,'2026-12-29',11113,3)
```

Coincide con lo ya verificado en `taller-informes/lotes-C-H-exactos-2026-12-29.md`
(sección Lote F): OPML 2.0 válido, 11.467 hojas (11.471 outlines con las 4
categorías), 11.113 únicos, `integrity_check = ok`.

## 2 · Qué del piloto sirve tal cual (bajo el alcance corregido)

| Pieza | Sirve como | Evidencia |
|---|---|---|
| **Normalización + dedup por repo** (`owner/repo` en minúsculas sin `.git`/`www`) | Primera etapa del pipeline E §5.2 para el tipo D (índices). Reproducible y ya aplicada a 11.113 repos | `PILOTO.md:3,5` |
| **`piloto.db`** (tablas `repos(repo PK, display, fuentes)` + `corrida`) | Registro de corrida auditable: qué entró, de qué fuentes, qué se excluyó (3 por 404) | Esquema y conteos re-verificados hoy (§1); `PILOTO.md:7,9` |
| **Exclusión de erróneos** (`cranci1/sora`, `kodjodevf/mangayomi`, `kodjodevf/mihon`, 404 verificado 2026-12-29) | Higiene de datos: hoy esos 3 repos devuelven 0 filas (§1) | `PILOTO.md:7`; re-check hoy = 0 |
| **`feed_antigem.xml` agrupado por fuente** | Lista OPML de **descubrimiento de repos** por índice (quién viene de dónde) | 4 categorías con conteos hoy (§1); `PILOTO.md:6` |
| **Declaración de pendientes** | Honestidad del artefacto: «Verificaciones pendientes… dispositivo y reproduccion (Kotlin retirado)» | `PILOTO.md:10` — sigue vigente hoy |

## 3 · Qué sobra o no encaja (limitaciones medidas)

1. **El XML es una lista de repos, no un feed de novedades.** Cada hoja es
   `type="github-repo"` con `xmlUrl/htmlUrl=https://github.com/<owner>/<repo>`
   (cabecera del fichero). Ninguna de las 4 apps destino consume ese formato:
   el grep S4 de E sobre ShinKu/AniZen/Kototoro/Yugen solo devuelve falsos
   positivos (`Atomic*`), es decir, **ningún lector OPML/RSS existe hoy en los
   clones**. Como «piloto de feed para mejorar feeds» el artefacto prueba la
   tubería de índices, no la superficie de lectura.
2. **Duplicación entre categorías:** 11.467 hojas frente a 11.113 únicos
   (354 duplicados entre categorías, porque el XML no deduplica entre grupos
   aunque la DB sí). Si el piloto debía ser una lista única, hoy no lo es en XML.
3. **Sin metadatos de novedad:** no hay fechas, títulos de obra, fuentes de
   contenido ni enlaces de lectura; solo `owner/repo`. No permite ranking,
   TTL, ni «sin dato» — las tres piezas centrales de E §5.2–5.4.
4. **Cita colgante en el título:** el XML se titula «(Orden v2.1 reconstruida)» y
   ese fichero no existe (ya documentado en `lotes-C-H…md:51-55`). Debe retirarse
   o escribirse; mientras tanto no es auditable contra ninguna orden.
5. **Cobertura incompleta por diseño declarado:** fuera quedan Wotaku,
   EverythingMoe y AniPirate «hasta tener datos» (`PILOTO.md:8`), que en los
   censos B tienen 0 filas (`censos_resumen.csv`, verificado en E §1.1). Bajo el
   alcance corregido («todas las fuentes») es un hueco explícito, no un cierre.

## 4 · Qué falta por fuente, más allá de Miyomi

| Fuente/tipo (E §5.1) | Estado en el piloto F | Qué falta para cerrar el alcance corregido |
|---|---|---|
| **Miyomi (índice)** | 174 en XML; solo 5 repos son *solo* Miyomi (el resto viene también de otros índices) | Nada como índice; como «feed» no aporta novedades (es catálogo de apps) |
| **FMHY** | 4.802 en XML (4.703 solo-FMHY en DB) | Igual: índice de recursos, no feed de lectura; falta mapear sus entradas a filas tipo A |
| **Mega-censo** | 5.532 en XML (5.352 solo-megacenso) | Es el grueso (48 % de únicos): falta el paso de «repo censado → app con feed» (señales S1–S5 de E) sobre una muestra, no sobre los 5.532 |
| **Appteka** | 959 en XML (817 solo-appteka) | Mismo paso anterior; además filtrado previo no documentado en `PILOTO.md` |
| **Tipo A — extensiones** (`getLatestUpdates`/popular/search) | **Ausente** como feed consumible | Filas con TTL+huella (patrón Kototoro) o limiter (patrón ShinKu); ya existen dentro de cada app, el piloto debe referenciarlas, no recrearlas |
| **Tipo B — tracker/cuenta** | **Ausente** | Recomendaciones desde la cuenta (patrón Kototoro `TrackingAccountApi.kt:806,1003`) y snapshot de actualizaciones; opt-in por cuenta |
| **Tipo C — RSS/Atom usuario** | **Ausente** (0 lectores en los clones) | Parser acotado (cap antes de parsear), caché con edad, puerta de perfil con conteo; rectores: ShinKu #139, AniZen #153, Yugen #80, Kototoro #1304 |
| **Tipo D — índices (este piloto)** | Presente y válido como lista de repos | Añadir proveniencia por fila (fecha de censo, fuente) y deduplicar también el XML, o declarar el XML como vista agrupada no-normalizada |
| **Sin cosecha** (Wotaku/EverythingMoe/AniPirate) | Fuera por declaración | Cosecha real o aceptación expresa del hueco; hoy son 36 celdas `SD` de la matriz D |

## 5 · Piloto v2 mínimo (sin clonar miles de repos)

1. Mantener `piloto.db` como registro de índices (tal cual) y añadir una tabla
   `muestra_feed(app, senales, commit, veredicto)` poblada con la muestra de E §1.3
   (8 apps), no con los 11.113.
2. Generar un **JSON de ítems** (formato propuesto en E §5.5) con las filas de feed
   ya medidas de las 4 apps destino (proveniencia + fecha + tipo), para que el
   «feed híbrido» sea por fin consumible y comparable entre apps.
3. Añadir al OPML las suscripciones RSS/Atom **vacías por defecto** (plantilla
   opt-in) alineadas con los issues #139/#153/#80, sin ningún feed activo.
4. Re-ejecutar la verificación de §1 como puerta: XML parsea, DB íntegra,
   excluidos_404 = 3, conteos por fuente estables o diff explicado.

## 6 · Veredicto

El piloto F **sirve tal cual como registro de índices deduplicado** (11.113 repos,
DB íntegra, 404 excluidos) y **no sirve como feed de novedades para las 4 apps**:
le falta todo lo que E define como feed (tipos A/B/C, metadatos, TTL, ranking,
puerta de perfil). Cerrarlo exige el piloto v2 de §5 más la cosecha o renuncia
expresa de las 3 entidades sin datos. Las verificaciones de dispositivo siguen
pendientes por la retirada de Kotlin (`PILOTO.md:10`), sin cambios hoy.
