"""A later run of the docs translation keeps the records of the earlier ones, and their word decisions (CamCraftLabs#1315).

Provenance: our own tests, on our own reports and translation memory.
"""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FULL = ROOT / "pilot" / "docs-full"
RULES = ROOT / "tools" / "docs-i18n" / "rules.d"

# What the reports of the languages with a later run have to keep: the source commit of each run, and each record.
KEEPS = {
    "ru": ("`8384d13d6b`", "`41717ed7a4`", "## Read 3", "## Read 4", "## Corrections after the reviews (2026-12-24)",
           "## Second run (2026-12-24)"),
    "it": ("`8384d13d6b`", "`97e7fdadf5`", "## Read 3", "## Read 4", "## Second run (2026-12-24)"),
    "ko": ("`8384d13d6b`", "`97e7fdadf5`", "`e2ef5d822b`", "## Read 3", "## Corrections after the reviews",
           "## Second run (2026-12-24)", "## Third run (2026-12-25)"),
    "pl": ("`8384d13d6b`", "`c39e07785e`", "## Read 3", "## Second run (2026-12-25)"),
    "pt-BR": ("`8384d13d6b`", "`c39e07785e`", "## Read 3", "## Second run (2026-12-25)"),
}

# Their only run had no third read, and the report says so. A language leaves this list with its third read.
NO_THIRD_READ = {"ar", "fi", "ka", "sr"}

# (language, the decision, the English text has this, the translation must not have this)
DECISIONS = (
    ("it", "a clearance height or plane is not a distance", r"\bclearance (?:height|plane)",
     r"(?:altezza|piano|raggio) della distanza di sicurezza"),
    ("it", "an exit point is not an extraction", r"\bexit (?:point|ray)", r"(?:punto|semiretta) di estrazione"),
    ("ko", "after a punctuation mark, a closing ** directly before a Korean letter is not bold", r"…\*\*", r"…\*\*[가-힣]"),
    ("pt-BR", "the tool lead angle has one name", r"\*\*Tool lead angle\*\*", r"ângulo de (?:ataque|avanço)"),
    ("pt-BR", "a new setup is not a new workholding", r"\bnew setup\b", r"nova fixação da peça"),
)


def languages() -> list[str]:
    return sorted(f.parent.name for f in FULL.glob("*/REPORT.md"))


def report(lang: str) -> str:
    return (FULL / lang / "REPORT.md").read_text(encoding="utf-8")


class ReportTests(unittest.TestCase):
    def test_each_language_has_its_word_decisions_in_the_rules(self):
        self.assertIn("ru", languages())
        for lang in languages():
            with self.subTest(lang=lang):
                self.assertTrue((RULES / f"{lang}.md").is_file(), "the next run gets no word decision")

    def test_each_report_still_has_its_third_read(self):
        # The report that a run writes has no such section, so one that replaced the older records fails here.
        for lang in languages():
            with self.subTest(lang=lang):
                want = r"^Third meaning read: no\." if lang in NO_THIRD_READ else r"^## Read 3\b"
                self.assertTrue(re.search(want, report(lang), re.M), "the records of the earlier reads are gone")

    def test_a_report_keeps_each_run(self):
        for lang, parts in KEEPS.items():
            text = report(lang)
            for part in parts:
                with self.subTest(lang=lang, part=part):
                    self.assertTrue(part in text)

    def test_the_later_segments_keep_the_decisions(self):
        for lang, what, english, bad in DECISIONS:
            found = [json.loads(line) for f in sorted((FULL / "memory" / lang).glob("*.jsonl"))
                     for line in f.read_text(encoding="utf-8").splitlines()]
            of = [r for r in found if re.search(english, r["source"])]
            self.assertTrue(of, f"no segment for: {what}")
            for r in of:
                with self.subTest(lang=lang, what=what, segment=r["hash"]):
                    self.assertNotRegex(r["text"], bad)


if __name__ == "__main__":
    unittest.main()
