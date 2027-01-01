"""A paragraph that a reader broke into lines (CamCraftLabs#1721) on the site: one segment, one flag, and the lines are shown.

Provenance: our own tests.
"""

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_full_lib as fl  # noqa: E402
import docs_md  # noqa: E402
import docs_report as dr  # noqa: E402

LINES = "Lies **Datei** zuerst.\n\nDann:\\\nEins.\\\nZwei."
RECORD = {"hash": "0123456789abcdef", "source": "x", "text": LINES.replace("Datei", "File"), "reviewed": True}


class ReaderLinesTests(unittest.TestCase):
    def test_the_lines_are_one_reviewed_segment_with_one_flag(self):
        links = dr.Links(fl.FullPage("de", "site", "a.md", ""), f"# Titel\n\n{LINES}\n\nEnde.\n", [RECORD], elsewhere=True)
        self.assertEqual(links.segments, {"Titel": False, RECORD["hash"]: True, "Ende.": False})
        self.assertEqual(len(links.links), 1)
        html = docs_md.Renderer(lambda *a: None, lambda *a: "").render(links.text)
        self.assertRegex(html, r"<p>Lies <strong>Datei</strong> zuerst\.</p>\n<p>Dann:<br>\s*Eins\.<br>\s*Zwei\.[^<]</p>")


if __name__ == "__main__":
    unittest.main()
