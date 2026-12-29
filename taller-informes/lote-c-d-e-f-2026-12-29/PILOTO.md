# Piloto F · corrida 2026-12-29

Fuentes base (autorizadas por el dueno 2026-12-29, ampliadas): Miyomi API viva, FMHY (entradas.jsonl.gz), mega-censo 2026-12-22, Appteka filtrado. Normalizacion: owner/repo en minusculas sin .git/www; deduplicacion por repo normalizado.

- Repos unicos tras dedup: **11113**
- Por fuente (un repo puede estar en varias): appteka=959, fmhy=4802, megacenso=5532, miyomi=174
- Excluidos por 404 verificado (2026-12-29): cranci1/sora, kodjodevf/mangayomi, kodjodevf/mihon — eliminados del piloto por erroneos.
- Superfluos eliminados: snapshot Miyomi sync22 del 22-dic (sustituido por API viva); entidades sin cosecha (Wotaku/EverythingMoe/AniPirate) fuera del piloto hasta tener datos.
- Artefactos: `feed_antigem.xml` (OPML valido, parseado OK), `piloto.db` (SQLite: tabla repos + corrida).
- Verificaciones pendientes de la Orden para el piloto completo: dispositivo y reproduccion de reportes (Kotlin retirado de este entorno).
