"""Summary/input collision regressions from our own synthetic #663 evidence."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("compare.py")


class OutputCollisionTests(unittest.TestCase):
    def fixture(self, root, name):
        canon, pc = root / "canon", root / "postcheck"
        canon.mkdir()
        pc.mkdir()
        (root / "nested").mkdir()
        (pc / "nested").mkdir()
        (canon / "nested").mkdir()
        listing = root / "list.txt"
        listing.write_text(name + "\n", encoding="utf-8")
        program = root / name
        program.write_text("M2\n", encoding="utf-8")
        interpreter = canon / (name + ".canon")
        interpreter.write_text("executing\n", encoding="utf-8")
        checker = pc / (name + ".json")
        checker.write_text(json.dumps({"findings": []}), encoding="utf-8")
        return listing, program, interpreter, checker

    def run_comparison(self, root, inputs):
        before = {path: path.read_bytes() for path in inputs}
        output = root / "postcheck/compare.json"
        previous = output.read_bytes()
        result = subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(root), str(inputs[0]),
             str(root / "canon"), str(root / "postcheck")],
            capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertEqual(result.stdout, "")
        self.assertIn("aliases input", result.stderr)
        self.assertIn("rename the program", result.stderr)
        self.assertNotIn("Traceback", result.stderr)
        self.assertEqual(output.read_bytes(), previous)
        for path, data in before.items():
            self.assertEqual(path.read_bytes(), data)

    def test_program_named_compare_preserves_checker_report(self):
        for name in ("compare", "./compare", "nested/../compare"):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as folder:
                root = Path(folder)
                inputs = self.fixture(root, name)
                self.run_comparison(root, inputs)

    def test_summary_aliasing_any_input_is_refused(self):
        for index in range(4):
            for link in ("symlink", "hardlink"):
                with self.subTest(input=index, link=link), tempfile.TemporaryDirectory() as folder:
                    root = Path(folder)
                    inputs = self.fixture(root, "part.nc")
                    output = root / "postcheck/compare.json"
                    if link == "symlink":
                        output.symlink_to(inputs[index])
                    else:
                        output.hardlink_to(inputs[index])
                    self.run_comparison(root, inputs)

    def test_distinct_similarly_named_program_still_compares(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            inputs = self.fixture(root, "compare.nc")
            result = subprocess.run(
                [sys.executable, "-I", str(SCRIPT), str(root), str(inputs[0]),
                 str(root / "canon"), str(root / "postcheck")],
                capture_output=True, text=True, check=False,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            report = json.loads((root / "postcheck/compare.json").read_text())
            self.assertEqual(report["results"][0]["program"], "compare.nc")
            self.assertEqual(json.loads(inputs[3].read_text()), {"findings": []})


if __name__ == "__main__":
    unittest.main()
