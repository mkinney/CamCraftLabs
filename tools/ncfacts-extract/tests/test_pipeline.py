"""Tests: intake, extract and verify on the synthetic two-page manual. Provenance: our own tests."""

from __future__ import annotations

import json
import os
import shutil
import tempfile
import unittest

from ncfacts_extract import adapter, extract, facts, intake, verify
from ncfacts_extract.backend import BackendError, parse_json
from tests.helpers import HAVE_POPPLER, fake_extractor, fake_verifier, make_pdf


def quiet(*_a) -> None:
    pass


def raises(_system: str, _user: str) -> str:
    raise BackendError("backend bad: request failed (HTTP 500)")


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.pdf = os.path.join(self.tmp.name, "demo.pdf")
        make_pdf(self.pdf)
        self.work = os.path.join(self.tmp.name, "work")


@unittest.skipUnless(HAVE_POPPLER, "needs pdftotext and pdfinfo (poppler)")
class TestIntakeExtractVerify(Base):
    def setUp(self):
        super().setUp()
        self.info = intake.run(self.pdf, self.work, "demo-1", doc="DEMO-1 notes", edition="A", ocr="never", log=quiet)

    def test_intake_pages(self):
        self.assertEqual(self.info["pages"], 2)
        self.assertEqual(self.info["blank_after_ocr"], 0)
        self.assertEqual(self.info["file_name"], "demo.pdf")
        self.assertNotIn(self.tmp.name, json.dumps(self.info))  # no local path in intake.json
        self.assertIn("peck drilling", intake.read_page(self.work, 1))
        self.assertIn("dwell", intake.read_page(self.work, 2))

    def test_extract(self):
        fs, stats = extract.run(self.work, fake_extractor(), log=quiet)
        self.assertEqual(stats["pages"], 2)
        self.assertEqual(len(fs), 7)  # one bad predicate rejected
        self.assertEqual(stats["rejected"], {"unknown predicate 'not_a_predicate'": 1})
        self.assertTrue(all(f.verified == "no" and f.extractor == "fake-a@test" and f.doc == "DEMO-1 notes"
                            for f in fs))
        self.assertEqual({f.page for f in fs}, {1, 2})

    def test_extract_page_range(self):
        fs, stats = extract.run(self.work, fake_extractor(), pages="2", log=quiet)
        self.assertEqual(stats["pages"], 1)
        self.assertTrue(all(f.page == 2 for f in fs))

    def test_verify_verdicts(self):
        fs, _ = extract.run(self.work, fake_extractor(), log=quiet)

        def rule(f):
            if f["subject"] == "G80":
                return {"verdict": "drop"}
            if f["predicate"] == "in_modal_group":
                return {"verdict": "fixed", "fix": {"object": "9"}}
            if f["predicate"] == "unit_of":
                return {"verdict": "yes", "too_close": True}  # copied, no reworded note -> dropped
            if f["predicate"] == "alarm_if":
                return {"verdict": "fixed", "fix": {"page": 5}}  # not a neighbouring page -> dropped
            return {"verdict": "yes"}
        out, stats = verify.run(self.work, fs, fake_verifier(rule=rule), log=quiet)
        self.assertEqual(stats["in"], 7)
        self.assertEqual(stats["out"], 4)
        by = {(f.subject, f.predicate): f for f in out}
        self.assertEqual(by[("G83", "in_modal_group")].object, "9")
        self.assertEqual(by[("G83", "in_modal_group")].verified, "fixed")
        self.assertEqual(by[("G83", "is_a")].verified, "yes")
        self.assertEqual(by[("G83", "is_a")].verifier, "fake-b@test")
        self.assertNotIn(("G80", "cancels"), by)

    def test_verify_refuses_same_model(self):
        fs, _ = extract.run(self.work, fake_extractor("m1@local"), log=quiet)
        with self.assertRaises(BackendError):
            verify.run(self.work, fs, fake_verifier("m1@other"), log=quiet)
        out, _ = verify.run(self.work, fs, fake_verifier("m1@other"), allow_same_model=True, log=quiet)
        self.assertTrue(all(f.extra.get("verified_by_same_model") for f in out))

    def test_verify_backend_failure_drops_facts(self):
        fs, _ = extract.run(self.work, fake_extractor(), log=quiet)
        bad = fake_verifier()
        bad.answer = lambda s, u: "sorry, no JSON here"
        out, stats = verify.run(self.work, fs, bad, log=quiet)
        self.assertEqual(out, [])
        self.assertEqual(stats["unchecked"], 7)

    def test_verify_backend_raises_drops_facts(self):
        fs, _ = extract.run(self.work, fake_extractor(), log=quiet)
        bad = fake_verifier()
        bad.answer = raises
        out, stats = verify.run(self.work, fs, bad, log=quiet)
        self.assertEqual((out, stats["unchecked"], stats["out"]), ([], 7, 0))

    def test_extract_backend_raises_counts_failed_pages(self):
        bad = fake_extractor()
        bad.answer = raises
        fs, stats = extract.run(self.work, bad, log=quiet)
        self.assertEqual((fs, stats["failed_pages"], stats["pages"]), ([], 2, 2))

    def test_intake_writes_reading_order_text(self):
        self.assertIn("peck drilling", intake.read_page(self.work, 1, raw=True))


