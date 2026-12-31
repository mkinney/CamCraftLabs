"""One word for the state of the support page in all places (CamCraftLabs#1615). Provenance: our own test; no network.

    python3 -I -m unittest discover -s scripts/site -p 'test_support_word.py'
"""

import re
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))

import build_site as bs  # noqa: E402
import tool_registry  # noqa: E402


class SupportWordTests(unittest.TestCase):
    def test_registry_readme_page_and_docs_say_the_same_word(self):
        registry = tool_registry.load()
        word = next(t["state"] for t in registry["tool"] if t["id"] == "support")
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        states = {bs.plain(c[0]): c[2] for c in bs.readme_table(readme) if len(c) >= 3}
        for row in ("support-tiers", "support-status"):
            self.assertEqual(states[row], word)
        self.assertIn(f"**{word}**", readme)  # the word is explained above the table
        page = (ROOT / "support" / "build_page.py").read_text(encoding="utf-8")
        self.assertRegex(page, rf"<title>[^<]*\({word}\)</title>")
        for name in ("support-tiers.md", "support-status.md"):
            self.assertRegex((ROOT / "docs" / name).read_text(encoding="utf-8").splitlines()[0], rf"\({word}\)$")
        entry = next(e for e in bs.compute_entries(readme, registry, {}) if e["id"] == "support")
        self.assertEqual(entry["status"], word)  # and status/, whatever its issues say

    def test_open_limits_link_only_issue_162(self):
        """The links went to closed issues once; the sentence stands without them, but for #162, open on 2026-12-31.
        This does not ask GitHub: when #162 closes, it stays green. Take the link out of the README then, and change
        the list here to [] in the same pull request."""
        line = next(x for x in (ROOT / "README.md").read_text(encoding="utf-8").splitlines() if x.startswith("Open limits:"))
        self.assertEqual(re.findall(r"/issues/(\d+)", line), ["162"])


if __name__ == "__main__":
    unittest.main()
