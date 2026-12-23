"""The machine limits of our #663 harness reach the checker; synthetic reports and stubs only."""

from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import test_run  # noqa: E402


class LimitsTests(unittest.TestCase):
    def setUp(self):
        test_run.FreshOutputTests.setUp(self)
        example = self.repo / "target/release/examples/postcheck"
        example.write_text(
            '#!/bin/sh\nfor arg do printf "%s\\n" "$arg" >> "$TEST_CALLS"; done\n'
            "printf '{\"findings\": [], \"checked\": []}\\n'\n"
        )

    def run_with(self, shell, *limits):
        return subprocess.run(
            [shell, str(self.run_script), str(self.root / "programs"), str(self.root / "list.txt"),
             str(self.root / f"out-{shell}"), "linuxcnc", "-", *map(str, limits)],
            cwd=self.root, env=self.env, capture_output=True, text=True, check=False,
        )

    def test_limits_reach_the_checker_as_one_argument(self):
        limits = self.root / "my limits.json"
        limits.write_text("{}\n")
        for shell in ("sh", "bash"):
            with self.subTest(shell=shell):
                self.calls.unlink(missing_ok=True)
                result = self.run_with(shell, limits)
                self.assertEqual(result.returncode, 0, result.stderr)
                calls = self.calls.read_text().splitlines()
                self.assertEqual(calls[calls.index("--limits") + 1], str(limits))

    def test_no_limits_give_no_option(self):
        result = self.run_with("sh")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("--limits", self.calls.read_text().splitlines())

    def test_limits_that_cannot_be_read_are_refused_before_any_tool(self):
        for limits in (self.root / "missing.json", self.root):
            result = self.run_with("sh", limits)
            self.assertEqual(result.returncode, 2)
            self.assertIn("cannot read machine limits", result.stderr)
            self.assertFalse(self.calls.exists())
            self.assertFalse((self.root / "out-sh").exists())


if __name__ == "__main__":
    unittest.main()
