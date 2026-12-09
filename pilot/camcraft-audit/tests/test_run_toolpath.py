"""The toolpath driver's unit tests: the real `run_toolpath.py` driven against
the stub `camcraft-audit` binary (the same JSON-RPC stdio protocol), over a
staged root with a case file and a fake checkout (the real run needs the pilot
containers and is recorded in `pilot/camcraft-audit/results/`)."""

import json
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
DRIVER = os.path.join(HERE, "..", "run_toolpath.py")
STUB_AUDIT = os.path.join(HERE, "stub_audit.py")
PY = sys.executable

sys.path.insert(0, os.path.join(HERE, ".."))
import run_toolpath  # noqa: E402  (the driver's own directory)


class DefaultRootTest(unittest.TestCase):
    def test_the_root_holds_both_inputs(self):
        self.assertEqual(run_toolpath.default_root("/a/b/cases.toml", "/a/b/cc"), "/a/b")

    def test_a_case_file_inside_the_checkout_takes_the_checkout(self):
        self.assertEqual(
            run_toolpath.default_root("/a/b/cc/cases.toml", "/a/b/cc"), "/a/b/cc")

    def test_unrelated_inputs_give_the_filesystem_root_which_main_refuses(self):
        # `default_root` stays the pure common-directory function; the driver
        # refuses this root one step later (WideRootTest and DriverTest).
        self.assertEqual(run_toolpath.default_root("/a/b/cases.toml", "/x/y"), "/")


class WideRootTest(unittest.TestCase):
    def test_the_filesystem_root_is_wide(self):
        self.assertIsNotNone(run_toolpath.wide_root("/"))

    def test_a_narrow_directory_is_not_wide(self):
        self.assertIsNone(run_toolpath.wide_root("/a/b"))

    def test_the_home_folder_is_wide(self):
        with tempfile.TemporaryDirectory() as home:
            old = os.environ.get("HOME")
            os.environ["HOME"] = home
            try:
                self.assertIsNotNone(run_toolpath.wide_root(home))
                self.assertIsNone(run_toolpath.wide_root(os.path.join(home, "run")))
            finally:
                if old is None:
                    del os.environ["HOME"]
                else:
                    os.environ["HOME"] = old


class DriverTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.cases = os.path.join(self.root, "cases.toml")
        with open(self.cases, "w") as fh:
            fh.write("")
        self.camcraft = os.path.join(self.root, "cc")
        os.makedirs(self.camcraft)
        self.out = os.path.join(self.root, "out")

    def tearDown(self):
        self.tmp.cleanup()

    def drive(self, extra=(), env=None):
        env = dict(os.environ, **(env or {}))
        return subprocess.run(
            [PY, DRIVER,
             "--cases", self.cases, "--camcraft", self.camcraft,
             "--out", self.out, "--audit", STUB_AUDIT, *extra],
            capture_output=True, text=True, env=env,
        )

    def test_a_stub_run_records_the_finding_relative_to_the_root(self):
        log = os.path.join(self.root, "log.jsonl")
        proc = self.drive(env={"STUB_LOG": log})
        self.assertEqual(proc.returncode, 0, proc.stderr)
        with open(os.path.join(self.out, "toolpath.json")) as fh:
            record = json.load(fh)
        res = record["result"]
        self.assertTrue(res["ok"])
        self.assertEqual(res["count"], 1)
        finding = res["findings"][0]
        self.assertEqual(finding["rule_id"], "STUB-TP-01")
        # The stub reports the checkout's absolute path; the record must carry
        # it relative to the root, never absolute (a run from a home directory
        # would commit a private path).
        self.assertEqual(finding["file"], "cc")
        self.assertFalse(os.path.isabs(finding["file"]))
        self.assertTrue(finding["source"])
        self.assertEqual(record["cases"], "cases.toml")
        self.assertEqual(record["camcraft"], "cc")
        with open(os.path.join(self.out, "toolpath.txt")) as fh:
            text = fh.read()
        self.assertIn("STUB-TP-01", text)
        self.assertNotIn(self.root, text)
        with open(log) as fh:
            entry = json.loads(fh.read().strip())
        self.assertEqual(entry["tool"], "audit_toolpath")
        self.assertFalse(entry["arguments"]["sim"])

    def test_the_case_filter_and_sim_reach_the_tool(self):
        log = os.path.join(self.root, "log.jsonl")
        proc = self.drive(("--case", "3d/rest", "--sim"), env={"STUB_LOG": log})
        self.assertEqual(proc.returncode, 0, proc.stderr)
        with open(log) as fh:
            entry = json.loads(fh.read().strip())
        self.assertEqual(entry["arguments"]["case"], "3d/rest")
        self.assertTrue(entry["arguments"]["sim"])

    def test_a_failed_tool_is_recorded_and_fails_the_run(self):
        proc = self.drive(env={"STUB_AUDIT_MODE": "error"})
        self.assertEqual(proc.returncode, 1)
        with open(os.path.join(self.out, "toolpath.json")) as fh:
            record = json.load(fh)
        self.assertFalse(record["result"]["ok"])
        self.assertEqual(record["result"]["error"], "stub failure")
        with open(os.path.join(self.out, "toolpath.txt")) as fh:
            self.assertIn("ERROR: stub failure", fh.read())

    def test_an_explicit_filesystem_root_is_refused(self):
        proc = self.drive(("--root", "/"))
        self.assertEqual(proc.returncode, 2)
        self.assertIn("the filesystem root", proc.stderr)
        self.assertIn("--root", proc.stderr)

    def test_inputs_directly_under_home_give_a_home_root_and_are_refused(self):
        # The two inputs sit directly under HOME, so the computed root is the
        # home folder: the driver refuses it instead of running with it.
        proc = self.drive(env={"HOME": self.root})
        self.assertEqual(proc.returncode, 2)
        self.assertIn("home folder", proc.stderr)
        self.assertFalse(os.path.exists(os.path.join(self.out, "toolpath.json")))


if __name__ == "__main__":
    unittest.main()
