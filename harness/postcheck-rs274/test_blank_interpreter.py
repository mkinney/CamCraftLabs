"""Blank-evidence regressions from our synthetic comparison CLI cases (#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class BlankInterpreterTests(unittest.TestCase):
    def test_blank_output_refused_before_publishing_any_comparison(self):
        for blank in (b"", b"\n", b" \t\r\n\n", "\u2003\n".encode()):
            for existing in (False, True):
                for findings in ([], [{"severity": "error", "line": 1,
                                       "check": "test", "message": "fault"}]):
                    with self.subTest(blank=blank, existing=existing, findings=findings):
                        with tempfile.TemporaryDirectory() as folder:
                            root = Path(folder)
                            canon, pc = root / "canon", root / "postcheck"
                            canon.mkdir()
                            pc.mkdir()
                            listing = root / "list.txt"
                            listing.write_text("first.nc\nlast.nc\n")
                            for name in ("first.nc", "last.nc"):
                                (root / name).write_text("G0 X0\n")
                                (canon / (name + ".canon")).write_text("executing\n")
                                (pc / (name + ".json")).write_text(
                                    json.dumps({"findings": findings}))
                            bad = canon / "last.nc.canon"
                            bad.write_bytes(blank)
                            output = pc / "compare.json"
                            previous = b'{"results":[{"program":"previous.nc"}]}\n'
                            if existing:
                                output.write_bytes(previous)
                            inputs = {p: p.read_bytes() for p in root.rglob("*")
                                      if p.is_file() and p != output}
                            run = subprocess.run(
                                [sys.executable, "-I", str(SCRIPT), str(root),
                                 str(listing), str(canon), str(pc)],
                                capture_output=True, text=True, check=False,
                            )
                            self.assertEqual(run.returncode, 2, run.stdout + run.stderr)
                            self.assertIn(f"invalid rs274 output {bad}: empty evidence",
                                          run.stderr)
                            self.assertNotIn("Traceback", run.stderr)
                            self.assertEqual(run.stdout, "")
                            for path, data in inputs.items():
                                self.assertEqual(path.read_bytes(), data)
                            if existing:
                                self.assertEqual(output.read_bytes(), previous)
                            else:
                                self.assertFalse(output.exists())


if __name__ == "__main__":
    unittest.main()
