"""The driver's unit tests: the real `run_pr_build.py` driven against stub
`camcraft-cli` and `camcraft-audit` binaries (the same JSON-RPC stdio
protocol), over fake project directories."""

import json
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
DRIVER = os.path.join(HERE, "..", "run_pr_build.py")
STUB_CLI = os.path.join(HERE, "stub_camcraft_cli.py")
STUB_AUDIT = os.path.join(HERE, "stub_audit.py")
PY = sys.executable


def make_projects(dirpath, names):
    for name in names:
        path = os.path.join(dirpath, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as fh:
            fh.write("{}")


class DriverTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.projects = os.path.join(self.root, "projects")
        self.out = os.path.join(self.root, "out")
        self.work = os.path.join(self.root, "work")
        os.makedirs(self.projects)

    def tearDown(self):
        self.tmp.cleanup()

    def drive(self, env=None):
        env = dict(os.environ, **(env or {}))
        proc = subprocess.run(
            [PY, DRIVER,
             "--projects", self.projects, "--out", self.out, "--work", self.work,
             "--camcraft", STUB_CLI, "--audit", STUB_AUDIT],
            capture_output=True, text=True, env=env,
        )
        return proc

    def test_a_clean_run_records_both_audits(self):
        make_projects(self.projects, ["a.camproj", "sub/b.camproj"])
        log = os.path.join(self.root, "log.jsonl")
        proc = self.drive({"STUB_LOG": log})
        self.assertEqual(proc.returncode, 0, proc.stderr)
        with open(os.path.join(self.out, "pr-build.json")) as fh:
            record = json.load(fh)
        self.assertEqual([r["project"] for r in record["projects"]],
                         ["a.camproj", os.path.join("sub", "b.camproj")])
        for r in record["projects"]:
            self.assertTrue(r["generate"]["ok"])
            self.assertTrue(r["post"]["ok"])
            self.assertTrue(r["save"]["ok"])
            self.assertTrue(r["audit_nc"]["ok"])
            self.assertEqual(r["audit_nc"]["findings"][0]["rule_id"], "STUB-NC-01")
            self.assertEqual(r["audit_project"]["findings"][0]["rule_id"], "STUB-PRJ-01")
            self.assertTrue(r["audit_project"]["findings"][0]["source"])
        # The stub reports the absolute path it was called with; the record
        # must carry it relative to the work directory, never absolute (a run
        # from a home directory would commit a private path).
        first = record["projects"][0]
        self.assertEqual(first["project"], "a.camproj")
        self.assertEqual(first["audit_nc"]["findings"][0]["file"], "a.nc")
        self.assertEqual(first["audit_project"]["findings"][0]["file"], "a.camproj")
        self.assertFalse(os.path.isabs(first["audit_nc"]["findings"][0]["file"]))
        # The posted finding's source names the program the project posted,
        # by its absolute work path; the record must carry it relative too,
        # and the `--camcraft` value must not be an absolute private path.
        self.assertEqual(
            first["audit_project"]["findings"][0]["source"],
            "a.nc (the program the project posted)",
        )
        self.assertFalse(os.path.isabs(record["camcraft_cli"]))
        with open(os.path.join(self.out, "pr-build.txt")) as fh:
            text = fh.read()
        self.assertIn("STUB-NC-01", text)
        self.assertIn("a.nc:3", text)
        self.assertNotIn(self.root, text)
        # The audit ran on the saved copy, with the posted program.
        with open(log) as fh:
            calls = [json.loads(line) for line in fh]
        audited = [c for c in calls if c["tool"] == "audit_project"]
        self.assertEqual(len(audited), 2)
        for c in audited:
            self.assertIn("nc", c["arguments"])
            self.assertTrue(c["arguments"]["path"].endswith(".camproj"))

    def test_a_refused_post_is_recorded_and_the_project_is_audited_without_it(self):
        make_projects(self.projects, ["a.camproj"])
        log = os.path.join(self.root, "log.jsonl")
        proc = self.drive({"STUB_LOG": log, "STUB_POST_MODE": "refuse"})
        self.assertEqual(proc.returncode, 0, proc.stderr)
        with open(os.path.join(self.out, "pr-build.json")) as fh:
            record = json.load(fh)
        r = record["projects"][0]
        self.assertFalse(r["post"]["ok"])
        self.assertIn("blocked", r["post"]["message"])
        # The refused program is not audited; the project still is.
        self.assertIsNone(r["audit_nc"])
        self.assertTrue(r["audit_project"]["ok"])
        with open(log) as fh:
            calls = [json.loads(line) for line in fh]
        audited = [c for c in calls if c["tool"] == "audit_project"]
        self.assertEqual(len(audited), 1)
        self.assertNotIn("nc", audited[0]["arguments"])

    def test_a_project_that_does_not_open_is_failed_and_skipped(self):
        # `a` opens; `b` does not. Without the check, the driver would
        # generate, post, save and audit `a` again under `b`'s name.
        make_projects(self.projects, ["a.camproj", "b.camproj"])
        log = os.path.join(self.root, "log.jsonl")
        proc = self.drive({"STUB_LOG": log, "STUB_OPEN_REFUSE": "b.camproj"})
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        with open(os.path.join(self.out, "pr-build.json")) as fh:
            record = json.load(fh)
        a, b = record["projects"]
        self.assertTrue(a["open"]["ok"])
        self.assertTrue(a["audit_project"]["ok"])
        self.assertFalse(b["open"]["ok"])
        self.assertIn("stub cannot open", b["open"]["message"])
        for step in ("generate", "post", "save", "audit_nc", "audit_project"):
            self.assertIsNone(b[step], step)
        with open(os.path.join(self.out, "pr-build.txt")) as fh:
            self.assertIn("open failed: open_project: stub cannot open", fh.read())
        # Nothing ran after the failed open: the last call is that open.
        with open(log) as fh:
            calls = [json.loads(line) for line in fh]
        self.assertEqual(calls[-1]["tool"], "open_project")
        self.assertTrue(calls[-1]["arguments"]["path"].endswith("b.camproj"))
        self.assertEqual(len([c for c in calls if c["tool"] == "generate"]), 1)

    def test_a_failing_audit_fails_the_project(self):
        make_projects(self.projects, ["a.camproj"])
        proc = self.drive({"STUB_AUDIT_MODE": "error"})
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        with open(os.path.join(self.out, "pr-build.json")) as fh:
            record = json.load(fh)
        self.assertFalse(record["projects"][0]["audit_nc"]["ok"])
        self.assertIn("stub failure", record["projects"][0]["audit_nc"]["error"])

    def test_only_filters_projects(self):
        make_projects(self.projects, ["keep.camproj", "drop.camproj"])
        proc = subprocess.run(
            [PY, DRIVER,
             "--projects", self.projects, "--out", self.out, "--work", self.work,
             "--camcraft", STUB_CLI, "--audit", STUB_AUDIT, "--only", "keep"],
            capture_output=True, text=True,
        )
        self.assertEqual(proc.returncode, 0, proc.stderr)
        with open(os.path.join(self.out, "pr-build.json")) as fh:
            record = json.load(fh)
        self.assertEqual([r["project"] for r in record["projects"]], ["keep.camproj"])

    def test_a_missing_binary_is_an_error(self):
        make_projects(self.projects, ["a.camproj"])
        proc = subprocess.run(
            [PY, DRIVER,
             "--projects", self.projects, "--out", self.out,
             "--camcraft", os.path.join(self.root, "nope"), "--audit", STUB_AUDIT],
            capture_output=True, text=True,
        )
        self.assertEqual(proc.returncode, 2)
        self.assertIn("not found", proc.stderr)


if __name__ == "__main__":
    unittest.main()
