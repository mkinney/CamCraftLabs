"""The Russian guide keeps the word decisions of its meaning reads, also in segments that a later run adds
(CamCraftLabs#768, the reviews of #1249). The decisions are in pilot/docs-full/ru/REPORT.md.

Provenance: our own tests, on our own translation memory.
"""

import json
import re
import unittest
from pathlib import Path

RU = Path(__file__).resolve().parents[2] / "pilot" / "docs-full"

# (what went wrong, the English text has this, the Russian text must not have this, but must have this)
DECISIONS = (
    ("a blocked post is not a delayed post",
     r"\bpost (?:is|are) (?:not )?held\b|\bhold(?:s|ing)? the post\b|\bis held with its distance\b", r"задерж", ""),
    ("a lead is подвод / отвод, врезание is the plunge",
     r"^Lead in/out|Lead arc radius$", r"врезани", r"подвод"),
    ("a clearance height or plane is безопасная высота / плоскость, not a distance",
     r"\bclearance (?:height|plane)", r"(?:высот|плоскост)\w* безопасного расстояния", ""),
    ("the option Flat clearing keeps its name", r"\bFlat clearing\b", "", r"Flat clearing"),
    ("the depth of a hole is compared with the cutting length, not with grooves",
     r"\bdeeper than the flute\b", r"глубже длины режущих канавок", ""),
    ("a drafted post is a предварительная версия, черновой is the word for roughing",
     r"\(808D and 801T, drafted", r"чернов", ""),
)

# The record of the reads that made these decisions, and of each run of the pipeline.
REPORT = ("## Read 3", "## Read 4", "## Corrections after the reviews (2026-12-24)", "`8384d13d6b`", "`41717ed7a4`")


def records() -> list[dict]:
    return [json.loads(line) for f in sorted((RU / "memory" / "ru").glob("*.jsonl"))
            for line in f.read_text(encoding="utf-8").splitlines()]


class RussianWordTests(unittest.TestCase):
    def test_each_segment_keeps_the_decisions(self):
        found = records()
        for what, english, bad, good in DECISIONS:
            of = [r for r in found if re.search(english, r["source"])]
            self.assertTrue(of, f"no segment for: {what}")
            for r in of:
                with self.subTest(what=what, segment=r["hash"]):
                    if bad:
                        self.assertNotRegex(r["text"].lower(), bad)
                    self.assertRegex(r["text"], re.compile(good, re.I))

    def test_the_report_keeps_the_earlier_runs(self):
        text = (RU / "ru" / "REPORT.md").read_text(encoding="utf-8")
        for part in REPORT:
            with self.subTest(part=part):
                self.assertIn(part, text)


if __name__ == "__main__":
    unittest.main()
