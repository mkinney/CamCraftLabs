"""Tests: formulas-extract writes the expected draft (golden) and never writes page text.

Provenance: our own tests (CamCraftLabs#185 done-means 2 and 3) over the synthetic two-page book of
tests/helpers.py and a fake OpenAI-compatible server.
"""

from __future__ import annotations

import contextlib
import io
import json
import os
import tempfile
import unittest
from unittest import mock

from formulas_extract import cli, draft
from ncfacts_extract import audit
from tests.helpers import COPIED, GOLDEN, echo_items, HAVE_POPPLER, PAGES, REPO, make_pdf, start_server, write_intake

KEY = "test-key-Formulas-123"
DATE = "2026-01-02"
CITATION = "Demo, A., Demo Book of Shop Geometry, 1st ed., Invented Press"


def run_cli(*args) -> tuple[int, str]:
    err = io.StringIO()
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
        code = cli.main(list(args))
    return code, err.getvalue()


def page_runs() -> set:
    return set().union(*(audit.runs(audit.words("\n".join(p))) for p in PAGES))


class Base(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.srv, cls.url = start_server()

    @classmethod
    def tearDownClass(cls):
        cls.srv.shutdown()
        cls.srv.server_close()

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.d = self.tmp.name
        env = {}
        for name, model in (("LOCAL", "fake-model"), ("ECHO", "echo"), ("BAD", "broken"), ("CHECK", "checker"),
                            ("DROP", "dropper"), ("COPY", "copier")):
            env[f"NCFACTS_EXTRACT_{name}_BASE_URL"] = self.url
            env[f"NCFACTS_EXTRACT_{name}_MODEL"] = model
        env["NCFACTS_EXTRACT_LOCAL_API_KEY"] = KEY
        for p in (mock.patch.dict(os.environ, env), mock.patch("ncfacts_extract.backend.time.sleep"),
                  mock.patch("formulas_extract.extract.today", return_value=DATE),
                  mock.patch("formulas_extract.verify.today", return_value=DATE)):
            p.start()
            self.addCleanup(p.stop)
        self.work = os.path.join(self.d, "work")

    def extract(self, *extra, backend="local") -> tuple[int, str, str]:
        out = os.path.join(self.d, "demo-book.formulas.draft.jsonl")
        code, err = run_cli("extract", self.work, "--backend", backend, "--pages", "1-2",
                            "--citation", CITATION, "--isbn", "9780000000002", "--out", out, *extra)
        if not os.path.exists(out):
            return code, err, ""
        with open(out, encoding="utf-8") as f:
            return code, err, f.read()


class TestGolden(Base):
    """Done-means 2: extract over a two-page synthetic document with a fake backend writes the expected draft."""

    def golden(self) -> str:
        with open(GOLDEN, encoding="utf-8") as f:
            return f.read()

    def test_intake_folder_gives_the_golden_draft(self):
        write_intake(self.work)
        code, err, text = self.extract()
        self.assertEqual(code, 0, err)
        self.assertEqual(text, self.golden())
        self.assertIn('"formulas": 2', err)
        self.assertIn("copies 8+ words from the page", err)
        self.assertIn("relation is not in our notation", err)

    @unittest.skipUnless(HAVE_POPPLER, "needs pdftotext and pdfinfo (poppler)")
    def test_pdf_gives_the_golden_draft(self):
        pdf = os.path.join(self.d, "demo-book.pdf")
        make_pdf(pdf)
        out = os.path.join(self.d, "draft.jsonl")
        code, err = run_cli("extract", pdf, "--name", "demo-book", "--doc", "Demo book of shop geometry",
                            "--work", self.work, "--ocr", "never", "--backend", "local", "--pages", "1-2",
                            "--citation", CITATION, "--isbn", "9780000000002", "--out", out)
        self.assertEqual(code, 0, err)
        with open(out, encoding="utf-8") as f:
            self.assertEqual(f.read(), self.golden())

    def test_golden_records_have_the_fields_of_formulas_jsonl(self):
        with open(os.path.join(REPO, "data", "formulas", "formulas.jsonl"), encoding="utf-8") as f:
            published = [json.loads(line) for line in f if line.strip()]
        required = set.intersection(*(set(r) for r in published))
        for line in self.golden().splitlines():
            rec = json.loads(line)
            self.assertLessEqual(required, set(rec))
            self.assertTrue(rec["source"]["pdf_page"])
            self.assertEqual(rec["draft"]["verified"], "no")
            self.assertEqual(draft.notation_errors(rec["relation"], {v["sym"] for v in rec["variables"]}), [])

    def test_open_access_source_by_ref(self):
        write_intake(self.work)
        out = os.path.join(self.d, "oa.jsonl")
        code, err = run_cli("extract", self.work, "--backend", "local", "--pages", "2", "--ref", "demo2026", "--out", out)
        self.assertEqual(code, 0, err)
        with open(out, encoding="utf-8") as f:
            rec = json.loads(f.readline())
        self.assertEqual(rec["source"], {"ref": "demo2026", "pdf_page": "2", "open_access": True})


class TestNoPageText(Base):
    """Done-means 3: the draft never holds page text."""

    def assert_no_page_text(self, text: str) -> None:
        self.assertFalse(audit.runs(audit.words(text)) & page_runs(), "an 8-word run of a page is in the draft")
        for lines in PAGES:
            for line in lines:
                if len(line.split()) >= 6:
                    self.assertNotIn(line, text)
        self.assertNotIn(audit.normalize(COPIED), audit.normalize(text))

    def test_golden_draft_holds_no_page_text(self):
        write_intake(self.work)
        _, _, text = self.extract()
        self.assertTrue(text)
        self.assert_no_page_text(text)
        self.assertNotIn("quote", text)  # unknown fields the model sends are dropped
        for local in (self.d, self.url, KEY):  # nor a local path, the server address or the key
            self.assertNotIn(local, text)

    def test_model_that_echoes_the_page_writes_no_page_text(self):
        write_intake(self.work)
        code, err, text = self.extract(backend="echo")
        self.assertEqual(code, 0, err)
        self.assertEqual(text, "")  # every echoed record refused
        self.assertNotIn("page_text", text)

    def test_copied_field_is_refused(self):
        rec = json.loads(json.dumps({"id": "x", "name": "x from y", "relation": "x = 2*y",
                                     "variables": [{"sym": "x", "meaning": "out", "unit": "mm"},
                                                   {"sym": "y", "meaning": "in", "unit": "mm"}],
                                     "valid": "y > 0", "properties": [COPIED]}))
        self.assertEqual(draft.from_model(rec, page_runs(), [])[1], "copies 8+ words from the page")
        rec["properties"] = ["x doubles y"]
        self.assertEqual(draft.from_model(rec, page_runs(), [])[1], "")

    def test_page_text_in_any_field_is_refused(self):
        # Review of #202: page text got in through `unit` and `id`; the relation and symbols too.
        items = echo_items(COPIED)
        base = {k: v for k, v in items[0].items() if k != "name"} | {"name": "x from y"}
        self.assertEqual(draft.from_model(base, page_runs(), [])[1], "")
        for item in items:
            core, why = draft.from_model(item, page_runs(), [])
            self.assertIsNone(core, item)
            self.assertEqual(why, "copies 8+ words from the page", item)

    def test_unit_is_short(self):
        rec = {"id": "x", "name": "x from y", "relation": "x = y", "valid": "always", "properties": [],
               "variables": [{"sym": "x", "meaning": "out", "unit": "N m / s"}, {"sym": "y", "meaning": "in", "unit": "1"}]}
        self.assertIn("unit longer than", draft.from_model(rec, set(), [])[1])
        rec["variables"][0]["unit"] = "rev/min"
        self.assertEqual(draft.from_model(rec, set(), [])[1], "")


class TestNotation(unittest.TestCase):
    def test_published_records_are_in_our_notation(self):
        with open(os.path.join(REPO, "data", "formulas", "formulas.jsonl"), encoding="utf-8") as f:
            for line in f:
                rec = json.loads(line)
                syms = {v["sym"] for v in rec["variables"]}
                for key in ("relation", "inverse"):
                    if key in rec:
                        self.assertEqual(draft.notation_errors(rec[key], syms), [], (rec["id"], key))

    def test_refusals(self):
        syms = {"a", "b"}
        for expr, why in (("a = \\sqrt{b}", "is not in our notation"), ("a = √b", "is not in our notation"),
                          ("a = b + c", "'c' is neither"), ("a = (b", "unbalanced"), ("a = b)", "unbalanced"),
                          ("a + b", "exactly one '='"), ("a = b = 1", "exactly one '='"), ("", "empty")):
            errs = draft.notation_errors(expr, syms)
            self.assertTrue(errs and any(why in e for e in errs), (expr, errs))
        self.assertEqual(draft.notation_errors("a = atan2(b, 2)^2 - pi; b = 1.5", syms), [])

    def test_item_checks(self):
        good = {"id": "a-b", "name": "a from b", "relation": "a = 2*b",
                "variables": [{"sym": "a", "meaning": "out", "unit": "1"}, {"sym": "b", "meaning": "in", "unit": "1"}],
                "valid": "always", "properties": []}
        self.assertEqual(draft.from_model(good, set(), [])[1], "")
        for change, why in (({"id": "A B"}, "id must"), ({"variables": []}, "variables missing"),
                            ({"variables": good["variables"] + [{"sym": "c", "meaning": "x", "unit": "1"}]},
                             "'c' is not in the relation"),
                            ({"variables": [{"sym": "a", "meaning": "out", "unit": ""}]}, "sym, meaning and unit"),
                            ({"valid": "e-mail me at someone@example.com"}, "private-data"),
                            ({"properties": "x"}, "list of strings")):
            self.assertIn(why, draft.from_model({**good, **change}, set(), [])[1], change)


class TestCliErrors(Base):
    def test_every_page_failed_exits_2_and_writes_nothing(self):
        write_intake(self.work)
        code, err, text = self.extract(backend="bad")
        self.assertEqual((code, text), (2, ""), err)
        self.assertIn("every page failed", err)

    def test_pages_and_one_source_are_required(self):
        write_intake(self.work)
        with contextlib.redirect_stderr(io.StringIO()):
            for args in (["--pages", "1"], ["--citation", "x"], ["--pages", "1", "--citation", "x", "--ref", "y"]):
                with self.assertRaises(SystemExit):
                    cli.main(["extract", self.work, "--backend", "local", *args])

    def test_page_outside_the_document(self):
        write_intake(self.work)
        code, err = run_cli("extract", self.work, "--backend", "local", "--pages", "3", "--citation", "x")
        self.assertEqual(code, 2)
        self.assertIn("outside 1-2", err)


if __name__ == "__main__":
    unittest.main()
