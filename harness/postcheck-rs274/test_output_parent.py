"""Our #663 harness output-parent failures; synthetic files and subprocess stubs."""

from pathlib import Path
import os
import shutil
import unittest
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import test_run


class OutputParentTests(unittest.TestCase):
    @unittest.skipIf(os.geteuid() == 0, "root can bypass directory permissions")
    def test_existing_parent_access_errors_allow_repaired_retry(self):
        for shell in ("sh", "bash"):
            if not shutil.which(shell):
                continue
            for mode in (0o555, 0o000):
                with self.subTest(shell=shell, mode=oct(mode)):
                    fixture = test_run.FreshOutputTests()
                    fixture.setUp()
                    parent = fixture.root / "existing parent"
                    parent.mkdir()
                    output = parent / "fresh run"
                    try:
                        parent.chmod(mode)
                        result = fixture.run_harness(output, shell)
                        self.assertEqual(result.returncode, 2, result.stderr)
                        self.assertEqual(result.stdout, "")
                        self.assertIn(f"cannot create output in parent {parent}", result.stderr)
                        self.assertIn("Permission denied", result.stderr)
                        self.assertIn("choose a writable directory and retry", result.stderr)
                        self.assertIn("docs/tools/postcheck-output-parent.md", result.stderr)
                        self.assertNotIn("choose a fresh output path", result.stderr)
                        self.assertNotIn("Traceback", result.stderr)
                        self.assertFalse(fixture.calls.exists())
                        parent.chmod(0o755)
                        self.assertEqual(list(parent.iterdir()), [])
                        result = fixture.run_harness(output, shell)
                        self.assertEqual(result.returncode, 0, result.stderr)
                        self.assertTrue((output / "postcheck/compare.json").is_file())
                    finally:
                        parent.chmod(0o755)
                        fixture.doCleanups()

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
