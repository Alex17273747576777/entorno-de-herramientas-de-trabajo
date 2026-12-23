#!/usr/bin/env python3
"""censo-fmhy.py · censo completo de los enlaces de FMHY (repo fmhy/edit, docs/**/*.md).

Qué hace : recorre TODO el repositorio de documentación de FMHY y extrae cada enlace con su
           fichero, línea, sección y dominio; deduplica por URL; resume por fichero y dominio;
           y cruza los enlaces con el catálogo de apps de Miyomi (por repositorio de GitHub o
           por dominio).
Qué no hace: no descarga el destino de los enlaces (no verifica que estén vivos) y no
           interpreta si un recurso es bueno: clasifica y cuenta.
Salida : entradas.jsonl · resumen.json · INFORME.md en la carpeta indicada.
Uso    : censo-fmhy.py REPO_FMHY CATALOGO_APPS_JSON CARPETA_SALIDA
"""
import collections
import datetime
import json
import pathlib
import re
import sys

ENLACE = re.compile(r'(?<!!)\[([^\]]*)\]\((https?://[^)\s]+)\)')
URL_SUELTA = re.compile(r'(?<!\]\()(?<!href=")(https?://[^\s)<>"\]]+)')
INTERNOS = ('fmhy.net', 'raw.githubusercontent.com/fmhy', 'github.com/fmhy',
            'reddit.com/r/FREEMEDIAHECKYEAH', 't.me/fmhy', 'discord.gg')


def dominio(url: str) -> str:
    m = re.match(r'https?://([^/]+)', url)
    return (m.group(1) if m else '?').lower().removeprefix('www.')


def repo_github(url: str) -> str | None:
    m = re.match(r'https?://github\.com/([^/]+)/([^/#?]+)', url)
    if not m:
        return None
    return f'{m.group(1)}/{m.group(2).removesuffix(".git")}'.lower()


