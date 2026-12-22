"""Empty-selection regressions from our own comparison CLI contract (CamCraftLabs#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class EmptySelectionTests(unittest.TestCase):
    def test_empty_selection_refused_without_creating_or_replacing_report(self):
        for text in ("", "\n\n", "# no programs\n", "# heading\n\n# end"):
            for existing in (False, True):
                with self.subTest(text=text, existing=existing), tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    listing = root / "programs.txt"
                    listing.write_text(text)
                    output = root / "output"
                    report = output / "compare.json"
                    old = b'{"results": [{"program": "previous.nc"}]}\n'
                    if existing:
                        output.mkdir()
                        report.write_bytes(old)
                    run = subprocess.run(
                        [sys.executable, "-I", str(SCRIPT), str(root), str(listing),
                         str(root / "canon"), str(output)],
                        capture_output=True, text=True, check=False,
                    )
                    self.assertEqual(run.returncode, 2, run.stderr)
                    self.assertIn("no programs selected", run.stderr)
                    self.assertEqual(run.stdout, "")
                    self.assertEqual(listing.read_text(), text)
                    if existing:
                        self.assertEqual(report.read_bytes(), old)
                    else:
                        self.assertFalse(output.exists())

    def test_one_program_still_compares_successfully(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "part.nc").write_text("G0 X0\n")
            listing = root / "programs.txt"
            listing.write_text("# heading\n\npart.nc")
            canon = root / "canon"
            output = root / "output"
            canon.mkdir()
            output.mkdir()
            (canon / "part.nc.canon").write_text("executing\n")
            (output / "part.nc.json").write_text('{"findings": []}')
            run = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), str(root), str(listing),
                 str(canon), str(output)], capture_output=True, text=True, check=False,
            )
            self.assertEqual(run.returncode, 0, run.stderr)
            results = json.loads((output / "compare.json").read_text())["results"]
            self.assertEqual([r["program"] for r in results], ["part.nc"])


if __name__ == "__main__":
    unittest.main()
