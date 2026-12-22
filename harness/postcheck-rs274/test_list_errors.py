"""List-input failures from our own comparison CLI contract (CamCraftLabs#663)."""

from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class ListErrorTests(unittest.TestCase):
    def test_unreadable_lists_preserve_reports(self):
        for kind in ("missing", "directory", "invalid-utf8"):
            for existing in (False, True):
                with self.subTest(kind=kind, existing=existing), tempfile.TemporaryDirectory() as tmp:
                    root = Path(tmp)
                    listing = root / "programs.txt"
                    if kind == "directory":
                        listing.mkdir()
                    elif kind == "invalid-utf8":
                        listing.write_bytes(b"part.nc\n\xff\n")
                    output = root / "output"
                    report = output / "compare.json"
                    old = b'previous report\n'
                    if existing:
                        output.mkdir()
                        report.write_bytes(old)
                    run = subprocess.run(
                        [sys.executable, "-I", str(SCRIPT), str(root), str(listing),
                         str(root / "canon"), str(output)],
                        capture_output=True, text=True, check=False,
                    )
                    self.assertEqual(run.returncode, 2, run.stderr)
                    self.assertIn("cannot read program list", run.stderr)
                    self.assertIn(str(listing), run.stderr)
                    self.assertNotIn("Traceback", run.stderr)
                    self.assertEqual(run.stdout, "")
                    if kind == "invalid-utf8":
                        self.assertEqual(listing.read_bytes(), b"part.nc\n\xff\n")
                        self.assertIn("UTF-8", run.stderr)
                    if existing:
                        self.assertEqual(report.read_bytes(), old)
                    else:
                        self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
