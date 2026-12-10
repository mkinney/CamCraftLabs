"""Tests: `record` runs intake, extract, verify and audit as one recorded run and writes the candidates
and a run record with no path, URL, key or page text (CamCraftLabs#187); `check_run` refuses a bad
committed run; and every run committed under tests/golden/runs/ passes `check_run`.

Provenance: our own tests over the synthetic two-page book of tests/helpers.py and the fake server.
"""

from __future__ import annotations

import glob
import json
import os
import unittest
from unittest import mock

from formulas_extract import audit, record
from tests.helpers import GOLDEN_CHECKED, HAVE_POPPLER, HERE, PAGES, REPO, make_pdf, write_intake
from tests.test_extract import CITATION, KEY, Base, run_cli

RUNS = os.path.join(HERE, "golden", "runs")


class RecordBase(Base):
    def setUp(self):
        super().setUp()
        self.out = os.path.join(self.d, "out")

    def record(self, source: str, verify_backend: str = "check", *extra) -> tuple[int, str]:
        return run_cli("record", source, "--pages", "1-2", "--citation", CITATION, "--isbn", "9780000000002",
                       "--extract-backend", "local", "--verify-backend", verify_backend, "--out-dir", self.out,
                       *extra)

    def files(self, name: str = "demo-book") -> tuple[str, str]:
        return (os.path.join(self.out, name + record.CANDIDATES_SUFFIX),
                os.path.join(self.out, name + record.RUN_SUFFIX))

    def run_record(self, name: str = "demo-book") -> dict:
        with open(self.files(name)[1], encoding="utf-8") as f:
            return json.load(f)


class TestRecord(RecordBase):
    def test_writes_the_golden_candidates_and_a_run_record(self):
        write_intake(self.work)
        code, err = self.record(self.work)
        self.assertEqual(code, 0, err)
        cand, run_f = self.files()
        with open(cand, encoding="utf-8") as f, open(GOLDEN_CHECKED, encoding="utf-8") as g:
            self.assertEqual(f.read(), g.read())
        rec = self.run_record()
        self.assertEqual((rec["issue"], rec["date"], rec["pages"]), ("CamCraftLabs#187", "2026-01-02", "1-2"))
        self.assertEqual((rec["extractor"], rec["verifier"]), ("fake-model@local", "checker@check"))
        self.assertEqual(rec["document"], {"name": "demo-book", "title": "", "pdf_pages": 2})
        self.assertEqual(rec["counts"]["extract"]["formulas"], 2)
        self.assertEqual(rec["counts"]["verify"]["out"], 2)
        self.assertEqual(rec["counts"]["audit"]["passed"], 2)
        self.assertTrue(rec["counts"]["audit"]["wording_checked"])
        self.assertEqual(rec["candidates"], {"file": "demo-book.candidates.jsonl", "records": 2,
                                             "audit_findings": 0})
        self.assertEqual([c.split()[1] for c in rec["commands"]], ["extract", "verify", "audit"])
        self.assertIn("--strict", rec["commands"][2])
        self.assertEqual(record.check_run(run_f, None), [])

    def test_the_run_record_holds_no_path_url_key_or_page_text(self):
        write_intake(self.work)
        code, err = self.record(self.work)
        self.assertEqual(code, 0, err)
        with open(self.files()[1], encoding="utf-8") as f:
            raw = f.read()
        for secret in (self.d, self.url, "127.0.0.1", KEY, os.path.expanduser("~")):
            self.assertNotIn(secret, raw)
        for line in (line for page in PAGES for line in page):
            self.assertNotIn(line, raw)
        # The draft and the checked file stay in the local work folder, not beside the candidates.
        self.assertEqual(sorted(os.listdir(self.out)), ["demo-book.candidates.jsonl", "demo-book.run.json"])
        self.assertTrue(os.path.exists(os.path.join(self.work, "demo-book.formulas.draft.jsonl")))

    def test_refuses_the_same_model_and_writes_nothing(self):
        write_intake(self.work)
        code, err = self.record(self.work, "local")
        self.assertEqual(code, 2, err)
        self.assertIn("another model", err)
        self.assertFalse(os.path.exists(self.out))

    def test_a_run_where_nothing_passes_exits_1_and_fails_the_check(self):
        write_intake(self.work)
        code, err = self.record(self.work, "drop")
        self.assertEqual(code, 1, err)
        self.assertEqual(self.run_record()["candidates"]["records"], 0)
        self.assertIn("demo-book.candidates.jsonl: no record passed", record.check_run(self.files()[1], None))

    def test_backend_down_in_verify_writes_nothing(self):
        write_intake(self.work)
        code, err = self.record(self.work, "bad")
        self.assertEqual(code, 2, err)
        self.assertFalse(os.path.exists(self.out))

    def test_candidates_that_fail_the_second_audit_exit_2_and_write_nothing(self):
        # The written candidates are audited again on their own; when that finds a fault the run exits 2,
        # and exit 2 means nothing is left in the out folder (README, decisions file).
        write_intake(self.work)
        real, calls = audit.run, []

        def second_audit_faults(path, work, refs):
            calls.append(path)
            findings, stats, passed = real(path, work, refs)
            if len(calls) == 2:
                findings = [audit.Finding(1, "format", "id", "forced fault")]
            return findings, stats, passed

        with mock.patch.object(record.audit, "run", side_effect=second_audit_faults):
            code, err = self.record(self.work)
        self.assertEqual(code, 2, err)
        self.assertEqual(len(calls), 2)
        self.assertIn("nothing kept", err)
        self.assertEqual(os.listdir(self.out), [])

    @unittest.skipUnless(HAVE_POPPLER, "needs pdftotext and pdfinfo")
    def test_from_a_pdf_records_the_intake_command_with_placeholders(self):
        pdf = os.path.join(self.d, "book.pdf")
        make_pdf(pdf)
        code, err = self.record(pdf, "check", "--name", "demo-book", "--doc", "Demo book of shop geometry",
                                "--ocr", "never", "--work", self.work)
        self.assertEqual(code, 0, err)
        rec = self.run_record()
        self.assertTrue(rec["commands"][0].startswith("formulas-extract intake '<pdf>' --name demo-book"))
        self.assertNotIn("book.pdf", json.dumps(rec))
        self.assertEqual(record.check_run(self.files()[1], None), [])


