"""Tests: audit passes the golden candidates and fails each kind of bad record (CamCraftLabs#186
done-means 2): copied words, a missing page, a closed source without the citation-only note,
private paths, a record that is still a draft, and one not in our notation.

Provenance: our own tests over the synthetic two-page book of tests/helpers.py.
"""

from __future__ import annotations

import contextlib
import copy
import io
import json
import os
import tempfile
import unittest

from formulas_extract import cli
from tests.helpers import COPIED, GOLDEN_CHECKED, PAGES, write_intake
from tests.test_extract import run_cli


def golden() -> list[dict]:
    with open(GOLDEN_CHECKED, encoding="utf-8") as f:
        return [json.loads(line) for line in f if line.strip()]


def bad_records() -> list[tuple[str, str, dict]]:
    """(name, the check that must fail, record): one fault each, made from the golden chord-gap record."""
    good = golden()[0]
    out = []

    def bad(name: str, check: str, change) -> None:
        rec = copy.deepcopy(good)
        change(rec)
        out.append((name, check, rec))

    bad("copied valid", "wording", lambda r: r.update(valid=COPIED))
    bad("copied meaning", "wording", lambda r: r["variables"][0].update(meaning=COPIED))
    # Page 2 cites a sentence of page 1: the neighbouring page counts too.
    bad("copied from the page before", "wording",
        lambda r: (r["source"].update(pdf_page="2"), r["properties"].append(PAGES[0][1].rstrip(","))))
    bad("no page", "page", lambda r: r["source"].pop("pdf_page"))
    bad("empty page", "page", lambda r: r["source"].update(pdf_page=""))
    bad("page outside the document", "page", lambda r: r["source"].update(pdf_page="9"))
    bad("closed source without the note", "source", lambda r: r["source"].pop("note"))
    bad("closed source with another note", "source", lambda r: r["source"].update(note="paywalled"))
    bad("closed source without a citation", "source", lambda r: r["source"].update(citation=""))
    bad("open access ref not in refs", "source",
        lambda r: r.update(source={"ref": "nowhere-2026", "pdf_page": "1", "open_access": True}))
    bad("home path in the citation", "private",
        lambda r: r["source"].update(citation="Demo, A., /Users/someone/books/demo.pdf"))
    bad("tilde path", "private", lambda r: r["source"].update(citation="see ~/books/demo.pdf"))
    bad("file url", "private", lambda r: r["camcraft"].append("file:///tmp/demo.pdf"))
    bad("e-mail", "private", lambda r: r["checked"].update(verifier="someone@example.com"))
    bad("vendor post", "cleanroom", lambda r: r.update(valid="as the Fusion 360 post emits it"))
    bad("still a draft", "verify",
        lambda r: (r.pop("checked"), r.update(draft={"extractor": "m@b", "date": "d", "verified": "no"})))
    bad("latex relation", "format", lambda r: r.update(relation="e = r(1 - \\cos(t/2))"))
    return out


class TestAudit(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.work = os.path.join(self.tmp.name, "work")
        write_intake(self.work)

    def audit(self, records: list[dict], *extra) -> tuple[int, str, list[dict], list[dict]]:
        path = os.path.join(self.tmp.name, "in.jsonl")
        passed = os.path.join(self.tmp.name, "passed.jsonl")
        with open(path, "w", encoding="utf-8") as f:
            f.writelines(json.dumps(r) + "\n" for r in records)
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = cli.main(["audit", path, "--work", self.work, "--strict", "--pass-out", passed,
                             "--refs", os.path.join(self.tmp.name, "refs.jsonl"), *extra])
        with open(passed, encoding="utf-8") as f:
            kept = [json.loads(line) for line in f if line.strip()]
        return code, err.getvalue(), [json.loads(line) for line in out.getvalue().splitlines()], kept

    def write_refs(self, ids: list[str]) -> None:
        with open(os.path.join(self.tmp.name, "refs.jsonl"), "w", encoding="utf-8") as f:
            f.writelines(json.dumps({"id": i}) + "\n" for i in ids)

    def test_golden_candidates_pass(self):
        self.write_refs(["demo2026"])
        code, err, findings, kept = self.audit(golden())
        self.assertEqual((code, findings), (0, []), err)
        self.assertEqual(kept, golden())

    def test_each_bad_record_fails(self):
        self.write_refs(["demo2026"])
        for name, check, rec in bad_records():
            with self.subTest(name):
                code, err, findings, kept = self.audit([rec])
                self.assertEqual((code, kept), (1, []), err)
                self.assertIn(check, {f["check"] for f in findings}, findings)

    def test_open_access_ref_in_refs_passes(self):
        self.write_refs(["demo2026"])
        rec = golden()[0] | {"source": {"ref": "demo2026", "pdf_page": "1", "open_access": True}}
        code, err, findings, _ = self.audit([rec])
        self.assertEqual((code, findings), (0, []), err)

    def test_a_bad_line_does_not_stop_the_good_ones(self):
        self.write_refs([])
        name, _, rec = bad_records()[0]
        code, err, findings, kept = self.audit([golden()[0], rec, golden()[1]])
        self.assertEqual(code, 1, name)
        self.assertEqual(kept, golden())
        self.assertEqual({f["line"] for f in findings}, {2})
        self.assertNotIn(COPIED, json.dumps(findings))  # a hint of three words, never the copied run

    def test_without_work_the_wording_check_is_reported_and_strict_fails(self):
        self.write_refs([])
        path = os.path.join(self.tmp.name, "g.jsonl")
        with open(path, "w", encoding="utf-8") as f:
            f.writelines(json.dumps(r) + "\n" for r in golden())
        code, err = run_cli("audit", path, "--strict")
        self.assertEqual(code, 1)
        self.assertIn("wording check NOT run", err)
        code, err = run_cli("audit", path)
        self.assertEqual(code, 0, err)

    def test_not_json(self):
        path = os.path.join(self.tmp.name, "x.jsonl")
        with open(path, "w", encoding="utf-8") as f:
            f.write("{not json\n")
        code, _ = run_cli("audit", path, "--work", self.work)
        self.assertEqual(code, 1)


if __name__ == "__main__":
    unittest.main()
