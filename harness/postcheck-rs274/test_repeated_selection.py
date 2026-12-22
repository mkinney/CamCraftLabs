"""Saved comparison selection tests from our own CLI contract (CamCraftLabs#663)."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class RepeatedSelectionTests(unittest.TestCase):
    def test_each_literal_program_is_compared_once_in_first_seen_order(self):
        for ending in ("", "\n"):
            with self.subTest(ending=ending), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                canon, pc = root / "canon", root / "postcheck"
                canon.mkdir()
                pc.mkdir()
                # Leading/trailing spaces and case still distinguish literal names.
                names = ["second.nc", "part.nc", " part.nc", "part.nc ", "PART.nc"]
                for name in names:
                    (root / name).write_text("G1 X1\n")
                    (canon / (name + ".canon")).write_text("test error\nG1 X1\n")
                    (pc / (name + ".json")).write_text(json.dumps({"findings": [{
                        "line": 1, "severity": "error", "check": "test", "message": "test error",
                    }]}))
                listing = root / "programs.txt"
                text = "\n".join(["# programs", names[0], names[0], "", *names[1:],
                                    names[1], names[-1], "# end"]) + ending
                listing.write_text(text)
                run = subprocess.run(
                    [sys.executable, "-I", str(SCRIPT), str(root), str(listing), str(canon), str(pc)],
                    capture_output=True, text=True, check=False,
                )
                self.assertEqual(run.returncode, 0, run.stderr)
                results = json.loads((pc / "compare.json").read_text())["results"]
                self.assertEqual([r["program"] for r in results], names)
                self.assertEqual(run.stdout.count("== "), len(names))
                self.assertTrue(all(len(r["both"]) == 1 for r in results))
                self.assertEqual(listing.read_text(), text)

    def test_repeated_missing_program_has_one_missing_result_and_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "part.nc").write_text("G0 X0\n")
            listing = root / "programs.txt"
            listing.write_text("part.nc\npart.nc\n")
            pc = root / "postcheck"
            run = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), str(root), str(listing),
                 str(root / "canon"), str(pc)], capture_output=True, text=True, check=False,
            )
            self.assertEqual(run.returncode, 2, run.stderr)
            results = json.loads((pc / "compare.json").read_text())["results"]
            self.assertEqual(len(results), 1)
            self.assertEqual(results[0]["program"], "part.nc")
            self.assertEqual(len(results[0]["missing"]), 2)
            self.assertEqual(run.stdout.count("== part.nc: missing"), 1)


if __name__ == "__main__":
    unittest.main()