class TestCheckRun(RecordBase):
    """check_run refuses a committed run that is not clean."""

    def setUp(self):
        super().setUp()
        write_intake(self.work)
        code, err = self.record(self.work)
        self.assertEqual(code, 0, err)
        self.cand, self.run_f = self.files()

    def rewrite_run(self, change) -> list[str]:
        rec = self.run_record()
        change(rec)
        with open(self.run_f, "w", encoding="utf-8") as f:
            json.dump(rec, f)
        return record.check_run(self.run_f, None)

    def test_private_path_or_url_in_the_run_record(self):
        self.assertTrue(self.rewrite_run(lambda r: r["commands"].append("intake /Users/someone/book.pdf")))
        self.assertTrue(self.rewrite_run(lambda r: r.update(extractor="m@http://10.0.0.5:8000/v1")))

    def test_same_model_or_wrong_counts(self):
        self.assertIn("run record: extractor and verifier are the same model",
                      self.rewrite_run(lambda r: r.update(verifier="fake-model@other")))
        problems = self.rewrite_run(lambda r: r["candidates"].update(records=3))
        self.assertTrue(any("the run record says 3" in p for p in problems), problems)

    def test_audit_without_page_text(self):
        problems = self.rewrite_run(lambda r: r["counts"]["audit"].update(wording_checked=False))
        self.assertTrue(any("without the page text" in p for p in problems), problems)

    def test_a_candidate_that_is_still_a_draft(self):
        with open(self.cand, encoding="utf-8") as f:
            recs = [json.loads(line) for line in f]
        recs[0]["draft"] = {"extractor": "fake-model@local", "date": "d", "verified": "no"}
        with open(self.cand, "w", encoding="utf-8") as f:
            f.write("".join(json.dumps(r) + "\n" for r in recs))
        self.assertTrue(any(": verify draft:" in p for p in record.check_run(self.run_f, None)))


class TestCommittedRuns(unittest.TestCase):
    """Every recorded run committed under tests/golden/runs/ (CamCraftLabs#187) is clean without the document:
    its candidates pass the audit's format, source, private and verify checks, its counts agree, and it was
    verified by another model with the page text at hand. A missing or empty runs folder fails the test:
    CI must always check a committed run (the review of PR #217 left this open for the run that lands now)."""

    def test_committed_runs(self):
        refs = audit.ref_ids(os.path.join(REPO, "data", "refs", "refs.jsonl"))
        run_files = sorted(glob.glob(os.path.join(RUNS, "*" + record.RUN_SUFFIX)))
        self.assertTrue(run_files, f"no recorded runs under {RUNS}")
        for run_f in run_files:
            with self.subTest(run=os.path.basename(run_f)):
                self.assertEqual(record.check_run(run_f, refs), [])


if __name__ == "__main__":
    unittest.main()
