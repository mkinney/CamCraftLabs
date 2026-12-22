"""Retry behavior for our #663 harness, using synthetic subprocess stubs only."""

import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "postcheck_test_run", Path(__file__).with_name("test_run.py")
)
test_run = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(test_run)


class EmptyListRetryTests(unittest.TestCase):
    setUp = test_run.FreshOutputTests.setUp
    run_harness = test_run.FreshOutputTests.run_harness

    def test_rejected_list_leaves_output_available_for_retry(self):
        for shell in ("sh", "bash"):
            for number, text in enumerate(("", "\n", "# comment", "# comment\n\n")):
                with self.subTest(shell=shell, text=text):
                    output = self.root / f"{shell}-{number}" / "run"
                    listing = self.root / "list.txt"
                    listing.write_text(text)
                    result = self.run_harness(output, shell)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertEqual(result.stdout, "")
                    self.assertIn("no programs selected", result.stderr)
                    self.assertEqual(listing.read_text(), text)
                    self.assertFalse(output.parent.exists())
                    self.assertIn("docs/tools/postcheck-empty-list-retry.md", result.stderr)
                    self.assertFalse(self.calls.exists())
                    listing.write_text("part.nc")
                    retry = self.run_harness(output, shell)
                    self.assertEqual(retry.returncode, 0, retry.stderr)
                    self.assertTrue((output / "postcheck/compare.json").exists())
                    self.calls.unlink()


if __name__ == "__main__":
    unittest.main()
