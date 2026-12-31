#!/usr/bin/env python3
"""Pruebas unitarias offline para `auditar_comentarios_issues.py` (sin red)."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
if str(HERE) not in sys.path:
    sys.path.insert(0, str(HERE))

import auditar_comentarios_issues as mod  # noqa: E402


class TestAuditarComentariosIssues(unittest.TestCase):
    def test_search_pagination_does_not_stop_early_when_batch_short(self) -> None:
        """Simula 103 resultados donde la pág. 1 devuelve 97 (3 filtrados por 451)."""
        pages = {
            1: {
                "total_count": 103,
                "incomplete_results": False,
                "items": [
                    {
                        "id": i,
                        "node_id": f"I_{i}",
                        "number": i,
                        "title": f"Issue {i}",
                        "state": "open",
                        "created_at": "2026-01-01T00:00:00Z",
                        "updated_at": "2026-01-02T00:00:00Z",
                        "html_url": f"https://github.com/org/repo/issues/{i}",
                        "repository_url": "https://api.github.com/repos/org/repo",
                        "comments": 0,
                    }
                    for i in range(1, 98)
                ],
            },
            2: {
                "total_count": 103,
                "incomplete_results": False,
                "items": [
                    {
                        "id": i,
                        "node_id": f"I_{i}",
                        "number": i,
                        "title": f"Issue {i}",
                        "state": "closed",
                        "state_reason": "not_planned",
                        "created_at": "2026-01-03T00:00:00Z",
                        "updated_at": "2026-01-04T00:00:00Z",
                        "html_url": f"https://github.com/org/repo/issues/{i}",
                        "repository_url": "https://api.github.com/repos/org/repo",
                        "comments": 1,
                    }
                    for i in range(98, 101)
                ],
            },
        }

        def fake_fetcher(endpoint: str):
            import urllib.parse
            qs = urllib.parse.parse_qs(urllib.parse.urlsplit(endpoint).query)
            pg = int(qs["page"][0])
            return 0, pages[pg], ""

        res = mod.search_issues_rest("demo", per_page=100, fetcher=fake_fetcher)
        self.assertEqual(res["total_count"], 103)
        self.assertEqual(res["unique_count"], 100)
        self.assertEqual(res["duplicates"], 0)
        self.assertEqual(len(res["pages"]), 2)

    def test_search_deduplicates_items(self) -> None:
        item = {
            "id": 1,
            "node_id": "I_1",
            "number": 1,
            "title": "Dup",
            "state": "open",
            "created_at": "2026-01-01T00:00:00Z",
            "html_url": "https://github.com/org/repo/issues/1",
            "repository_url": "https://api.github.com/repos/org/repo",
            "comments": 0,
        }

        def fake_fetcher(_endpoint: str):
            return 0, {"total_count": 2, "incomplete_results": False, "items": [item, item]}, ""

        res = mod.search_issues_rest("demo", per_page=100, fetcher=fake_fetcher)
        self.assertEqual(res["unique_count"], 1)
        self.assertEqual(res["duplicates"], 1)

    def test_normalize_rest_uses_created_at_not_createdAt(self) -> None:
        raw_issue = {
            "id": 42,
            "node_id": "I_42",
            "number": 7,
            "title": "Test",
            "state": "open",
            "created_at": "2026-05-01T10:00:00Z",
            "updated_at": "2026-05-02T10:00:00Z",
            "html_url": "https://github.com/o/r/issues/7",
            "repository_url": "https://api.github.com/repos/o/r",
            "comments": 1,
        }
        ni = mod.normalize_rest_issue(raw_issue)
        self.assertEqual(ni["created_at"], "2026-05-01T10:00:00Z")

        raw_comment = {
            "id": 99,
            "node_id": "C_99",
            "user": {"login": "alice", "type": "User"},
            "author_association": "OWNER",
            "created_at": "2026-05-01T12:00:00Z",
            "updated_at": "2026-05-01T12:00:00Z",
            "html_url": "https://github.com/o/r/issues/7#issuecomment-99",
            "body": "Duplicate of #3, out of scope.",
        }
        nc = mod.normalize_rest_comment(raw_comment, "o/r", 7)
        self.assertEqual(nc["created_at"], "2026-05-01T12:00:00Z")
        self.assertFalse(nc["is_bot"])

    def test_analyze_and_reconcile(self) -> None:
        issues = [
            {
                "id": "I_1",
                "repo": "o/r",
                "number": 1,
                "title": "Feature A",
                "state": "closed",
                "state_reason": "not_planned",
                "created_at": "2026-05-01T10:00:00Z",
                "html_url": "https://github.com/o/r/issues/1",
                "comments_count": 3,
            },
            {
                "id": "I_2",
                "repo": "o/r",
                "number": 2,
                "title": "Feature B",
                "state": "open",
                "state_reason": None,
                "created_at": "2026-05-02T10:00:00Z",
                "html_url": "https://github.com/o/r/issues/2",
                "comments_count": 0,
            },
        ]
        comments_by_url = {
            "https://github.com/o/r/issues/1": [
                {
                    "id": "C_1",
                    "author_login": "maint",
                    "is_bot": False,
                    "author_association": "OWNER",
                    "created_at": "2026-05-01T12:00:00Z",
                    "body": "Thanks, duplicate of #0 and out of scope.",
                },
                {
                    "id": "C_2",
                    "author_login": "demo",
                    "is_bot": False,
                    "author_association": "NONE",
                    "created_at": "2026-05-01T13:00:00Z",
                    "body": "Sorry, closing as wrong-scope.",
                },
                {
                    "id": "C_3",
                    "author_login": "github-actions[bot]",
                    "is_bot": True,
                    "author_association": "NONE",
                    "created_at": "2026-05-01T14:00:00Z",
                    "body": "This issue has been automatically labeled.",
                },
            ],
            "https://github.com/o/r/issues/2": [],
        }
        stats = mod.analyze("demo", issues, comments_by_url)
        self.assertEqual(stats["issues_total"], 2)
        self.assertEqual(stats["comments"]["total"], 3)
        self.assertEqual(stats["comments"]["external_human"], 1)
        self.assertEqual(stats["comments"]["self"], 1)
        self.assertEqual(stats["comments"]["bot"], 1)
        self.assertEqual(stats["response_times_hours"]["first_external_human"]["median"], 2.0)
        self.assertEqual(stats["response_times_hours"]["first_maintainer"]["median"], 2.0)
        self.assertEqual(stats["patterns_external_human"]["duplicado"], 1)
        self.assertEqual(stats["patterns_external_human"]["fuera_de_ambito"], 1)
        self.assertEqual(stats["patterns_self"]["autocorreccion_autor"], 1)

        recon = mod.reconcile(
            {"total_count": 3, "returned_raw": 2, "unique_count": 2, "duplicates": 0, "items": issues},
            rest_open_total=2,
            rest_closed_total=1,
            gql_data={
                "total_count": 4,
                "unique_count": 4,
                "forbidden_urls": ["https://github.com/dmca/repo/issues/9"],
                "issues_by_url": {
                    **{it["html_url"]: it for it in issues},
                    "https://github.com/dmca/repo/issues/9": {
                        "repo": "dmca/repo", "number": 9, "state": "open", "created_at": "2024-12-23T00:00:00Z"
                    },
                    "https://github.com/dis/repo/issues/5": {
                        "repo": "dis/repo", "number": 5, "state": "closed", "created_at": "2025-05-01T00:00:00Z"
                    },
                },
            },
        )
        self.assertEqual(recon["search_gap"], 1)
        self.assertTrue(recon["search_gap_explained_exact"])
        self.assertEqual(len(recon["blocked_forbidden_in_search_gap"]), 1)
        self.assertEqual(len(recon["unindexed_in_search"]), 1)

    def test_readonly_guards(self) -> None:
        with self.assertRaises(ValueError):
            mod.gh_graphql("mutation { closeIssue(input:{issueId:\"x\"}) { clientMutationId } }")
        with self.assertRaises(ValueError):
            mod.gh_api_json("-X POST repos/a/b/issues")

    def test_cli_offline_mock(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            inp = p / "mock.json"
            inp.write_text(
                json.dumps({
                    "author": "demo",
                    "issues": [{
                        "id": "I_1",
                        "repo": "o/r",
                        "number": 1,
                        "title": "T",
                        "state": "open",
                        "created_at": "2026-01-01T00:00:00Z",
                        "html_url": "https://github.com/o/r/issues/1",
                        "comments_count": 0,
                    }],
                    "comments_by_url": {},
                }),
                encoding="utf-8",
            )
            out = p / "out"
            rc = mod.main(["--input-json", str(inp), "--output-dir", str(out)])
            self.assertEqual(rc, 0)
            self.assertTrue((out / "resumen.json").exists())


if __name__ == "__main__":
    unittest.main()
