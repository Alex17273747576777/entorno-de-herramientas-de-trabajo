#!/usr/bin/env python3
"""Auditoría de solo lectura de issues creados por una cuenta GitHub y sus comentarios.

Solo realiza peticiones de lectura vía `gh api` (REST GET y GraphQL queries).
Jamás publica, edita ni borra issues o comentarios.

Motivo de Python 3 (desviación justificada de la Norma 1 de 2026-12-31):
- Reproduce y corrige el lenguaje del intento previo (fragmento `python3` en el
  export del 2026-12-31), según lo solicitado en la tarea.
- El cuello de botella es estrictamente I/O de red (llamadas `gh api`), no CPU.
- Usa únicamente la biblioteca estándar de Python 3 (cero dependencias externas,
  cumpliendo la Norma 2).
"""

from __future__ import annotations

import argparse
import collections
import datetime as dt
import json
import re
import statistics
import subprocess
import sys
import urllib.parse
from pathlib import Path
from typing import Any

# Regex heurísticos para clasificación de patrones en comentarios (insensibles a mayúsculas).
PATTERN_REGEXES: dict[str, re.Pattern[str]] = {
    "duplicado": re.compile(r"\b(duplicate|dup(?:licado)?|already\s+(?:reported|exists?|open|requested|implemented|tracked|supported|fixed|done))\b", re.I),
    "fuera_de_ambito": re.compile(r"\b(out\s+of\s+scope|wrong\s+(?:repo(?:sitory)?|scope|place|app)|not\s+(?:supported|planned|relevant|applicable)|video[- ]only|manga[- ]only|won'?t\s*fix|wontfix)\b", re.I),
    "ai_o_exceso_volumen": re.compile(r"\b(ai[- ]?(?:generated|slop|written|assisted)|llm|chatgpt|claude|gemini|wall\s+of\s+text|too\s+(?:long|many\s+issues)|mass[- ]?(?:opening|filing|spam)|bulk|spam|flood|backlog|overwhelm|stop\s+opening|one\s+issue\s+per|please\s+read\s+the\s+code|didn'?t\s+verify)\b", re.I),
    "falta_info_o_repro": re.compile(r"\b(repro(?:duce|duction|steps)?|logs?|crash|version|device|android|screenshot|video|steps\s+to|more\s+info|needs[- ]info|template|fill\s+out|cannot\s+reproduce|can'?t\s+reproduce)\b", re.I),
    "pr_o_fix_o_release": re.compile(r"\b(fixed\s+in|resolved\s+(?:in|by)|implemented\s+in|merged|commit|pull\s+request|\bpr\s+#\d+|released\s+in|next\s+release|closed\s+(?:as|by|in))\b", re.I),
    "pide_pr_o_contribucion": re.compile(r"\b(pr\s+(?:is\s+)?welcome|feel\s+free\s+to\s+(?:open|submit|send)|contributions?\s+welcome|open\s+a\s+pr|submit\s+a\s+pr|patches?\s+welcome)\b", re.I),
    "licencia_o_legal": re.compile(r"\b(licen[cs]e|dmca|copyright|legal|permission|tos|terms\s+of\s+service|pirac|takedown|451|gpl|mit|apache)\b", re.I),
    "autocorreccion_autor": re.compile(r"\b(superseded|correction|corrected|my\s+mistake|sorry|apologi[sz]|re-?scop|clarif(?:y|ication)|update:|edit:|closing\s+(?:this\s+)?as|wrong[- ]scope|duplicate\s+of\s+my)\b", re.I),
    "agradecimiento_cortesia": re.compile(r"\b(thanks?|thank\s+you|appreciate|grateful|gracias|obrigado|merci)\b", re.I),
    "referencia_issue_pr": re.compile(r"(?:#\d+|github\.com/[\w.\-]+/[\w.\-]+/(?:issues|pull)/\d+)"),
    "codigo_o_ruta_local": re.compile(r"(?:taller-informes|taller-trabajo|\.antigem|/data/user/0|TMPDIR|BORRADOR)"),
    "bot_triage": re.compile(r"\b(stale|automatically\s+(?:closed|marked|labeled)|this\s+issue\s+has\s+been\s+automatically|github[- ]actions|issue\s+will\s+be\s+closed|lack\s+of\s+activity|welcome\s+to)\b", re.I),
}

GQL_VIEWER_ISSUES_WITH_REPO = """query($after: String) {
  viewer {
    issues(first: 100, after: $after, filterBy: {createdBy: "__AUTHOR__"}, orderBy: {field: CREATED_AT, direction: ASC}) {
      totalCount
      pageInfo { hasNextPage endCursor }
      nodes {
        id
        number
        title
        state
        stateReason
        createdAt
        updatedAt
        closedAt
        url
        repository { nameWithOwner isPrivate isArchived }
        comments(first: 100) {
          totalCount
          pageInfo { hasNextPage endCursor }
          nodes {
            id
            url
            author { login __typename }
            authorAssociation
            createdAt
            updatedAt
            body
          }
        }
      }
    }
  }
}"""

