"""Empty-selection gate for our #663 harness; synthetic subprocess stubs only."""

import importlib.util
from pathlib import Path
import unittest


SPEC = importlib.util.spec_from_file_location(
    "postcheck_test_run", Path(__file__).with_name("test_run.py")
)
test_run = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(test_run)


class EmptySelectionTests(unittest.TestCase):
    setUp = test_run.FreshOutputTests.setUp
    run_harness = test_run.FreshOutputTests.run_harness

    def test_empty_selections_stop_before_tools(self):
        for number, selection in enumerate(("", "\n\n", "# comment", "# comment\n\n")):
            with self.subTest(selection=selection):
                (self.root / "list.txt").write_text(selection)
                output = self.root / f"empty-{number}"
                result = self.run_harness(output)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("no programs selected", result.stderr)
                self.assertFalse(self.calls.exists())
                self.assertEqual((output / "programs.txt").read_bytes(), b"")
                self.assertFalse((output / "canon").exists())
                self.assertFalse((output / "postcheck" / "compare.json").exists())

    def test_program_without_final_newline_is_selected(self):
        (self.root / "list.txt").write_text("# comment\n\npart.nc")
        output = self.root / "selected"
        result = self.run_harness(output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls.read_text().splitlines(), ["cargo", "checker", "interpreter"])
        self.assertTrue((output / "postcheck" / "compare.json").exists())


if __name__ == "__main__":
    unittest.main()
