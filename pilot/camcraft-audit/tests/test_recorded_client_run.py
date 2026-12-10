"""The committed client record (results/camcraft-client.{json,txt}, CamCraftLabs#19)
against the guide: the run passed, the guide names the commit the record was
made on, every finding carries its citation, the summary is the summary of
the record, and no local path is in either file."""

import json
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import run_camcraft_client as rcc  # noqa: E402  (the driver's own directory)

PILOT = os.path.join(HERE, "..")
RESULTS = os.path.join(PILOT, "results")
GUIDE = os.path.join(PILOT, "..", "..", "docs", "camcraft-audit.md")
# The guide's sentence that names the record's commit.
MADE_ON = re.compile(r"camcraft-client\.\{json,txt\}`, made on CamCraft main `([0-9a-f]{7,40})`")


def read(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


class RecordedClientRunTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.json_text = read(os.path.join(RESULTS, "camcraft-client.json"))
        cls.txt = read(os.path.join(RESULTS, "camcraft-client.txt"))
        cls.record = json.loads(cls.json_text)
        cls.guide = read(GUIDE)

    def test_the_run_passed_every_gate(self):
        self.assertIsNone(rcc.failed(self.record))
        self.assertTrue(self.record["calls"])

    def test_the_guide_names_the_commit_of_the_record(self):
        named = MADE_ON.findall(self.guide)
        self.assertEqual(len(named), 1, "the guide names the record's commit once")
        self.assertTrue(self.record["camcraft_commit"].startswith(named[0]),
                        f"guide says {named[0]}, record is {self.record['camcraft_commit']}")

    def test_every_finding_cites_a_document_and_a_page(self):
        findings = [f for c in self.record["calls"] for f in c["result"]["findings"]]
        self.assertTrue(findings, "the record carries findings to cite")
        for f in findings:
            self.assertTrue(f.get("source"), f)
            self.assertIsNotNone(f.get("page"), f)

    def test_the_summary_is_the_summary_of_the_record(self):
        self.assertEqual(self.txt, rcc.summary(self.record))

    def test_no_absolute_path_in_the_record_or_the_summary(self):
        for body in (self.json_text, self.txt):
            self.assertEqual(rcc.ABS_PATH.findall(body), [])


if __name__ == "__main__":
    unittest.main()