GQL_VIEWER_ISSUES_NO_REPO = """query($after: String) {
  viewer {
    issues(first: 100, after: $after, filterBy: {createdBy: "__AUTHOR__"}, orderBy: {field: CREATED_AT, direction: ASC}) {
      totalCount
      pageInfo { hasNextPage endCursor }
      nodes {
        id
        number
        title
        state
        stateReason
        createdAt
        updatedAt
        closedAt
        url
        comments { totalCount }
      }
    }
  }
}"""

GQL_MORE_COMMENTS = """query($owner: String!, $repo: String!, $number: Int!, $after: String) {
  repository(owner: $owner, name: $repo) {
    issue(number: $number) {
      comments(first: 100, after: $after) {
        pageInfo { hasNextPage endCursor }
        nodes {
          id
          url
          author { login __typename }
          authorAssociation
          createdAt
          updatedAt
          body
        }
      }
    }
  }
}"""


def parse_iso(ts: str | None) -> dt.datetime | None:
    if not ts:
        return None
    return dt.datetime.fromisoformat(ts.replace("Z", "+00:00"))


def gh_api_json(endpoint: str, timeout: int = 60) -> tuple[int, Any, str]:
    """Ejecuta `gh api` (solo GET) y devuelve (rc, json_or_None, stderr)."""
    if endpoint.startswith("-"):
        raise ValueError(f"Endpoint inseguro o con flag no permitido: {endpoint}")
    cmd = ["gh", "api", endpoint]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    if r.returncode != 0:
        return r.returncode, None, (r.stderr or r.stdout).strip()
    try:
        return 0, json.loads(r.stdout), ""
    except json.JSONDecodeError as exc:
        return 1, None, f"JSON inválido: {exc}"


def gh_api_status(endpoint: str, timeout: int = 30) -> tuple[int, str, str]:
    """Ejecuta `gh api -i` (solo GET) y devuelve (rc, http_status_line, err)."""
    if endpoint.startswith("-"):
        raise ValueError(f"Endpoint inseguro: {endpoint}")
    cmd = ["gh", "api", "-i", endpoint]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    status_line = r.stdout.splitlines()[0].strip() if r.stdout else ""
    return r.returncode, status_line, (r.stderr or "").strip()


def gh_graphql(query: str, variables: dict[str, Any] | None = None, timeout: int = 90) -> dict[str, Any]:
    """Ejecuta una consulta GraphQL de solo lectura vía `gh api graphql`."""
    stripped = query.lstrip()
    if stripped.startswith("mutation") or re.match(r"^\s*mutation\b", stripped):
        raise ValueError("Mutaciones GraphQL prohibidas en modo solo lectura.")
    cmd = ["gh", "api", "graphql", "-f", f"query={query}"]
    if variables:
        for k, v in variables.items():
            if v is None:
                continue
            if isinstance(v, int):
                cmd += ["-F", f"{k}={v}"]
            else:
                cmd += ["-f", f"{k}={v}"]
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    if r.returncode != 0 and not r.stdout.strip():
        raise RuntimeError(f"gh api graphql falló ({r.returncode}): {r.stderr.strip()}")
    return json.loads(r.stdout)


def confirm_owner() -> dict[str, Any]:
    rc, data, err = gh_api_json("user")
    if rc != 0 or not isinstance(data, dict) or "login" not in data:
        raise RuntimeError(f"No se pudo confirmar la cuenta GitHub con `gh api user`: {err}")
    return data


def repo_from_url(url: str) -> str:
    """Extrae `owner/repo` de `html_url` o `repository_url`."""
    if "/repos/" in url:
        return url.split("/repos/", 1)[1].split("/issues", 1)[0].strip("/")
    m = re.match(r"^https?://github\.com/([^/]+/[^/]+)/issues/\d+", url)
    if m:
        return m.group(1)
    return ""


def normalize_rest_issue(it: dict[str, Any]) -> dict[str, Any]:
    repo = repo_from_url(it.get("repository_url") or it.get("html_url") or "")
    return {
        "id": it.get("node_id") or str(it.get("id")),
        "rest_id": it.get("id"),
        "repo": repo,
        "number": it.get("number"),
        "title": it.get("title") or "",
        "state": (it.get("state") or "").lower(),
        "state_reason": (it.get("state_reason") or None),
        "created_at": it.get("created_at"),
        "updated_at": it.get("updated_at"),
        "closed_at": it.get("closed_at"),
        "html_url": it.get("html_url") or "",
        "comments_count": int(it.get("comments") or 0),
        "source": "rest_search",
    }


