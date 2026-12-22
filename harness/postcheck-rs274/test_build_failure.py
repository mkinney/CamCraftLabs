"""Build-stage failure regressions from our own #663 harness and subprocess stubs."""

import shutil
import unittest

import test_run


class BuildFailureTests(unittest.TestCase):
    def test_failed_build_stops_tools_and_retry_uses_fresh_output(self):
        shells = ["sh"] + (["bash"] if shutil.which("bash") else [])
        for shell in shells:
            for status in (1, 2, 101, 127, 137):
                with self.subTest(shell=shell, status=status):
                    fixture = test_run.FreshOutputTests()
                    fixture.setUp()
                    try:
                        cargo = fixture.root / "bin" / "cargo"
                        original = cargo.read_text()
                        cargo.write_text(original + 'echo "synthetic build error" >&2\n'
                                         + f"exit {status}\n")
                        output = fixture.root / "failed"
                        result = fixture.run_harness(output, shell)
                        self.assertEqual(result.returncode, 2, result.stderr)
                        self.assertEqual(result.stdout, "")
                        self.assertIn(f"checker build failed (exit {status})", result.stderr)
                        self.assertTrue(result.stderr.startswith("synthetic build error\n"))
                        self.assertIn("docs/tools/postcheck-build-failure.md", result.stderr)
                        self.assertEqual(fixture.calls.read_text(), "cargo\n")
                        self.assertEqual((output / "programs.txt").read_text(), "part.nc\n")
                        self.assertEqual(list((output / "postcheck").iterdir()), [])
                        self.assertFalse((output / "canon").exists())
                        cargo.write_text(original)
                        fixture.calls.unlink()
                        # A repaired build must still refuse the reserved path.
                        refused = fixture.run_harness(output, shell)
                        self.assertEqual(refused.returncode, 2, refused.stderr)
                        self.assertIn("choose a fresh output path", refused.stderr)
                        self.assertFalse(fixture.calls.exists())
                        retry = fixture.root / "retry"
                        completed = fixture.run_harness(retry, shell)
                        self.assertEqual(completed.returncode, 0, completed.stderr)
                        self.assertEqual(fixture.calls.read_text().splitlines(),
                                         ["cargo", "checker", "interpreter"])
                        self.assertTrue((retry / "postcheck" / "compare.json").is_file())
                    finally:
                        fixture.doCleanups()


if __name__ == "__main__":
    unittest.main()