def main(repo: str, catalogo: str, salida: str) -> int:
    raiz = pathlib.Path(repo)
    docs = sorted((raiz / 'docs').rglob('*.md'))
    entradas = []
    for f in docs:
        # se incluye .vitepress: sus notas son contenido enlazado desde el wiki
        seccion = ''
        en_codigo = False
        for n, linea in enumerate(f.read_text(encoding='utf-8', errors='replace').splitlines(), 1):
            if linea.strip().startswith('```'):
                en_codigo = not en_codigo
                continue
            if en_codigo:
                continue
            if linea.lstrip().startswith('#'):
                seccion = linea.lstrip('#').strip()
                continue
            pares = [(m.group(1), m.group(2)) for m in ENLACE.finditer(linea)]
            cubiertas = {u for _, u in pares}
            pares += [('', u) for u in URL_SUELTA.findall(linea) if u not in cubiertas]
            for texto, url in pares:
                url = url.rstrip('.,;:')
                entradas.append({
                    'fichero': str(f.relative_to(raiz)),
                    'linea': n,
                    'seccion': seccion,
                    'texto': texto.strip()[:120],
                    'url': url,
                    'dominio': dominio(url),
                })
    por_url = collections.OrderedDict()
    for e in entradas:
        d = por_url.setdefault(e['url'], {'url': e['url'], 'dominio': e['dominio'], 'texto': e['texto'],
                                          'veces': 0, 'secciones': [], 'ficheros': []})
        d['veces'] += 1
        if e['seccion'] and e['seccion'] not in d['secciones']:
            d['secciones'].append(e['seccion'])
        if e['fichero'] not in d['ficheros']:
            d['ficheros'].append(e['fichero'])
    dominios = collections.Counter(e['dominio'] for e in entradas)
    def es_interno(u):
        return any(x in u for x in INTERNOS)
    internos = [e for e in entradas if es_interno(e['url'])]
    externos = [e for e in entradas if not es_interno(e['url'])]

    apps = json.loads(pathlib.Path(catalogo).read_text(encoding='utf-8'))
    apps = apps.get('data') if isinstance(apps, dict) else apps
    repos_catalogo = {r for a in apps if (r := repo_github(a.get('repoUrl') or ''))}
    dominios_catalogo = {dominio(a.get('repoUrl') or '') for a in apps if a.get('repoUrl')}
    repos_fmhy = collections.Counter(r for e in entradas if (r := repo_github(e['url'])))
    catalogo_en_fmhy = sorted(r for r in repos_catalogo if r in repos_fmhy)
    fmhy_fuera = [(r, n) for r, n in repos_fmhy.most_common() if r not in repos_catalogo]
    apps_por_dominio = sorted({a['name'] for a in apps if dominio(a.get('repoUrl') or '') in dominios})

    resumen = {
        'fecha': datetime.date.today().isoformat(),
        'repo': str(raiz),
        'ficheros_md': len(docs),
        'enlaces_totales': len(entradas),
        'urls_unicas': len(por_url),
        'dominios_unicos': len(dominios),
        'internos': len(internos),
        'externos': len(externos),
        'top_dominios': dominios.most_common(20),
        'top_urls': [(u['url'], u['veces']) for u in sorted(por_url.values(), key=lambda x: -x['veces'])[:15]],
        'catalogo_apps': len(apps),
        'catalogo_con_repo': len(repos_catalogo),
        'catalogo_repos_en_fmhy': len(catalogo_en_fmhy),
        'fmhy_repos_fuera_del_catalogo': len(fmhy_fuera),
        'fmhy_repos_fuera_top': fmhy_fuera[:20],
        'apps_por_dominio_mencionado': len(apps_por_dominio),
    }
    destino = pathlib.Path(salida)
    destino.mkdir(parents=True, exist_ok=True)
    with open(destino / 'entradas.jsonl', 'w', encoding='utf-8') as f:
        for e in entradas:
            f.write(json.dumps(e, ensure_ascii=False) + '\n')
    (destino / 'resumen.json').write_text(json.dumps(resumen, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')

    L = [
        '# Censo completo de FMHY · ' + resumen['fecha'],
        '',
        f"**Repositorio:** `fmhy/edit` clonado en `{repo}` · **{len(docs)} ficheros `.md`** de documentación recorridos (excluido `.vitepress`).",
        '',
        '## Lo medido',
        '',
        '| Dato | Valor |',
        '|---|---:|',
        f"| Enlaces extraídos | **{len(entradas)}** |",
        f"| URLs únicas | {len(por_url)} |",
        f"| Dominios únicos | {len(dominios)} |",
        f"| Enlaces internos de FMHY | {len(internos)} |",
        f"| Enlaces externos | {len(externos)} |",
        '',
        '## Dominios más citados',
        '',
        '| Dominio | Enlaces |',
        '|---|---:|',
    ]
    L += [f'| {d} | {n} |' for d, n in dominios.most_common(20)]
    L += [
        '',
        '## Cruce con el catálogo de Miyomi',
        '',
        f'- Apps en el catálogo: **{len(apps)}** ({len(repos_catalogo)} con repositorio de GitHub).',
        f'- Repositorios del catálogo que FMHY enlaza: **{len(catalogo_en_fmhy)}**.',
        f'- Repositorios de GitHub que FMHY enlaza y el catálogo no tiene: **{len(fmhy_fuera)}**. Los veinte más citados:',
        '',
    ]
    L += [f'  - `{r}` ({n} veces)' for r, n in fmhy_fuera[:20]]
    L += [
        '',
        '## Cómo se reproduce',
        '',
        '```bash',
        'git clone --depth 1 https://github.com/fmhy/edit ~/projects/fmhy-edit',
        'python3 taller-herramientas/censo-fmhy.py ~/projects/fmhy-edit apps.json taller-informes/fmhy-censo',
        '```',
        '',
        '## Huecos declarados',
        '',
        '- No se ha comprobado si cada enlace destino sigue vivo (sería otra pasada de red).',
        '- El cruce con el catálogo es por repositorio de GitHub o por dominio; una app sin repo ni dominio propio puede quedar fuera.',
        '- La lista de «fuera del catálogo» no dice que sean apps buenas: dice que FMHY las enlaza y Miyomi no las lista.',
    ]
    (destino / 'INFORME.md').write_text('\n'.join(L) + '\n', encoding='utf-8')
    print(f"  enlaces {len(entradas)} · únicos {len(por_url)} · dominios {len(dominios)} · internos {len(internos)} · externos {len(externos)}")
    print(f"  catálogo: {len(apps)} apps · repos en FMHY: {len(catalogo_en_fmhy)} · repos de FMHY fuera del catálogo: {len(fmhy_fuera)}")
    print(f"  escrito en {destino}")
    return 0


if __name__ == '__main__':
    if len(sys.argv) != 4:
        print(__doc__)
        raise SystemExit(2)
    raise SystemExit(main(*sys.argv[1:]))