def normalize_rest_comment(c: dict[str, Any], repo: str, issue_number: int) -> dict[str, Any]:
    user = c.get("user") or {}
    login = user.get("login") or "ghost"
    user_type = user.get("type") or ""
    return {
        "id": c.get("node_id") or str(c.get("id")),
        "repo": repo,
        "issue_number": issue_number,
        "author_login": login,
        "author_type": user_type,
        "is_bot": user_type.lower() == "bot" or login.lower().endswith("[bot]"),
        "author_association": c.get("author_association") or "NONE",
        "created_at": c.get("created_at"),
        "updated_at": c.get("updated_at"),
        "html_url": c.get("html_url") or "",
        "body": c.get("body") or "",
    }


def normalize_gql_comment(c: dict[str, Any], repo: str, issue_number: int) -> dict[str, Any]:
    author = c.get("author") or {}
    login = author.get("login") or "ghost"
    typename = author.get("__typename") or ""
    return {
        "id": c.get("id"),
        "repo": repo,
        "issue_number": issue_number,
        "author_login": login,
        "author_type": typename,
        "is_bot": typename.lower() == "bot" or login.lower().endswith("[bot]"),
        "author_association": c.get("authorAssociation") or "NONE",
        "created_at": c.get("createdAt"),
        "updated_at": c.get("updatedAt"),
        "html_url": c.get("url") or "",
        "body": c.get("body") or "",
    }


