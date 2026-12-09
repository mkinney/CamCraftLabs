"""run_camcraft_client.py's unit tests: the real driver over a small git tree
shaped like CamCraft and a stub `cargo` that checks what CamCraft's client
would check (the staged example, the prefs format, the trusted hash). The run
with the real client is recorded in results/camcraft-client.*."""

import json
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import run_camcraft_client as rcc  # noqa: E402  (the driver's own directory)

DRIVER = os.path.join(HERE, "..", "run_camcraft_client.py")
STUB_CARGO = os.path.join(HERE, "stub_cargo.py")
PY = sys.executable


def git(cwd, *args):
    subprocess.run(["git", "-C", cwd, *args], check=True, capture_output=True)


class DriverTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.camcraft = os.path.join(self.dir, "camcraft")
        files = {
            "crates/app/Cargo.toml": "[package]\nname = \"camcraft-app\"\n",
            "examples/catalog/2d/a/a.camproj": "{}",
            "examples/catalog/2d/a/a.nc": "%\nO0001\n%\n",
            "examples/catalog/3d/b/b.camproj": "{}",
        }
        for rel, text in files.items():
            path = os.path.join(self.camcraft, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as fh:
                fh.write(text)
        git(self.dir, "init", "-q", self.camcraft)
        git(self.camcraft, "add", ".")
        git(self.camcraft, "-c", "user.name=t", "-c", "user.email=t@example.invalid",
            "commit", "-q", "-m", "tree")
        self.head = subprocess.run(["git", "-C", self.camcraft, "rev-parse", "HEAD"],
                                   capture_output=True, text=True, check=True).stdout.strip()
        self.audit = os.path.join(self.dir, "camcraft-audit")
        with open(self.audit, "wb") as fh:
            fh.write(b"bytes to hash\n")
        os.chmod(self.audit, os.stat(self.audit).st_mode | stat.S_IXUSR)
        self.out = os.path.join(self.dir, "out")
        self.work = os.path.join(self.dir, "work")
        # The driver runs `--cargo` as a program; an executable copy of the stub
        # does not depend on the mode the checkout gave the file.
        self.cargo = os.path.join(self.dir, "cargo")
        shutil.copyfile(STUB_CARGO, self.cargo)
        os.chmod(self.cargo, os.stat(self.cargo).st_mode | stat.S_IXUSR)

    def tearDown(self):
        self.tmp.cleanup()

    def drive(self, mode="ok", projects=("catalog/2d/a/a.camproj", "catalog/3d/b/b.camproj")):
        argv = [PY, DRIVER, "--camcraft", self.camcraft, "--audit", self.audit,
                "--out", self.out, "--work", self.work, "--cargo", self.cargo]
        for p in projects:
            argv += ["--project", p]
        env = dict(os.environ, STUB_CARGO_MODE=mode)
        return subprocess.run(argv, capture_output=True, text=True, env=env)

    def read(self, ext):
        with open(os.path.join(self.out, "camcraft-client." + ext), encoding="utf-8") as fh:
            return fh.read()

    def test_a_run_records_the_tools_and_the_cited_findings(self):
        proc = self.drive()
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        record = json.loads(self.read("json"))
        self.assertEqual(record["camcraft_commit"], self.head)
        self.assertEqual([c["tool"] for c in record["calls"]],
                         ["audit__audit_project", "audit__audit_nc", "audit__audit_project"])
        # The project with a posted program beside it is audited with it.
        self.assertEqual(record["calls"][0]["arguments"],
                         {"path": "catalog/2d/a/a.camproj", "nc": "catalog/2d/a/a.nc"})
        self.assertEqual(record["calls"][2]["arguments"], {"path": "catalog/3d/b/b.camproj"})
        nc = record["calls"][1]["result"]
        self.assertEqual(nc["count"], 1)
        self.assertEqual(nc["findings"][0]["file"], "catalog/2d/a/a.nc")
        self.assertEqual(nc["findings"][0]["source"], "Fanuc 0i-F operator manual")
        self.assertEqual(nc["findings"][0]["page"], 123)
        text = self.read("txt")
        self.assertIn("audit__audit_nc (asks first: yes)", text)
        self.assertIn("Fanuc 0i-F operator manual p.123", text)
        # No local path reaches the record or the summary.
        for body in (self.read("json"), text):
            self.assertNotIn(self.dir, body)
            self.assertNotIn(os.path.realpath(self.dir), body)

    def test_the_example_is_staged_and_the_checkout_is_only_read(self):
        self.assertEqual(self.drive().returncode, 0)
        staged = os.path.join(self.work, "camcraft", "crates", "app", "examples",
                              rcc.EXAMPLE + ".rs")
        with open(staged, encoding="utf-8") as a, open(rcc.CLIENT_SOURCE, encoding="utf-8") as b:
            self.assertEqual(a.read(), b.read())
        status = subprocess.run(["git", "-C", self.camcraft, "status", "--porcelain"],
                                capture_output=True, text=True, check=True).stdout
        self.assertEqual(status, "")
        with open(os.path.join(self.work, "prefs.json"), encoding="utf-8") as fh:
            prefs = json.load(fh)
        self.assertEqual(prefs["format"], rcc.PREFS_FORMAT)
        self.assertEqual(prefs["externalMcpServers"][0]["id"], "audit")

    def test_a_client_that_prints_no_record_fails_the_run(self):
        proc = self.drive(mode="fail")
        self.assertEqual(proc.returncode, 1)
        self.assertIn("printed no record", self.read("json"))
        self.assertIn("ERROR:", self.read("txt"))

    def test_a_call_that_ran_without_the_persons_yes_fails_the_run(self):
        proc = self.drive(mode="unasked")
        self.assertEqual(proc.returncode, 1)
        self.assertIn("without the person's yes", proc.stdout)
        self.assertIn("without the person's yes: RAN", self.read("txt"))

    def test_a_cloud_turn_that_is_not_refused_fails_the_run(self):
        proc = self.drive(mode="cloud")
        self.assertEqual(proc.returncode, 1)
        self.assertIn("cloud model's turn was not refused", proc.stdout)
        self.assertIn("cloud-model turn: NOT refused", self.read("txt"))

    def test_refusals_before_any_build(self):
        proc = self.drive(projects=("catalog/none.camproj",))
        self.assertEqual(proc.returncode, 2)
        self.assertIn("no project", proc.stderr)
        os.makedirs(os.path.join(self.work, "camcraft"), exist_ok=True)
        proc = self.drive()
        self.assertEqual(proc.returncode, 2)
        self.assertIn("give an empty --work", proc.stderr)

    def test_a_tree_without_the_app_crate_is_refused(self):
        with self.assertRaises(ValueError):
            rcc.stage_client(self.dir)


class ScrubTest(unittest.TestCase):
    def test_paths_under_the_root_become_relative_and_others_lose_their_folders(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = os.path.join(tmp, "examples")
            os.mkdir(root)
            link = os.path.join(tmp, "link")
            os.symlink(root, link)
            got = rcc.scrub({"a": [os.path.join(link, "x/y.nc"),
                                   "see " + os.path.join(os.path.realpath(root), "z.nc") + " line 3",
                                   "/elsewhere/private/p.nc", 4]}, link)
        self.assertEqual(got, {"a": ["x/y.nc", "see z.nc line 3", "p.nc", 4]})

    def test_an_absolute_path_inside_a_string_loses_its_folders(self):
        got = rcc.scrub(["cannot start /home/u/build/camcraft-audit: denied",
                         "error: could not write '/tmp/t/target/debug/x.d' (os error 13)",
                         "see /var/w/a.rs:12:5, then retry",
                         "https://example.invalid/a/b stays, so do a/b, I/O and 3 / 4"], "/nowhere")
        self.assertEqual(got, ["cannot start camcraft-audit: denied",
                               "error: could not write 'x.d' (os error 13)",
                               "see a.rs:12:5, then retry",
                               "https://example.invalid/a/b stays, so do a/b, I/O and 3 / 4"])


if __name__ == "__main__":
    unittest.main()
