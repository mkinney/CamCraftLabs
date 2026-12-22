"""Program identity regressions from our own #663 shell harness list contract."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class ProgramPathTests(unittest.TestCase):
    def test_whitespace_in_paths_does_not_select_another_program(self):
        for name in (" part.nc", "part.nc ", "\tpart.nc\t", " #part.nc ", " \t "):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                canon = root / "canon"
                pc = root / "postcheck"
                canon.mkdir()
                pc.mkdir()
                (root / name).write_text("G1 X1\n")
                (canon / (name + ".canon")).write_text("test interpreter error\nG1 X1\n")
                (pc / (name + ".json")).write_text(json.dumps({"findings": [{
                    "line": 1, "severity": "error", "check": "test", "message": "test fault",
                }]}))
                # A stripped name may really exist and produce an apparently clean
                # comparison. The CLI must compare the selected program instead.
                if name.strip():
                    (root / name.strip()).write_text("M2\n")
                    (canon / (name.strip() + ".canon")).write_text("executing\n")
                    (pc / (name.strip() + ".json")).write_text('{"findings": []}')
                listing = root / "list.txt"
                listing.write_text("# comment\n\n" + name)  # Also exercise no final newline.
                result = subprocess.run(
                    [sys.executable, "-I", str(SCRIPT), str(root), str(listing),
                     str(canon), str(pc)],
                    capture_output=True, text=True, check=False,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                results = json.loads((pc / "compare.json").read_text())["results"]
                self.assertEqual(len(results), 1)
                self.assertEqual(results[0]["program"], name)
                self.assertEqual(results[0]["rs274_errors"], 1)
                self.assertEqual(results[0]["postcheck_errors"], 1)
                self.assertEqual([f["line"] for f in results[0]["both"]], [1])
                self.assertIn("rs274 1 errors, postcheck 1", result.stdout)


if __name__ == "__main__":
    unittest.main()
