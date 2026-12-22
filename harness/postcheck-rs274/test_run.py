"""Output isolation for our #663 harness; synthetic reports and subprocess stubs only."""

from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import shutil
import shlex
import subprocess
import tempfile
import threading
import unittest


HERE = Path(__file__).resolve().parent


class FreshOutputTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="postcheck-run-")
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.repo = self.root / "repo"
        harness = self.repo / "harness" / "postcheck-rs274"
        harness.mkdir(parents=True)
        for name in ("run.sh", "compare.py"):
            shutil.copyfile(HERE / name, harness / name)
        self.run_script = harness / "run.sh"
        programs = self.root / "programs"
        programs.mkdir()
        (programs / "part.nc").write_text("G1 X1\n")
        (self.root / "list.txt").write_text("# our synthetic fixture\n\npart.nc\n")
        self.calls = self.root / "calls.txt"
        bindir = self.root / "bin"
        bindir.mkdir()
        cargo = bindir / "cargo"
        cargo.write_text('#!/bin/sh\nprintf "cargo\\n" >> "$TEST_CALLS"\n')
        cargo.chmod(0o755)
        example = self.repo / "target" / "release" / "examples" / "postcheck"
        example.parent.mkdir(parents=True)
        example.write_text(
            '#!/bin/sh\nprintf "checker\\n" >> "$TEST_CALLS"\n'
            'printf \'{"findings": [], "checked": []}\\n\'\n'
        )
        example.chmod(0o755)
        lane = self.repo / "lane" / "nc-sim-rs274.sh"
        lane.parent.mkdir()
        lane.write_text(
            '#!/bin/sh\nprintf "interpreter\\n" >> "$TEST_CALLS"\n'
            'mkdir -p "$3/canon"\nprintf "executing\\n" > "$3/canon/part.nc.canon"\n'
        )
        self.env = dict(os.environ, PATH=f"{bindir}:{os.environ['PATH']}", TEST_CALLS=str(self.calls))

    def run_harness(self, output):
        return subprocess.run(
            ["sh", str(self.run_script), str(self.root / "programs"),
             str(self.root / "list.txt"), str(output), "linuxcnc", "-"],
            cwd=self.root, env=self.env, capture_output=True, text=True, check=False,
        )

    def assert_refused(self, output):
        result = self.run_harness(output)
        self.assertEqual(result.returncode, 2, result.stderr)
        self.assertIn("choose a fresh output path", result.stderr)
        self.assertFalse(self.calls.exists(), "a tool ran before output was reserved")

    def test_new_nested_output_completes_and_cannot_be_reused(self):
        output = self.root / "new parent" / "run 1"
        result = self.run_harness(output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.calls.read_text().splitlines(), ["cargo", "checker", "interpreter"])
        self.assertEqual((output / "programs.txt").read_text(), "part.nc\n")
        report = output / "postcheck" / "compare.json"
        original = report.read_bytes()
        self.assertEqual(json.loads(original)["results"][0]["program"], "part.nc")
        self.calls.unlink()
        self.assert_refused(output)
        self.assertEqual(report.read_bytes(), original)

    def test_program_root_ending_in_line_break_keeps_selected_directory(self):
        selected = self.root / "programs\n"
        selected.mkdir()
        (selected / "part.nc").write_text("G1 X999\n")
        example = self.repo / "target/release/examples/postcheck"
        example.write_text(
            '#!/bin/sh\nprintf "checker\\n" >> "$TEST_CALLS"\n'
            'for arg do last=$arg; done\n'
            'cat "$last" > "$TEST_SOURCE"\n'
            "printf '{\"findings\": [], \"checked\": []}\\n'\n"
        )
        captured = self.root / "captured.nc"
        self.env["TEST_SOURCE"] = str(captured)
        result = subprocess.run(
            ["sh", str(self.run_script), str(selected), str(self.root / "list.txt"),
             str(self.root / "out"), "linuxcnc", "-"],
            cwd=self.root, env=self.env, capture_output=True, text=True, check=False,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(captured.read_text(), "G1 X999\n")

    def test_empty_directory_is_refused(self):
        output = self.root / "empty"
        output.mkdir()
        self.assert_refused(output)
        self.assertEqual(list(output.iterdir()), [])

    def assert_one_concurrent_run(self, output):
        self.calls.unlink(missing_ok=True)
        barrier = threading.Barrier(6)

        def start(_):
            barrier.wait(timeout=15)
            return self.run_harness(output)

        with ThreadPoolExecutor(max_workers=6) as pool:
            results = list(pool.map(start, range(6)))
        self.assertEqual(sorted(r.returncode for r in results), [0, 2, 2, 2, 2, 2],
                         [(r.returncode, r.stderr) for r in results])
        for result in results:
            if result.returncode:
                self.assertIn("choose a fresh output path", result.stderr)
        self.assertEqual(self.calls.read_text().splitlines(), ["cargo", "checker", "interpreter"])
        report = json.loads((output / "postcheck" / "compare.json").read_text())
        self.assertEqual(report["results"][0]["program"], "part.nc")

    def test_concurrent_callers_have_one_winner(self):
        for parent_exists in (False, True):
            with self.subTest(parent_exists=parent_exists):
                parent = self.root / f"parent-{parent_exists}"
                if parent_exists:
                    parent.mkdir()
                self.assert_one_concurrent_run(parent / "run")

    def test_reservation_does_not_rely_on_mkdir_utility_exclusivity(self):
        # Emulate a mkdir utility accepting an existing directory. The output
        # reservation must stay exclusive even when the utility is not.
        mkdir = self.root / "bin" / "mkdir"
        mkdir.write_text(f"#!/bin/sh\nexec {shlex.quote(shutil.which('mkdir'))} -p \"$@\"\n")
        mkdir.chmod(0o755)
        for parent_exists in (False, True):
            with self.subTest(parent_exists=parent_exists):
                parent = self.root / f"parent-{parent_exists}"
                if parent_exists:
                    parent.mkdir()
                self.assert_one_concurrent_run(parent / "run")

    def test_partial_evidence_is_preserved(self):
        output = self.root / "partial"
        (output / "canon").mkdir(parents=True)
        evidence = output / "canon" / "part.nc.canon"
        evidence.write_text("earlier evidence\n")
        self.assert_refused(output)
        self.assertEqual(evidence.read_text(), "earlier evidence\n")
        self.assertFalse((output / "postcheck").exists())

    def test_regular_file_is_preserved(self):
        output = self.root / "file"
        output.write_text("keep\n")
        self.assert_refused(output)
        self.assertEqual(output.read_text(), "keep\n")

    def test_symlink_to_directory_is_refused(self):
        target = self.root / "other run"
        target.mkdir()
        output = self.root / "link"
        output.symlink_to(target, target_is_directory=True)
        self.assert_refused(output)
        self.assertTrue(output.is_symlink())
        self.assertEqual(list(target.iterdir()), [])

    def test_dot_dot_after_a_symlink_writes_where_it_reserved(self):
        # `link/../run` is `real/run` to the kernel but `run` to a logical `cd`. The run
        # must write into the directory it reserved and leave the other one alone.
        (self.root / "real" / "sub").mkdir(parents=True)
        earlier = self.root / "run" / "postcheck"
        earlier.mkdir(parents=True)
        (earlier / "compare.json").write_text("earlier evidence\n")
        (self.root / "link").symlink_to(self.root / "real" / "sub", target_is_directory=True)
        result = self.run_harness(self.root / "link" / ".." / "run")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((earlier / "compare.json").read_text(), "earlier evidence\n")
        self.assertEqual(sorted(p.name for p in (self.root / "run").iterdir()), ["postcheck"])
        report = json.loads((self.root / "real" / "run" / "postcheck" / "compare.json").read_text())
        self.assertEqual(report["results"][0]["program"], "part.nc")
        self.assertEqual((self.root / "real" / "run" / "programs.txt").read_text(), "part.nc\n")

    def test_output_ending_in_a_line_break_writes_where_it_reserved(self):
        # Command substitution strips trailing line breaks: `run\n` must not become `run`.
        earlier = self.root / "run"
        earlier.mkdir()
        (earlier / "programs.txt").write_text("earlier evidence\n")
        output = self.root / "run\n"
        result = self.run_harness(output)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(sorted(p.name for p in earlier.iterdir()), ["programs.txt"])
        self.assertEqual((earlier / "programs.txt").read_text(), "earlier evidence\n")
        self.assertEqual((output / "programs.txt").read_text(), "part.nc\n")
        report = json.loads((output / "postcheck" / "compare.json").read_text())
        self.assertEqual(report["results"][0]["program"], "part.nc")

    def test_dangling_symlink_is_refused(self):
        target = self.root / "missing"
        output = self.root / "link"
        output.symlink_to(target)
        self.assert_refused(output)
        self.assertTrue(output.is_symlink())
        self.assertFalse(target.exists())


if __name__ == "__main__":
    unittest.main()
