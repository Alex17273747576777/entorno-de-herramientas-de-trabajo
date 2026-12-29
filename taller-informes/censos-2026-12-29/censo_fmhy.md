# Censo FMHY · lote B (datos 2026-12-23)

Sin re-cosecha hoy: se reutiliza el censo del 2026-12-23 (`../fmhy-censo-2026-12-23/INFORME.md`, con sus CSV/JSONL en esa carpeta). Verificaciones dispositivo/descargas/reproducción: pendientes.

# Censo completo de FMHY · 2026-12-23

**Repositorio:** `fmhy/edit` clonado en `/data/user/0/ai.antialp/files/home/projects/fmhy-edit` · **195 ficheros `.md`** de documentación recorridos (incluido `.vitepress/notes`: sus notas son contenido enlazado desde el wiki).

## Lo medido

| Dato | Valor |
|---|---:|
| Enlaces extraídos | **31128** |
| URLs únicas | 28122 |
| Dominios únicos | 16421 |
| Enlaces internos de FMHY | 2801 |
| Enlaces externos | 28327 |

## Dominios más citados

| Dominio | Enlaces |
|---|---:|
| github.com | 5648 |
| reddit.com | 1198 |
| fmhy.net | 940 |
| discord.gg | 905 |
| discord.com | 641 |
| t.me | 498 |
| rentry.co | 276 |
| play.google.com | 176 |
| i.imgur.com | 157 |
| i.ibb.co | 140 |
| x.com | 140 |
| gitlab.com | 132 |
| apps.apple.com | 130 |
| greasyfork.org | 129 |
| redd.it | 105 |
| cse.google.com | 100 |
| docs.google.com | 89 |
| youtube.com | 79 |
| codeberg.org | 73 |
| addons.mozilla.org | 68 |

## Cruce con el catálogo de Miyomi

- Apps en el catálogo: **186** (171 con repositorio de GitHub).
- Repositorios del catálogo que FMHY enlaza: **40**.
- Repositorios de GitHub que FMHY enlaza y el catálogo no tiene: **4773**. Los veinte más citados:

  - `fmhy/edit` (140 veces)
  - `fmhy/fmhyedit` (49 veces)
  - `fmhy/fmhy` (11 veces)
  - `superlincoln953/free-official-youtube-content` (6 veces)
  - `nagi-ovo/voyager` (5 veces)
  - `unslothai/notebooks` (5 veces)
  - `unslothai/unsloth` (5 veces)
  - `thevolecitor/beatboss` (5 veces)
  - `grayjay-sources/grayjay-sources.github.io` (5 veces)
  - `viren070/aiostreams` (5 veces)
  - `fmhy/fmhy-safeguard` (4 veces)
  - `get-iplayer/get_iplayer` (4 veces)
  - `samidyfr/virgil` (4 veces)
  - `qarmin/czkawka` (4 veces)
  - `snozxyx/tatakai` (4 veces)
  - `julmik647/sweet-tv-no-login` (4 veces)
  - `tichau/fileconverter` (3 veces)
  - `fmhy/fmhyfilterlist` (3 veces)
  - `chatboxai/chatbox` (3 veces)
  - `saddam213/amuseai` (3 veces)

## Cómo se reproduce

```bash
git clone --depth 1 https://github.com/fmhy/edit ~/projects/fmhy-edit
python3 taller-herramientas/censo-fmhy.py ~/projects/fmhy-edit apps.json taller-informes/fmhy-censo
```

## Huecos declarados

- No se ha comprobado si cada enlace destino sigue vivo (sería otra pasada de red).
- El cruce con el catálogo es por repositorio de GitHub o por dominio; una app sin repo ni dominio propio puede quedar fuera.
- La lista de «fuera del catálogo» no dice que sean apps buenas: dice que FMHY las enlaza y Miyomi no las lista.
