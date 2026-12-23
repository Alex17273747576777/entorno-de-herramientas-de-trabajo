# Censo completo de FMHY · 2026-12-23

**Repositorio:** `fmhy/edit` clonado en `/data/user/0/ai.antialp/files/home/projects/fmhy-edit` · **195 ficheros `.md`** de documentación recorridos (excluido `.vitepress`).

## Lo medido

| Dato | Valor |
|---|---:|
| Enlaces extraídos | **31058** |
| URLs únicas | 28079 |
| Dominios únicos | 16415 |
| Enlaces internos de FMHY | 2792 |
| Enlaces externos | 28266 |

## Dominios más citados

| Dominio | Enlaces |
|---|---:|
| github.com | 5636 |
| reddit.com | 1197 |
| fmhy.net | 934 |
| discord.gg | 904 |
| discord.com | 641 |
| t.me | 498 |
| rentry.co | 275 |
| play.google.com | 176 |
| i.imgur.com | 154 |
| x.com | 140 |
| i.ibb.co | 136 |
| gitlab.com | 131 |
| apps.apple.com | 130 |
| greasyfork.org | 129 |
| redd.it | 105 |
| cse.google.com | 100 |
| docs.google.com | 89 |
| youtube.com | 79 |
| codeberg.org | 73 |
| addons.mozilla.org | 60 |

## Cruce con el catálogo de Miyomi

- Apps en el catálogo: **186** (171 con repositorio de GitHub).
- Repositorios del catálogo que FMHY enlaza: **40**.
- Repositorios de GitHub que FMHY enlaza y el catálogo no tiene: **4770**. Los veinte más citados:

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
  - `get-iplayer/get_iplayer` (4 veces)
  - `samidyfr/virgil` (4 veces)
  - `qarmin/czkawka` (4 veces)
  - `snozxyx/tatakai` (4 veces)
  - `julmik647/sweet-tv-no-login` (4 veces)
  - `chatboxai/chatbox` (3 veces)
  - `saddam213/amuseai` (3 veces)
  - `tldraw/tldraw` (3 veces)
  - `podverse/podverse` (3 veces)
  - `spicetify/cli` (3 veces)

## Cómo se reproduce

```bash
git clone --depth 1 https://github.com/fmhy/edit ~/projects/fmhy-edit
python3 taller-herramientas/censo-fmhy.py ~/projects/fmhy-edit apps.json taller-informes/fmhy-censo
```

## Huecos declarados

- No se ha comprobado si cada enlace destino sigue vivo (sería otra pasada de red).
- El cruce con el catálogo es por repositorio de GitHub o por dominio; una app sin repo ni dominio propio puede quedar fuera.
- La lista de «fuera del catálogo» no dice que sean apps buenas: dice que FMHY las enlaza y Miyomi no las lista.
