"""End-to-end test of run-all.sh (CamCraftLabs#56) with stub tools on PATH.
Original work. Runs only when HY_E2E=1 (CI sets it): it executes the shell
scripts on a throwaway git repository, never on a CamCraft clone.
"""
import json
import os
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
HY = os.path.dirname(HERE)
SEEDED = os.path.join(HERE, "fixtures", "seeded")

# Each stub prints a seeded raw file the way the real tool does (stdout or
# stderr). typos prints an absolute path, to test that it is removed.
STUBS = {
    "typos": '#!/bin/sh\necho "{\\"type\\":\\"typo\\",\\"path\\":\\"$PWD/docs/a.md\\",'
             '\\"line_num\\":1,\\"byte_offset\\":0,\\"typo\\":\\"teh\\",\\"corrections\\":[\\"the\\"]}"\nexit 2\n',
    "lychee": '#!/bin/sh\ncat "$HY_FIX/lychee.raw"\necho cached >.lycheecache\nexit 2\n',
    "cargo-deny": '#!/bin/sh\ncat "$HY_FIX/deny.raw" >&2\nexit 1\n',
    "cargo-audit": '#!/bin/sh\n[ "$1" = audit ] || exit 9\ncat "$HY_FIX/audit.raw"\nexit 1\n',
    "cargo": '#!/bin/sh\n[ "$1" = semver-checks ] || exit 9\ncat "$HY_FIX/semver.raw" >&2\nexit 1\n',
    "cargo-semver-checks": "#!/bin/sh\nexit 0\n",
}


def git(repo, *args):
    subprocess.run(["git", "-C", repo, *args], check=True, capture_output=True)


@unittest.skipUnless(os.environ.get("HY_E2E") == "1", "set HY_E2E=1 to run the scripts")
class RunAll(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="hy-e2e-")
        self.addCleanup(shutil.rmtree, self.tmp)
        bindir = os.path.join(self.tmp, "bin")
        os.mkdir(bindir)
        for name, body in STUBS.items():
            path = os.path.join(bindir, name)
            with open(path, "w") as fh:
                fh.write(body)
            os.chmod(path, 0o755)
        self.clone = os.path.join(self.tmp, "clone")
        os.makedirs(os.path.join(self.clone, "crates", "post"))
        os.makedirs(os.path.join(self.clone, "testdata"))
        with open(os.path.join(self.clone, "crates", "post", "Cargo.toml"), "w") as fh:
            fh.write('[package]\nname = "camcraft-post"\n')
        with open(os.path.join(self.clone, "testdata", "model.step"), "w") as fh:
            fh.write("not read\n")
        git(self.tmp, "init", "-q", self.clone)
        git(self.clone, "add", ".")
        git(self.clone, "-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "base")
        git(self.clone, "tag", "v0.1.0")
        self.env = dict(os.environ, PATH=bindir + os.pathsep + os.environ["PATH"], HY_FIX=SEEDED,
                        HY_CACHE=os.path.join(self.tmp, "cache"),
                        TMPDIR=os.path.join(self.tmp, "scratch"))
        # the throwaway tree is made under TMPDIR, so a leaked tree path is under self.tmp
        os.mkdir(self.env["TMPDIR"])

    def run_all(self, out, *extra):
        return subprocess.run(["sh", os.path.join(HY, "run-all.sh"), self.clone, "HEAD", out, *extra],
                              env=self.env, capture_output=True, text=True)

    def test_all_checks_reach_the_shared_form(self):
        out = os.path.join(self.tmp, "out")
        r = self.run_all(out, "--baseline-rev", "v0.1.0")
        self.assertEqual(r.returncode, 0, r.stderr)
        with open(os.path.join(out, "findings.json")) as fh:
            report = json.load(fh)
        tools = {f["tool"] for f in report["findings"]}
        self.assertEqual(tools, {"hygiene-typos", "hygiene-lychee", "hygiene-deny",
                                 "hygiene-audit", "hygiene-semver"})
        with open(os.path.join(out, "summary.json")) as fh:
            summary = json.load(fh)
        for name, s in summary.items():
            self.assertIsNone(s["error"], name)
            self.assertTrue(s["seconds"].isdigit(), name)
        # no local path in any output; the lychee cache is kept outside the tree
        for name in os.listdir(out):
            path = os.path.join(out, name)
            if os.path.isfile(path):
                with open(path, errors="replace") as fh:
                    text = fh.read()
                for local in (self.tmp, os.path.realpath(self.tmp), "hygiene-tree."):
                    self.assertNotIn(local, text, name)
        self.assertTrue(os.path.exists(os.path.join(self.tmp, "cache", "lycheecache")))
        typo = [f for f in report["findings"] if f["tool"] == "hygiene-typos"][0]
        self.assertEqual(typo["location"]["file"], "docs/a.md")

    def test_export_tree_leaves_testdata_out(self):
        dest = os.path.join(self.tmp, "exported")
        r = subprocess.run(["sh", os.path.join(HY, "export-tree.sh"), self.clone, "HEAD", dest],
                           env=self.env, capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertFalse(os.path.exists(os.path.join(dest, "testdata")))
        self.assertTrue(os.path.exists(os.path.join(dest, "crates", "post", "Cargo.toml")))

    def test_clone_is_untouched(self):
        head = subprocess.run(["git", "-C", self.clone, "rev-parse", "HEAD"], capture_output=True, text=True).stdout
        r = self.run_all(os.path.join(self.tmp, "out"), "--only", "typos")
        self.assertEqual(r.returncode, 0, r.stderr)
        after = subprocess.run(["git", "-C", self.clone, "status", "--porcelain"], capture_output=True, text=True)
        self.assertEqual(after.stdout, "")
        self.assertEqual(head, subprocess.run(["git", "-C", self.clone, "rev-parse", "HEAD"],
                                              capture_output=True, text=True).stdout)

    def test_semver_without_baseline_is_skipped_with_a_message(self):
        r = self.run_all(os.path.join(self.tmp, "out"), "--only", "semver")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("semver needs --baseline-rev", r.stderr)


if __name__ == "__main__":
    unittest.main()
