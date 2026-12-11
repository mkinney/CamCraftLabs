"""The review-card/review-tui status documents name the follow-up, not #31 (CamCraftLabs#135).

    python3 -I -m unittest discover -s scripts/site -p 'test_*.py'

Provenance: our own test. The root README, docs/review-tui.md and the real-run
README are the proposal's status documents; they must say what the tool does now
and name CamCraftLabs#135/#184 for the work this issue picked up. No network.
"""

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

from test_readme_live import readme_states  # noqa: E402


def section(text: str, heading: str, next_heading: str | None = None) -> str:
    """The text from `heading` up to the next heading, or the end of `text`."""
    start = text.index(heading)
    end = text.find(next_heading, start + len(heading)) if next_heading else -1
    if end < 0:
        end = len(text)
    return text[start:end]


class ReviewTuiStatusTests(unittest.TestCase):
    def setUp(self):
        self.readme = (ROOT / "README.md").read_text(encoding="utf-8")
        self.docs = (ROOT / "docs" / "review-tui.md").read_text(encoding="utf-8")
        self.real_run = (
            ROOT / "crates" / "review-tui" / "tests" / "fixtures" / "real-run" / "README.md"
        ).read_text(encoding="utf-8")

    def test_root_readme_row_names_the_followups_not_31(self):
        states = readme_states(self.readme)
        state = states["review-card, review-tui"]
        self.assertIn("CamCraftLabs#135", state)
        self.assertIn("CamCraftLabs#184", state)
        self.assertNotIn("CamCraftLabs#31", state)

    def test_root_readme_section_has_no_stale_remains_list(self):
        text = section(self.readme, "### review-card and review-tui", "### patch-id-check")
        self.assertIn("CamCraftLabs#135", text)
        self.assertIn("CamCraftLabs#184", text)
        self.assertNotIn("Remains:", text)
        self.assertNotIn("CamCraftLabs#31", text)

    def test_review_tui_docs_name_the_recorded_card_and_human_look(self):
        text = section(self.docs, "## Status and what remains")
        self.assertIn("CamCraftLabs#135", text)
        self.assertIn("CamCraftLabs#184", text)
        self.assertIn("first card", text)
        self.assertIn("check by eye", text)
        self.assertNotIn("CamCraftLabs#31", text)
        self.assertNotIn("found none that can", text)

    def test_real_run_readme_no_longer_claims_an_empty_set(self):
        self.assertIn("The set holds its first card", self.real_run)
        self.assertNotIn("Until cards are committed here", self.real_run)


if __name__ == "__main__":
    unittest.main()
