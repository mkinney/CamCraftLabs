"""Tests: the adapter: ncfacts v0 records (the shareable file) and drafts (the local working file).

Provenance: our own tests; the v0 rules are docs/ncfacts.md and schema/ncfacts-v0.schema.json
(CamCraftLabs#2). The golden file is the adapter's own output: regenerate it with
`python3 tests/test_adapter.py --write-golden` after a deliberate change, and review the diff.
"""

from __future__ import annotations

import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))  # direct runs

from ncfacts_extract import adapter
from ncfacts_extract.facts import Fact

GOLDEN_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "golden")

# The demo-1 golden: four fixed facts (our own words about the invented test control), written
# once and kept byte-identical, so the Rust loader test (crates/ncfacts/tests/extract_bridge.rs)
# and this suite check the same bytes.
GOLDEN_FACTS = [
    Fact(control="demo-1", subject="G04 P", qualifier="", predicate="unit_of", object="ms",
         note="the dwell time travels in the P word", page=2, doc="DEMO-1 notes", edition="A",
         extractor="small-local@test", verified="yes", date="2026-12-06"),
    Fact(control="demo-1", subject="G80", qualifier="", predicate="cancels", object="canned cycle",
         page=1, doc="DEMO-1 notes", edition="A", extractor="small-local@test", verified="yes",
         date="2026-12-06"),
    Fact(control="demo-1", subject="G83", qualifier="", predicate="in_modal_group", object="9",
         page=1, doc="DEMO-1 notes", edition="A", extractor="small-local@test", verified="fixed",
         date="2026-12-06"),
    Fact(control="demo-1", subject="G83", qualifier="", predicate="is_a", object="peck drilling cycle",
         note="deep holes, drilled in steps", page=1, doc="DEMO-1 notes", edition="A",
         extractor="small-local@test", verified="yes", date="2026-12-06"),
]


def fact(**kw) -> Fact:
    base = dict(control="demo-1", subject="G83", predicate="is_a", object="peck drilling cycle", page=1,
                doc="DEMO-1 notes", extractor="m@x", verified="yes", date="2026-12-06")
    base.update(kw)
    return Fact(**base)


class TestV0(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = os.path.join(self.tmp.name, "f.jsonl")

    def test_roundtrip(self):
        f = fact(note="deep holes, drilled in steps")
        self.assertEqual(adapter.write_jsonl(self.path, [f]), 1)
        self.assertEqual(list(adapter.read_jsonl(self.path)), [f])
        with open(self.path, encoding="utf-8") as fh:
            rec = json.loads(fh.readline())
        self.assertNotIn("format", rec)  # a v0 record carries no format tag
        self.assertEqual((rec["source"], rec["pdf_page"], rec["extracted_at"]),
                         ("DEMO-1 notes", 1, "2026-12-06"))

    def test_fixed_maps_to_yes(self):
        adapter.write_jsonl(self.path, [fact(verified="fixed")])
        with open(self.path, encoding="utf-8") as fh:
            self.assertEqual(json.loads(fh.readline())["verified"], "yes")
        self.assertEqual(next(adapter.read_jsonl(self.path)).verified, "yes")

    def test_empty_note_and_edition_omitted(self):
        adapter.write_jsonl(self.path, [fact(note="", edition="")])
        with open(self.path, encoding="utf-8") as fh:
            rec = json.loads(fh.readline())
        self.assertNotIn("note", rec)
        self.assertNotIn("edition", rec)

    def test_written_sorted_and_deduplicated(self):
        a, b = fact(subject="G80", predicate="cancels", object="canned cycle"), fact(subject="G04 P")
        adapter.write_jsonl(self.path, [a, b, fact()])
        with open(self.path, encoding="utf-8") as fh:
            subjects = [json.loads(line)["subject"] for line in fh]
        self.assertEqual(subjects, ["G04 P", "G80", "G83"])
        with self.assertRaises(ValueError):  # the same claim twice
            adapter.write_jsonl(self.path, [fact(), fact()])

    def test_unverified_rejected(self):
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(verified="no")])

    def test_missing_source_rejected(self):
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(doc="")])

    def test_bad_date_rejected(self):
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(date="2026-02-31")])
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(date="2026-12-6")])

    def test_bad_control_and_predicate_rejected(self):
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(control="Demo.1")])
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(predicate="Is A")])

    def test_untrimmed_text_rejected(self):
        with self.assertRaises(ValueError):
            adapter.write_jsonl(self.path, [fact(note=" trailing space")])

    def test_unknown_field_rejected_on_read(self):
        with self.assertRaises(ValueError):
            adapter.from_record({"format": "ncfacts-extract-draft-1", "control": "x"})
        with self.assertRaises(ValueError):
            adapter.from_record({**json.loads(json.dumps(adapter.to_record(fact()))), "verifier": "v@x"})


class TestDraft(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = os.path.join(self.tmp.name, "d.jsonl")

    def test_roundtrip_keeps_verifier_and_extras(self):
        f = fact(verified="no", verifier="v@y", extra={"verified_by_same_model": True})
        self.assertEqual(adapter.write_draft(self.path, [f]), 1)
        self.assertEqual(list(adapter.read_draft(self.path)), [f])
        with open(self.path, encoding="utf-8") as fh:
            rec = json.loads(fh.readline())
        self.assertEqual(rec["format"], adapter.DRAFT_FORMAT)
        self.assertEqual((rec["provenance"]["verifier"], rec["extra"]), ("v@y", {"verified_by_same_model": True}))

    def test_draft_is_not_v0(self):
        adapter.write_draft(self.path, [fact(verified="no")])
        with self.assertRaises(ValueError):
            list(adapter.read_jsonl(self.path))
        self.assertEqual(len(list(adapter.read_any(self.path))), 1)

    def test_unknown_format_rejected(self):
        with self.assertRaises(ValueError):
            adapter.from_draft({"format": "other", "control": "x"})


class TestGolden(unittest.TestCase):
    def test_demo_golden_regenerates(self):
        path = os.path.join(GOLDEN_DIR, "demo-1.jsonl")
        with tempfile.TemporaryDirectory() as d:
            out = os.path.join(d, "demo-1.jsonl")
            adapter.write_jsonl(out, GOLDEN_FACTS)
            with open(out, "rb") as a, open(path, "rb") as b:
                self.assertEqual(a.read(), b.read(), "regenerate: python3 tests/test_adapter.py --write-golden")


def write_golden() -> int:
    os.makedirs(GOLDEN_DIR, exist_ok=True)
    adapter.write_jsonl(os.path.join(GOLDEN_DIR, "demo-1.jsonl"), GOLDEN_FACTS)
    print("wrote", os.path.join(GOLDEN_DIR, "demo-1.jsonl"))
    return 0


if __name__ == "__main__":
    if "--write-golden" in sys.argv:
        sys.exit(write_golden())
    unittest.main()
