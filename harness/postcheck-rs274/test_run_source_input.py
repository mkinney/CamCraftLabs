"""Source input preflight for our #663 harness; synthetic programs and tool stubs."""

import importlib.util
from pathlib import Path
import shutil
import shlex
import unittest

SPEC = importlib.util.spec_from_file_location(
    "postcheck_test_run", Path(__file__).with_name("test_run.py")
)
test_run = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(test_run)


class SourceInputTests(unittest.TestCase):
    setUp = test_run.FreshOutputTests.setUp
    run_harness = test_run.FreshOutputTests.run_harness

    def test_nul_path_refused_before_output_and_tools_then_retry(self):
        for shell in ("sh", "bash"):
            if not shutil.which(shell):
                continue
            with self.subTest(shell=shell):
                self.calls.unlink(missing_ok=True)
                (self.root / "list.txt").write_bytes(b"part\x00.nc\n")
                output = self.root / f"nul-{shell}" / "run"
                result = self.run_harness(output, shell)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn("cannot read program", result.stderr)
                self.assertIn("embedded null byte", result.stderr)
                self.assertIn("postcheck-source-input.md", result.stderr)
                self.assertNotIn("Traceback", result.stderr)
                self.assertFalse(output.parent.exists())
                self.assertFalse(self.calls.exists())
                (self.root / "list.txt").write_text("part.nc\n")
                result = self.run_harness(output, shell)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(self.calls.read_text().splitlines(),
                                 ["cargo", "checker", "interpreter"])

    def test_bad_source_refused_before_output_and_tools_then_retry(self):
        for shell in ("sh", "bash"):
            if not shutil.which(shell):
                continue
            for kind in ("missing", "directory", "encoding"):
                with self.subTest(shell=shell, kind=kind):
                    self.calls.unlink(missing_ok=True)
                    name = f" source {shell} {kind}.nc "
                    source = self.root / "programs" / name
                    if kind == "directory":
                        source.mkdir()
                    elif kind == "encoding":
                        source.write_bytes(b"G1 X1\n" + b" " * 65536 + b"\xff")
                    (self.root / "list.txt").write_text(f"# comment\npart.nc\n{name}")
                    output = self.root / f"new-{shell}-{kind}" / "run"
                    result = self.run_harness(output, shell)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertEqual(result.stdout, "")
                    self.assertIn(f"cannot read program {source}:", result.stderr)
                    self.assertIn("postcheck-source-input.md", result.stderr)
                    self.assertNotIn("Traceback", result.stderr)
                    if kind == "encoding":
                        self.assertIn("expected UTF-8", result.stderr)
                    self.assertFalse(output.parent.exists())
                    self.assertFalse(self.calls.exists())
                    if source.is_dir():
                        source.rmdir()
                    source.write_text("G1 X1\n")
                    lane = self.repo / "lane" / "nc-sim-rs274.sh"
                    lane.write_text(
                        lane.read_text() +
                        "printf 'executing\\n' > \"$3/canon/\"" +
                        shlex.quote(name + ".canon") + "\n"
                    )
                    result = self.run_harness(output, shell)
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertEqual(self.calls.read_text().splitlines(),
                                     ["cargo", "checker", "checker", "interpreter"])


if __name__ == "__main__":
    unittest.main()