@unittest.skipUnless(HAVE_POPPLER and shutil.which("ocrmypdf") and shutil.which("qpdf"),
                     "needs ocrmypdf and qpdf (optional tools)")
class TestOcrSplit(Base):
    def test_ocr_in_parts_keeps_page_count(self):
        info = intake.run(self.pdf, self.work, "demo-1", ocr="always", split=1, log=quiet)
        self.assertEqual((info["pages"], info["ocr"]), (2, "ocrmypdf split 1"))
        self.assertIn("dwell", intake.read_page(self.work, 2))


class TestUnits(Base):
    def test_adapter_roundtrip(self):
        f = facts.Fact(control="demo-1", subject="G83", predicate="is_a", object="peck drilling cycle", page=1,
                       doc="D", edition="A", extractor="m@x", verified="yes", date="2026-12-06")
        p = os.path.join(self.tmp.name, "f.jsonl")
        self.assertEqual(adapter.write_jsonl(p, [f]), 1)
        self.assertEqual(list(adapter.read_jsonl(p)), [f])
        with open(p, encoding="utf-8") as fh:
            self.assertEqual(json.loads(fh.readline())["format"], adapter.RECORD_FORMAT)

    def test_adapter_rejects_unknown_format(self):
        with self.assertRaises(ValueError):
            adapter.from_record({"format": "other", "control": "x"})

    def test_from_model_checks(self):
        ok, why = facts.from_model({"subject": "F", "predicate": "limit", "object": 5}, "c", 3)
        self.assertEqual((ok.object, why), ("5", ""))
        self.assertEqual(facts.from_model({"subject": "F", "predicate": "limit", "object": "x", "page": 9}, "c", 3)[1],
                         "fact cites page 9 but was read from page 3")
        long_note = {"subject": "F", "predicate": "note", "object": "x", "note": "word " * 30}
        self.assertIn("note longer", facts.from_model(long_note, "c", 1)[1])
        long_subject = {"subject": "word " * 9, "predicate": "note", "object": "x"}
        self.assertIn("subject longer", facts.from_model(long_subject, "c", 1)[1])
        long_qualifier = {"subject": "G83", "qualifier": "word " * 9, "predicate": "note", "object": "x"}
        self.assertIn("qualifier longer", facts.from_model(long_qualifier, "c", 1)[1])
        ok8 = {"subject": "word " * 8, "qualifier": "word " * 8, "predicate": "note", "object": "x"}
        self.assertEqual(facts.from_model(ok8, "c", 1)[1], "")

    def test_parse_ranges(self):
        self.assertEqual(extract.parse_ranges("1-3,5", 9), [1, 2, 3, 5])
        self.assertEqual(extract.parse_ranges("", 2), [1, 2])
        for bad in ("0-2", "3-1", "x", "1-10"):
            with self.assertRaises(ValueError):
                extract.parse_ranges(bad, 9)

    def test_parse_json(self):
        self.assertEqual(parse_json('Here: {"facts": []} done'), {"facts": []})
        self.assertEqual(parse_json('```json\n[1]\n```'), [1])
        with self.assertRaises(BackendError):
            parse_json("nothing")

    def test_intake_requires_existing_file(self):
        with self.assertRaises(FileNotFoundError):
            intake.run(os.path.join(self.tmp.name, "missing.pdf"), self.work, "demo-1", log=quiet)


if __name__ == "__main__":
    unittest.main()
