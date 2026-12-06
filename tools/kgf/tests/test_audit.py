"""Tests: the audit checks (wording, clean room, private data). Provenance: our own tests."""

from __future__ import annotations

import json
import os
import tempfile
import unittest

from kgf import adapter, audit, intake
from kgf.facts import Fact


def fact(**kw) -> Fact:
    base = dict(control="demo-1", subject="G83 Q", predicate="word_meaning", object="depth per peck", page=1,
                extractor="m@x", verified="yes")
    base.update(kw)
    return Fact(**base)


class TestAudit(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        # A hand-made intake folder: no PDF tools needed for the audit tests.
        self.work = os.path.join(self.tmp.name, "work")
        os.makedirs(os.path.join(self.work, "pages"))
        with open(os.path.join(self.work, intake.INTAKE_FILE), "w", encoding="utf-8") as f:
            json.dump({"control": "demo-1", "pages": 2}, f)
        with open(intake.page_path(self.work, 1), "w", encoding="utf-8") as f:
            f.write("The Q word gives the depth of each peck as an incre-\nmental positive value.\n")
        with open(intake.page_path(self.work, 2), "w", encoding="utf-8") as f:
            f.write("Nothing here.\n")
        self.path = os.path.join(self.tmp.name, "f.jsonl")

    def audit(self, *fs, env=None):
        adapter.write_jsonl(self.path, fs)
        return audit.run(self.path, self.work, env=env or {})

    def checks(self, findings):
        return sorted({f.check for f in findings})

    def test_clean_fact_passes(self):
        findings, stats, passed = self.audit(fact(note="incremental, always positive"))
        self.assertEqual((findings, stats["passed"], len(passed)), ([], 1, 1))

    def test_eight_copied_words_flagged(self):
        # "the depth of each peck as an incremental" = 8 words in page order (across the hyphenated break)
        findings, _, passed = self.audit(fact(note="The depth of each peck as an incremental value"))
        self.assertEqual(self.checks(findings), ["wording"])
        self.assertEqual(findings[0].field, "note")
        self.assertNotIn("peck as an", findings[0].detail)  # the copied run is never printed in full
        self.assertEqual(passed, [])

    def test_seven_copied_words_pass(self):
        findings, _, _ = self.audit(fact(note="the depth of each peck as an"))
        self.assertEqual(findings, [])

    def test_neighbour_page_counts(self):
        findings, _, _ = self.audit(fact(page=2, note="gives the depth of each peck as an incremental"))
        self.assertEqual(self.checks(findings), ["wording"])

    def test_cleanroom(self):
        for text in ("see the Renishaw cycle", "a probing macro sets #100", "call G65 P9810 first",
                     "the Fusion 360 post does this", "edit the .cps file", "Mastercam outputs it"):
            findings, _, _ = self.audit(fact(note=text))
            self.assertIn("cleanroom", self.checks(findings), text)

    def test_cleanroom_allows_plain_control_facts(self):
        findings, _, _ = self.audit(fact(subject="G65", predicate="note", object="calls a macro program"),
                                    fact(subject="G31", predicate="is_a", object="skip function"))
        self.assertEqual(findings, [])

    def test_private(self):
        for text in ("ask someone@example.org", "file at /Users/someone/manuals", "host shop-pc.local",
                     "server 192.168.1.20", "sk-abcdefghijklmnopqrstuv"):
            findings, _, _ = self.audit(fact(note=text))
            self.assertIn("private", self.checks(findings), text)

    def test_private_in_provenance(self):
        findings, _, _ = self.audit(fact(extractor="model@/home/someone/server"))
        self.assertEqual(findings[0].field, "(line)")

    def test_configured_key_flagged(self):
        findings, _, _ = self.audit(fact(note="token Zq9Zq9Zq9Zq9"), env={"KGF_API_API_KEY": "Zq9Zq9Zq9Zq9"})
        self.assertTrue(any(f.detail == "a kgf API key" for f in findings))

    def test_bad_format(self):
        with open(self.path, "w", encoding="utf-8") as f:
            f.write('{"format": "nope"}\n')
        findings, _, _ = audit.run(self.path, self.work, env={})
        self.assertEqual(self.checks(findings), ["format"])

    def test_without_pages_wording_not_checked(self):
        adapter.write_jsonl(self.path, [fact(note="The depth of each peck as an incremental value")])
        findings, stats, _ = audit.run(self.path, None, env={})
        self.assertEqual((findings, stats["wording_checked"]), ([], False))


if __name__ == "__main__":
    unittest.main()