def search_issues_rest(
    author: str,
    state: str = "all",
    per_page: int = 100,
    sort: str = "created",
    order: str = "asc",
    fetcher=gh_api_json,
) -> dict[str, Any]:
    """Pagina `search/issues` SIN cortar prematuramente cuando `len(batch) < per_page`
    si `page * per_page < total_count`. Deduplica por `html_url` / `id`.
    """
    q_parts = [f"author:{author}", "type:issue"]
    if state in ("open", "closed"):
        q_parts.append(f"is:{state}")
    q = "+".join(urllib.parse.quote(p, safe=":") for p in q_parts)

    items_by_url: dict[str, dict[str, Any]] = {}
    pages_meta: list[dict[str, Any]] = []
    total_count = 0
    duplicates = 0
    truncated_1000 = False

    max_pages = max(1, (1000 + per_page - 1) // per_page)
    for pg in range(1, max_pages + 1):
        endpoint = f"search/issues?q={q}&sort={sort}&order={order}&per_page={per_page}&page={pg}"
        rc, data, err = fetcher(endpoint)
        if rc != 0 or not isinstance(data, dict):
            raise RuntimeError(f"Error en search/issues página {pg}: {err}")
        batch = data.get("items") or []
        total_count = int(data.get("total_count") or 0)
        incomplete = bool(data.get("incomplete_results"))
        pages_meta.append({
            "page": pg,
            "returned": len(batch),
            "total_count": total_count,
            "incomplete_results": incomplete,
        })
        for raw in batch:
            norm = normalize_rest_issue(raw)
            key = norm["html_url"] or f"{norm['repo']}#{norm['number']}"
            if key in items_by_url:
                duplicates += 1
            else:
                items_by_url[key] = norm
        if not batch or pg * per_page >= total_count:
            break
    else:
        if total_count > 1000:
            truncated_1000 = True

    return {
        "query": " ".join(q_parts),
        "total_count": total_count,
        "returned_raw": sum(p["returned"] for p in pages_meta),
        "unique_count": len(items_by_url),
        "duplicates": duplicates,
        "truncated_1000": truncated_1000,
        "pages": pages_meta,
        "items": list(items_by_url.values()),
    }


def fetch_comments_rest(repo: str, number: int, per_page: int = 100, fetcher=gh_api_json) -> list[dict[str, Any]]:
    """Obtiene todos los comentarios de un issue vía REST (`created_at`)."""
    out: list[dict[str, Any]] = []
    seen: set[str] = set()
    pg = 1
    while True:
        rc, data, err = fetcher(f"repos/{repo}/issues/{number}/comments?per_page={per_page}&page={pg}")
        if rc != 0 or not isinstance(data, list):
            raise RuntimeError(f"Error REST comments {repo}#{number} p{pg}: {err}")
        for raw in data:
            c = normalize_rest_comment(raw, repo, number)
            if c["id"] not in seen:
                seen.add(c["id"])
                out.append(c)
        if len(data) < per_page:
            break
        pg += 1
    return out


def fetch_viewer_issues_and_comments_gql(author: str) -> dict[str, Any]:
    """Obtiene todos los issues creados por `viewer` vía GraphQL, incluyendo
    aquellos en repos con `FORBIDDEN` (p. ej. HTTP 451) y `has_issues=false` (HTTP 410).
    """
    q_repo = GQL_VIEWER_ISSUES_WITH_REPO.replace("__AUTHOR__", author)
    q_norepo = GQL_VIEWER_ISSUES_NO_REPO.replace("__AUTHOR__", author)

    issues_by_url: dict[str, dict[str, Any]] = {}
    comments_by_url: dict[str, list[dict[str, Any]]] = {}
    forbidden_urls: list[str] = []
    forbidden_errors: list[dict[str, Any]] = []
    total_count = 0
    pages_meta: list[dict[str, Any]] = []

    after: str | None = None
    pg = 0
    while True:
        pg += 1
        resp = gh_graphql(q_repo, {"after": after})
        errs = resp.get("errors") or []
        iss_conn = resp["data"]["viewer"]["issues"]
        total_count = int(iss_conn["totalCount"])
        nodes = iss_conn["nodes"]
        page_info = iss_conn["pageInfo"]

        null_indices = [i for i, n in enumerate(nodes) if n is None]
        pages_meta.append({
            "page": pg,
            "nodes": len(nodes),
            "null_nodes": len(null_indices),
            "errors": len(errs),
        })

        # Si hay nodos colapsados a null por FORBIDDEN en `repository`, reconsultamos esa
        # misma página sin pedir `repository` para rescatar sus metadatos exactos.
        if null_indices:
            resp_fb = gh_graphql(q_norepo, {"after": after})
            fb_nodes = resp_fb["data"]["viewer"]["issues"]["nodes"]
            for idx in null_indices:
                fn = fb_nodes[idx]
                if not fn:
                    continue
                url = fn.get("url") or ""
                repo = repo_from_url(url)
                forbidden_urls.append(url)
                issues_by_url[url] = {
                    "id": fn.get("id"),
                    "repo": repo,
                    "number": fn.get("number"),
                    "title": fn.get("title") or "",
                    "state": (fn.get("state") or "").lower(),
                    "state_reason": (fn.get("stateReason") or "").lower() or None,
                    "created_at": fn.get("createdAt"),
                    "updated_at": fn.get("updatedAt"),
                    "closed_at": fn.get("closedAt"),
                    "html_url": url,
                    "comments_count": int((fn.get("comments") or {}).get("totalCount") or 0),
                    "source": "graphql_viewer_norepo",
                    "access_error": "FORBIDDEN_REPOSITORY",
                }
                comments_by_url[url] = []
            for e in errs:
                forbidden_errors.append({
                    "page": pg,
                    "type": e.get("type"),
                    "message": e.get("message"),
                    "path": e.get("path"),
                })

        for n in nodes:
            if not n:
                continue
            url = n.get("url") or ""
            repo_obj = n.get("repository") or {}
            repo = repo_obj.get("nameWithOwner") or repo_from_url(url)
            c_conn = n.get("comments") or {}
            c_nodes = c_conn.get("nodes") or []
            c_total = int(c_conn.get("totalCount") or 0)
            c_page = c_conn.get("pageInfo") or {}

            norm_comments = [normalize_gql_comment(c, repo, int(n["number"])) for c in c_nodes if c]

            # Paginar comentarios si el issue tiene > 100
            if c_page.get("hasNextPage") and "/" in repo:
                owner, rname = repo.split("/", 1)
                c_after = c_page.get("endCursor")
                while c_after:
                    more = gh_graphql(
                        GQL_MORE_COMMENTS,
                        {"owner": owner, "repo": rname, "number": int(n["number"]), "after": c_after},
                    )
                    m_conn = (((more.get("data") or {}).get("repository") or {}).get("issue") or {}).get("comments") or {}
                    for mc in m_conn.get("nodes") or []:
                        if mc:
                            norm_comments.append(normalize_gql_comment(mc, repo, int(n["number"])))
                    m_info = m_conn.get("pageInfo") or {}
                    c_after = m_info.get("endCursor") if m_info.get("hasNextPage") else None

            issues_by_url[url] = {
                "id": n.get("id"),
                "repo": repo,
                "number": n.get("number"),
                "title": n.get("title") or "",
                "state": (n.get("state") or "").lower(),
                "state_reason": (n.get("stateReason") or "").lower() or None,
                "created_at": n.get("createdAt"),
                "updated_at": n.get("updatedAt"),
                "closed_at": n.get("closedAt"),
                "html_url": url,
                "comments_count": c_total,
                "repo_archived": bool(repo_obj.get("isArchived")),
                "repo_private": bool(repo_obj.get("isPrivate")),
                "source": "graphql_viewer",
            }
            comments_by_url[url] = norm_comments

        if not page_info.get("hasNextPage"):
            break
        after = page_info.get("endCursor")

    return {
        "total_count": total_count,
        "unique_count": len(issues_by_url),
        "pages": pages_meta,
        "forbidden_urls": forbidden_urls,
        "forbidden_errors": forbidden_errors,
        "issues_by_url": issues_by_url,
        "comments_by_url": comments_by_url,
    }


def probe_missing_repos(urls: list[str], status_prober=gh_api_status) -> dict[str, dict[str, Any]]:
    """Comprueba el estado HTTP REST de los repos y un issue muestra por repo."""
    by_repo: dict[str, str] = {}
    for u in urls:
        r = repo_from_url(u)
        if r and r not in by_repo:
            by_repo[r] = u
    results: dict[str, dict[str, Any]] = {}
    for repo, sample_url in sorted(by_repo.items()):
        m = re.search(r"/issues/(\d+)$", sample_url)
        rc_r, status_r, err_r = status_prober(f"repos/{repo}")
        info: dict[str, Any] = {
            "repo_status": status_r,
            "repo_ok": rc_r == 0,
            "repo_error": err_r[:200],
        }
        if m:
            rc_i, status_i, err_i = status_prober(f"repos/{repo}/issues/{m.group(1)}")
            info["sample_issue"] = f"{repo}#{m.group(1)}"
            info["issue_status"] = status_i
            info["issue_ok"] = rc_i == 0
            info["issue_error"] = err_i[:200]
        results[repo] = info
    return results


def reconcile(
    rest_search: dict[str, Any],
    rest_open_total: int | None,
    rest_closed_total: int | None,
    gql_data: dict[str, Any] | None,
    repo_probes: dict[str, dict[str, Any]] | None = None,
) -> dict[str, Any]:
    """Construye la reconciliación aritmética entre REST search y GraphQL viewer."""
    rest_urls = {it["html_url"]: it for it in rest_search["items"]}
    out: dict[str, Any] = {
        "search_total_count": rest_search["total_count"],
        "search_returned_raw": rest_search["returned_raw"],
        "search_unique_count": rest_search["unique_count"],
        "search_duplicates": rest_search["duplicates"],
        "search_gap": rest_search["total_count"] - rest_search["unique_count"],
        "search_open_total_count": rest_open_total,
        "search_closed_total_count": rest_closed_total,
        "search_open_returned": sum(1 for it in rest_search["items"] if it["state"] == "open"),
        "search_closed_returned": sum(1 for it in rest_search["items"] if it["state"] == "closed"),
    }
    if gql_data is None:
        return out

    gql_urls = gql_data["issues_by_url"]
    only_viewer = sorted(set(gql_urls) - set(rest_urls), key=lambda u: gql_urls[u].get("created_at") or "")
    only_search = sorted(set(rest_urls) - set(gql_urls))
    forbidden_set = set(gql_data.get("forbidden_urls") or [])

    blocked = []
    unindexed = []
    for u in only_viewer:
        it = gql_urls[u]
        entry = {
            "url": u,
            "repo": it["repo"],
            "number": it["number"],
            "state": it["state"],
            "state_reason": it.get("state_reason"),
            "created_at": it.get("created_at"),
            "comments_count": it.get("comments_count", 0),
            "title": it.get("title", ""),
            "probe": (repo_probes or {}).get(it["repo"]),
        }
        if u in forbidden_set:
            blocked.append(entry)
        else:
            unindexed.append(entry)

    out.update({
        "viewer_total_count": gql_data["total_count"],
        "viewer_unique_count": gql_data["unique_count"],
        "only_in_viewer_count": len(only_viewer),
        "only_in_search_count": len(only_search),
        "blocked_forbidden_in_search_gap": blocked,
        "unindexed_in_search": unindexed,
        "search_gap_explained_exact": (len(blocked) == out["search_gap"]),
    })
    return out


def pct(vals: list[float], p: float) -> float:
    if not vals:
        return 0.0
    s = sorted(vals)
    idx = min(len(s) - 1, max(0, int(round((p / 100.0) * (len(s) - 1)))))
    return s[idx]


def bucket_hours(h: float) -> str:
    if h < 1:
        return "<1h"
    if h < 24:
        return "1h-24h"
    if h < 24 * 7:
        return "1d-7d"
    if h < 24 * 30:
        return "7d-30d"
    return ">30d"


def analyze(
    author: str,
    issues: list[dict[str, Any]],
    comments_by_url: dict[str, list[dict[str, Any]]],
) -> dict[str, Any]:
    """Analiza volumen, tiempos, asociaciones y patrones observables."""
    author_low = author.lower()
    state_counts = collections.Counter(it["state"] for it in issues)
    reason_counts = collections.Counter((it.get("state_reason") or "none") for it in issues if it["state"] == "closed")
    repo_counts = collections.Counter(it["repo"] for it in issues)
    month_counts = collections.Counter((it.get("created_at") or "")[:7] for it in issues if it.get("created_at"))
    year_counts = collections.Counter((it.get("created_at") or "")[:4] for it in issues if it.get("created_at"))

    total_comments = 0
    self_comments = 0
    ext_human_comments = 0
    bot_comments = 0
    issues_with_any_comment = 0
    issues_with_ext_human = 0
    issues_with_maintainer = 0
    issues_with_bot_only = 0
    issues_with_self_only = 0
    issues_with_zero_comments = 0
    comments_per_issue: list[int] = []

    assoc_ext = collections.Counter()
    ext_authors = collections.Counter()
    ext_lengths: list[int] = []
    self_lengths: list[int] = []
    bot_lengths: list[int] = []

    first_ext_hours: list[float] = []
    first_maint_hours: list[float] = []
    first_self_hours: list[float] = []
    ext_time_buckets = collections.Counter()
    maint_time_buckets = collections.Counter()

    pattern_ext_hits = collections.Counter()
    pattern_self_hits = collections.Counter()
    pattern_bot_hits = collections.Counter()
    pattern_ext_examples: dict[str, list[dict[str, Any]]] = collections.defaultdict(list)
    pattern_self_examples: dict[str, list[dict[str, Any]]] = collections.defaultdict(list)

    repo_stats: dict[str, dict[str, int]] = collections.defaultdict(lambda: {
        "issues": 0, "open": 0, "closed": 0, "not_planned": 0, "completed": 0, "duplicate": 0,
        "comments": 0, "ext_human": 0, "self": 0, "bot": 0, "issues_ext_human": 0,
    })

    for it in issues:
        url = it["html_url"]
        repo = it["repo"]
        created = parse_iso(it.get("created_at"))
        rs = repo_stats[repo]
        rs["issues"] += 1
        rs["open" if it["state"] == "open" else "closed"] += 1
        if it["state"] == "closed":
            sr = (it.get("state_reason") or "").lower()
            if sr in ("not_planned", "completed", "duplicate"):
                rs[sr] += 1

        clist = sorted(comments_by_url.get(url) or [], key=lambda c: c.get("created_at") or "")
        comments_per_issue.append(len(clist))
        total_comments += len(clist)
        rs["comments"] += len(clist)

        if not clist:
            issues_with_zero_comments += 1
            continue
        issues_with_any_comment += 1

        has_ext = False
        has_maint = False
        has_bot = False
        has_self = False
        t_first_ext: float | None = None
        t_first_maint: float | None = None
        t_first_self: float | None = None

        for c in clist:
            login = c.get("author_login") or "ghost"
            body = c.get("body") or ""
            assoc = c.get("author_association") or "NONE"
            c_dt = parse_iso(c.get("created_at"))
            delta_h = (c_dt - created).total_seconds() / 3600.0 if (c_dt and created) else None

            if login.lower() == author_low:
                has_self = True
                self_comments += 1
                rs["self"] += 1
                self_lengths.append(len(body))
                if delta_h is not None and delta_h >= 0 and t_first_self is None:
                    t_first_self = delta_h
                for pname, rx in PATTERN_REGEXES.items():
                    if rx.search(body):
                        pattern_self_hits[pname] += 1
                        if len(pattern_self_examples[pname]) < 5:
                            pattern_self_examples[pname].append({
                                "ref": f"{repo}#{it['number']}",
                                "created_at": c.get("created_at"),
                                "excerpt": " ".join(body.split())[:180],
                            })
            elif c.get("is_bot"):
                has_bot = True
                bot_comments += 1
                rs["bot"] += 1
                bot_lengths.append(len(body))
                for pname, rx in PATTERN_REGEXES.items():
                    if rx.search(body):
                        pattern_bot_hits[pname] += 1
            else:
                has_ext = True
                ext_human_comments += 1
                rs["ext_human"] += 1
                ext_lengths.append(len(body))
                assoc_ext[assoc] += 1
                ext_authors[login] += 1
                if delta_h is not None and delta_h >= 0 and t_first_ext is None:
                    t_first_ext = delta_h
                if assoc in ("OWNER", "MEMBER", "COLLABORATOR"):
                    has_maint = True
                    if delta_h is not None and delta_h >= 0 and t_first_maint is None:
                        t_first_maint = delta_h
                for pname, rx in PATTERN_REGEXES.items():
                    if rx.search(body):
                        pattern_ext_hits[pname] += 1
                        if len(pattern_ext_examples[pname]) < 6:
                            pattern_ext_examples[pname].append({
                                "ref": f"{repo}#{it['number']}",
                                "author": login,
                                "assoc": assoc,
                                "created_at": c.get("created_at"),
                                "excerpt": " ".join(body.split())[:200],
                            })

        if has_ext:
            issues_with_ext_human += 1
            rs["issues_ext_human"] += 1
        if has_maint:
            issues_with_maintainer += 1
        if has_bot and not has_ext and not has_self:
            issues_with_bot_only += 1
        if has_self and not has_ext and not has_bot:
            issues_with_self_only += 1
        if t_first_ext is not None:
            first_ext_hours.append(t_first_ext)
            ext_time_buckets[bucket_hours(t_first_ext)] += 1
        if t_first_maint is not None:
            first_maint_hours.append(t_first_maint)
            maint_time_buckets[bucket_hours(t_first_maint)] += 1
        if t_first_self is not None:
            first_self_hours.append(t_first_self)

    def summarize_num(vals: list[float]) -> dict[str, float]:
        if not vals:
            return {"count": 0, "min": 0.0, "median": 0.0, "mean": 0.0, "p90": 0.0, "max": 0.0}
        return {
            "count": len(vals),
            "min": round(min(vals), 2),
            "median": round(statistics.median(vals), 2),
            "mean": round(statistics.mean(vals), 2),
            "p90": round(pct(vals, 90), 2),
            "max": round(max(vals), 2),
        }

    top_repos = sorted(repo_stats.items(), key=lambda kv: (-kv[1]["issues"], kv[0]))
    most_discussed = sorted(
        (
            {
                "ref": f"{it['repo']}#{it['number']}",
                "state": it["state"],
                "state_reason": it.get("state_reason"),
                "title": it.get("title", "")[:90],
                "total": len(comments_by_url.get(it["html_url"]) or []),
                "ext": sum(
                    1
                    for c in (comments_by_url.get(it["html_url"]) or [])
                    if (c.get("author_login") or "").lower() != author_low and not c.get("is_bot")
                ),
            }
            for it in issues
        ),
        key=lambda x: (-x["ext"], -x["total"]),
    )[:20]

    return {
        "author": author,
        "issues_total": len(issues),
        "states": dict(state_counts),
        "closed_reasons": dict(reason_counts),
        "repos_total": len(repo_counts),
        "by_year": dict(sorted(year_counts.items())),
        "by_month": dict(sorted(month_counts.items())),
        "comments": {
            "total": total_comments,
            "external_human": ext_human_comments,
            "self": self_comments,
            "bot": bot_comments,
            "issues_zero_comments": issues_with_zero_comments,
            "issues_with_any_comment": issues_with_any_comment,
            "issues_with_external_human": issues_with_ext_human,
            "issues_with_maintainer": issues_with_maintainer,
            "issues_bot_only": issues_with_bot_only,
            "issues_self_only": issues_with_self_only,
            "per_issue": summarize_num([float(x) for x in comments_per_issue]),
            "external_len_chars": summarize_num([float(x) for x in ext_lengths]),
            "self_len_chars": summarize_num([float(x) for x in self_lengths]),
            "bot_len_chars": summarize_num([float(x) for x in bot_lengths]),
        },
        "response_times_hours": {
            "first_external_human": summarize_num(first_ext_hours),
            "first_external_buckets": dict(ext_time_buckets),
            "first_maintainer": summarize_num(first_maint_hours),
            "first_maintainer_buckets": dict(maint_time_buckets),
            "first_self": summarize_num(first_self_hours),
        },
        "external_associations": dict(assoc_ext.most_common()),
        "top_external_authors": ext_authors.most_common(20),
        "patterns_external_human": dict(pattern_ext_hits.most_common()),
        "patterns_self": dict(pattern_self_hits.most_common()),
        "patterns_bot": dict(pattern_bot_hits.most_common()),
        "pattern_ext_examples": dict(pattern_ext_examples),
        "pattern_self_examples": dict(pattern_self_examples),
        "top_repos": [{"repo": r, **st} for r, st in top_repos],
        "most_discussed": most_discussed,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description="Auditoría de solo lectura de issues creados y sus comentarios de respuesta (REST + GraphQL)."
    )
    ap.add_argument("--author", help="Login GitHub a auditar (si se omite, se consulta `gh api user`).")
    ap.add_argument("--state", choices=["all", "open", "closed"], default="all", help="Filtro de estado para REST search.")
    ap.add_argument("--backend", choices=["graphql+rest", "rest"], default="graphql+rest", help="Estrategia de extracción.")
    ap.add_argument("--input-json", type=Path, help="Modo offline/mock: lee JSON con {author, issues, comments_by_url}.")
    ap.add_argument("--output-dir", type=Path, required=True, help="Directorio donde escribir JSONs de salida.")
    ap.add_argument("--dry-run", action="store_true", help="No invoca red; valida argumentos y sale si falta --input-json.")
    args = ap.parse_args(argv)

    args.output_dir.mkdir(parents=True, exist_ok=True)
    started_at = dt.datetime.now(dt.timezone.utc).isoformat()

    if args.input_json:
        payload = json.loads(args.input_json.read_text(encoding="utf-8"))
        author = args.author or payload["author"]
        issues = payload["issues"]
        comments_by_url = payload["comments_by_url"]
        stats = analyze(author, issues, comments_by_url)
        summary = {"started_at": started_at, "mode": "offline_mock", "stats": stats}
        (args.output_dir / "resumen.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf-8")
        print(json.dumps({"mode": "offline_mock", "author": author, "issues": stats["issues_total"], "comments": stats["comments"]["total"]}, ensure_ascii=False))
        return 0

    if args.dry_run:
        print(json.dumps({"mode": "dry_run", "backend": args.backend, "state": args.state, "status": "ok"}))
        return 0

    user = confirm_owner()
    viewer_login = user["login"]
    author = args.author or viewer_login

    # 1. Rate limit inicial
    _, rl_before, _ = gh_api_json("rate_limit")

    # 2. REST search completo (sin corte prematuro) + conteos open/closed
    rest_all = search_issues_rest(author, state=args.state, sort="created", order="asc")
    rest_open = search_issues_rest(author, state="open", per_page=1) if args.state == "all" else None
    rest_closed = search_issues_rest(author, state="closed", per_page=1) if args.state == "all" else None

    gql_data = None
    repo_probes: dict[str, dict[str, Any]] = {}
    comments_by_url: dict[str, list[dict[str, Any]]] = {}
    merged_issues: list[dict[str, Any]] = []

    if args.backend == "graphql+rest" and author.lower() == viewer_login.lower():
        gql_data = fetch_viewer_issues_and_comments_gql(author)
        rest_urls = {it["html_url"] for it in rest_all["items"]}
        only_viewer = [u for u in gql_data["issues_by_url"] if u not in rest_urls]
        repo_probes = probe_missing_repos(only_viewer)
        merged_issues = sorted(gql_data["issues_by_url"].values(), key=lambda x: x.get("created_at") or "")
        comments_by_url = gql_data["comments_by_url"]
        if args.state in ("open", "closed"):
            merged_issues = [it for it in merged_issues if it["state"] == args.state]
    else:
        merged_issues = sorted(rest_all["items"], key=lambda x: x.get("created_at") or "")
        for it in merged_issues:
            if it["comments_count"] > 0:
                comments_by_url[it["html_url"]] = fetch_comments_rest(it["repo"], int(it["number"]))
            else:
                comments_by_url[it["html_url"]] = []

    # 3. Reconciliación
    recon = reconcile(
        rest_all,
        rest_open["total_count"] if rest_open else None,
        rest_closed["total_count"] if rest_closed else None,
        gql_data,
        repo_probes,
    )

    # 4. Análisis: sobre el universo completo accesible (merged_issues) y, si hubo GraphQL,
    #    también específicamente sobre el subconjunto de `search/issues` (480).
    stats_all = analyze(author, merged_issues, comments_by_url)
    stats_search_only = None
    if gql_data is not None:
        rest_urls = {it["html_url"] for it in rest_all["items"]}
        search_subset = [it for it in merged_issues if it["html_url"] in rest_urls]
        stats_search_only = analyze(author, search_subset, comments_by_url)

    _, rl_after, _ = gh_api_json("rate_limit")
    finished_at = dt.datetime.now(dt.timezone.utc).isoformat()

    dataset = {
        "started_at": started_at,
        "finished_at": finished_at,
        "viewer": viewer_login,
        "author": author,
        "backend": args.backend,
        "reconciliation": recon,
        "rest_search_pages": rest_all["pages"],
        "rate_limit_before": (rl_before or {}).get("resources", {}),
        "rate_limit_after": (rl_after or {}).get("resources", {}),
        "issues": merged_issues,
        "comments_by_url": comments_by_url,
    }
    resumen = {
        "started_at": started_at,
        "finished_at": finished_at,
        "viewer": viewer_login,
        "author": author,
        "backend": args.backend,
        "reconciliation": recon,
        "stats_all_accessible": stats_all,
        "stats_search_only": stats_search_only,
        "rate_limit_before": {
            k: (rl_before or {}).get("resources", {}).get(k, {}) for k in ("core", "search", "graphql")
        },
        "rate_limit_after": {
            k: (rl_after or {}).get("resources", {}).get(k, {}) for k in ("core", "search", "graphql")
        },
    }
    (args.output_dir / "dataset.json").write_text(json.dumps(dataset, ensure_ascii=False), encoding="utf-8")
    (args.output_dir / "resumen.json").write_text(json.dumps(resumen, ensure_ascii=False, indent=2), encoding="utf-8")

    print(json.dumps({
        "author": author,
        "search_total_count": recon["search_total_count"],
        "search_unique_count": recon["search_unique_count"],
        "search_gap": recon["search_gap"],
        "viewer_total_count": recon.get("viewer_total_count"),
        "search_gap_explained_exact": recon.get("search_gap_explained_exact"),
        "issues_analyzed_all": stats_all["issues_total"],
        "comments_total_all": stats_all["comments"]["total"],
        "external_human_comments": stats_all["comments"]["external_human"],
        "self_comments": stats_all["comments"]["self"],
        "bot_comments": stats_all["comments"]["bot"],
    }, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
