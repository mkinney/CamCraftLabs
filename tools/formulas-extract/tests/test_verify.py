"""Tests: verify passes, fixes and refuses draft records with a fake second backend (CamCraftLabs#186
done-means 1), and the records that pass verify and audit are the golden candidates file that
crates/formulas/tests/candidates.rs loads (done-means 3).

Provenance: our own tests over the synthetic two-page book of tests/helpers.py.
"""

from __future__ import annotations

import json
import os
import unittest

from formulas_extract import verify
from ncfacts_extract import audit as nc_audit
from tests.helpers import COPIED, GOLDEN_CHECKED, PAGES, SPINDLE_FIX, write_intake
from tests.test_extract import Base, run_cli


class VerifyBase(Base):
    def setUp(self):
        super().setUp()
        write_intake(self.work)
        code, err, _ = self.extract()
        self.assertEqual(code, 0, err)
        self.draft = os.path.join(self.d, "demo-book.formulas.draft.jsonl")

    def verify(self, backend: str, *extra) -> tuple[int, str, list[dict]]:
        out = os.path.join(self.d, "demo-book.formulas.checked.jsonl")
        code, err = run_cli("verify", self.draft, "--work", self.work, "--backend", backend, *extra)
        if not os.path.exists(out):
            return code, err, []
        with open(out, encoding="utf-8") as f:
            return code, err, [json.loads(line) for line in f if line.strip()]


class TestVerify(VerifyBase):
    def test_pass_and_fix(self):
        code, err, recs = self.verify("check")
        self.assertEqual(code, 0, err)
        by_id = {r["id"]: r for r in recs}
        self.assertEqual(set(by_id), {"chord-gap", "spindle-from-surface-speed"})
        gap, spindle = by_id["chord-gap"], by_id["spindle-from-surface-speed"]
        self.assertEqual(gap["checked"], {"extractor": "fake-model@local", "verifier": "checker@check",
                                          "verified": "yes", "date": "2026-01-02"})
        self.assertEqual(spindle["checked"]["verified"], "fixed")
        self.assertEqual(spindle["valid"], SPINDLE_FIX["valid"])
        self.assertEqual(spindle["properties"], SPINDLE_FIX["properties"])
        for r in recs:
            self.assertNotIn("draft", r)  # the draft block is replaced by the checked block

    def test_refuses_the_same_model(self):
        code, err, recs = self.verify("local")
        self.assertEqual((code, recs), (2, []), err)
        self.assertIn("same model as the extractor", err)
        self.assertIn("--allow-same-model", err)

    def test_same_model_with_the_flag_is_marked(self):
        code, err, recs = self.verify("local", "--allow-same-model")
        self.assertEqual(code, 0, err)
        self.assertEqual(len(recs), 2)
        self.assertTrue(all(r["checked"]["same_model"] is True for r in recs))

    def test_drop_verdict_refuses_the_record(self):
        code, err, recs = self.verify("drop")
        self.assertEqual((code, recs), (0, []), err)
        self.assertIn('"drop": 2', err)

    def test_fix_that_copies_the_page_is_refused(self):
        code, err, recs = self.verify("copy")
        self.assertEqual((code, recs), (0, []), err)
        self.assertIn("copies 8+ words from the page", err)
        self.assertNotIn(COPIED, err)  # the reason is logged, never the copied text

    def test_unreachable_verifier_writes_nothing(self):
        code, err, recs = self.verify("bad")
        self.assertEqual((code, recs), (2, []), err)
        self.assertIn("nothing written", err)

    def test_input_must_be_a_draft(self):
        code, err = run_cli("verify", GOLDEN_CHECKED, "--work", self.work, "--backend", "check",
                            "--out", os.path.join(self.d, "x.jsonl"))
        self.assertEqual(code, 2)
        self.assertIn("not a draft record", err)


class TestApply(unittest.TestCase):
    """The rules for one verdict, without a server."""

    REC = {"id": "x-from-y", "name": "x from y", "relation": "x = 2*y",
           "variables": [{"sym": "x", "meaning": "out", "unit": "mm"}, {"sym": "y", "meaning": "in", "unit": "mm"}],
           "valid": "y > 0", "properties": [],
           "source": {"ref": None, "citation": "c", "pdf_page": "2", "open_access": False,
                      "note": "not open access; citation only"},
           "camcraft": [], "draft": {"extractor": "a@one", "date": "d", "verified": "no"}}

    def apply(self, check: dict):
        runs = nc_audit.runs(nc_audit.words("\n".join(PAGES[0])))
        return verify.apply(self.REC, check, "b@two", lambda page: runs, [], 3, "2026-01-02")

    def test_refusals(self):
        for check, why in (({"verdict": "drop"}, "dropped"), ({"verdict": "maybe"}, "dropped"),
                           ({"verdict": "yes", "too_close": True}, "no reworded fix"),
                           ({"verdict": "fixed", "fix": {"id": "other"}}, "may not change"),
                           ({"verdict": "fixed", "fix": {"source": {}}}, "may not change"),
                           ({"verdict": "fixed", "fix": {"page": 4}}, "more than one page"),
                           ({"verdict": "fixed", "fix": {"page": "two"}}, "not a number"),
                           ({"verdict": "fixed", "fix": {"relation": "x = \\frac{y}{2}"}}, "not in our notation"),
                           ({"verdict": "fixed", "fix": {"properties": [COPIED]}}, "copies 8+ words"),
                           ({"verdict": "fixed", "fix": {"valid": "see /Users/someone/notes"}}, "private-data")):
            rec, reason = self.apply(check)
            self.assertIsNone(rec, check)
            self.assertIn(why, reason, check)

    def test_pass_and_fix_keep_the_source_and_move_one_page(self):
        rec, _ = self.apply({"verdict": "yes"})
        self.assertEqual(rec["checked"]["verified"], "yes")
        self.assertEqual(rec["source"], self.REC["source"])
        self.assertNotIn("same_model", rec["checked"])
        rec, _ = self.apply({"verdict": "fixed", "fix": {"page": 3, "inverse": "y = x/2"}})
        self.assertEqual((rec["checked"]["verified"], rec["source"]["pdf_page"], rec["inverse"]),
                         ("fixed", "3", "y = x/2"))
        rec, _ = self.apply({"verdict": "yes", "fix": {"valid": "y >= 0"}})
        self.assertEqual(rec["checked"]["verified"], "fixed")  # yes with a fix counts as fixed


class TestPipeline(VerifyBase):
    """Done-means 3: extract -> verify -> audit writes the golden candidates file, byte for byte;
    crates/formulas/tests/candidates.rs loads that file through the candidates data test."""

    def test_verify_then_audit_gives_the_golden_candidates(self):
        code, err, _ = self.verify("check")
        self.assertEqual(code, 0, err)
        checked = os.path.join(self.d, "demo-book.formulas.checked.jsonl")
        passed = os.path.join(self.d, "passed.jsonl")
        code, err = run_cli("audit", checked, "--work", self.work, "--strict", "--pass-out", passed)
        self.assertEqual(code, 0, err)
        with open(passed, encoding="utf-8") as f, open(GOLDEN_CHECKED, encoding="utf-8") as g:
            self.assertEqual(f.read(), g.read())


if __name__ == "__main__":
    unittest.main()
