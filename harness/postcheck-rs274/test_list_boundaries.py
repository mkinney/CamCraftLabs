"""LF list-boundary regressions from our own shell harness contract (#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


class ListBoundaryTests(unittest.TestCase):
    def test_only_lf_separates_selected_paths(self):
        for separator in ("\r", "\v", "\f", "\x85", "\u2028", "\u2029"):
            for final_lf in (False, True):
                with self.subTest(separator=separator, final_lf=final_lf):
                    with tempfile.TemporaryDirectory() as folder:
                        root = Path(folder)
                        canon, pc = root / "canon", root / "postcheck"
                        canon.mkdir()
                        pc.mkdir()
                        name = "part" + separator + ".nc"
                        (root / name).write_text("M2\n")
                        (canon / (name + ".canon")).write_text("executing\n")
                        (pc / (name + ".json")).write_text('{"findings": []}')
                        listing = root / "list.txt"
                        listing.write_bytes(("# comment\n\n" + name +
                                             ("\n" if final_lf else "")).encode())
                        result = subprocess.run(
                            [sys.executable, "-I", str(Path(__file__).with_name("compare.py")),
                             str(root), str(listing), str(canon), str(pc)],
                            capture_output=True, text=True,
                        )
                        self.assertEqual(result.returncode, 0, result.stderr)
                        rows = json.loads((pc / "compare.json").read_text())["results"]
                        self.assertEqual([row["program"] for row in rows], [name])
                        self.assertEqual(rows[0]["rs274_errors"], 0)


if __name__ == "__main__":
    unittest.main()
