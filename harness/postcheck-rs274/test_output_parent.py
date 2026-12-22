"""Our #663 harness output-parent failures; synthetic files and subprocess stubs."""

from pathlib import Path
import shutil
import unittest
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import test_run


class OutputParentTests(unittest.TestCase):
    def test_parent_errors_stop_before_tools_and_allow_repaired_retry(self):
        for shell in ("sh", "bash"):
            if not shutil.which(shell):
                continue
            for kind in ("file", "loop", "dangling"):
                with self.subTest(shell=shell, kind=kind):
                    fixture = test_run.FreshOutputTests()
                    fixture.setUp()
                    try:
                        parent = fixture.root / "selected parent"
                        if kind == "file":
                            parent.write_text("keep this file\n")
                        elif kind == "loop":
                            parent.symlink_to(parent.name)
                        else:
                            parent.symlink_to("missing-directory")
                        output = parent / "new run"
                        result = fixture.run_harness(output, shell)
                        self.assertEqual(result.returncode, 2, result.stderr)
                        self.assertEqual(result.stdout, "")
                        self.assertIn(f"cannot create output parent {parent}", result.stderr)
                        self.assertIn("choose a writable directory and retry", result.stderr)
                        self.assertIn("docs/tools/postcheck-output-parent.md", result.stderr)
                        self.assertNotIn("Traceback", result.stderr)
                        self.assertFalse(fixture.calls.exists())
                        if kind == "file":
                            self.assertEqual(parent.read_text(), "keep this file\n")
                        else:
                            self.assertTrue(parent.is_symlink())
                        parent.unlink()
                        result = fixture.run_harness(output, shell)
                        self.assertEqual(result.returncode, 0, result.stderr)
                        self.assertTrue((output / "postcheck/compare.json").is_file())
                    finally:
                        fixture.doCleanups()


if __name__ == "__main__":
    unittest.main()
