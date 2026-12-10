"""Tests of publish.py (CamCraftLabs#222) over a fake shell.

Network, GitHub, cargo and SolidCraft calls are answered by the fake; the
local file steps (make-repo.sh, git init/add/commit/tag in the scratch
repository) run for real, so the repository files are the real ones.
Original tests.
"""

import json
import os
import subprocess
import sys
import tarfile
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import publish  # noqa: E402

COMMIT = "1234567890abcdef1234567890abcdef12345678"
REAL = {("sh", "make-repo.sh"), ("git", "init"), ("git", "add"), ("git", "commit"), ("git", "tag")}


class FakeShell:
    def __init__(self, exists=False, previous=None, on_main=True, tag_taken=False,
                 plugin_test_ok=True, workflow_ok=True, version="1.0.0", clone_extra=None):
        self.calls = []
        self.exists, self.previous, self.on_main = exists, previous, on_main
        self.tag_taken, self.plugin_test_ok, self.workflow_ok = tag_taken, plugin_test_ok, workflow_ok
        self.version, self.clone_extra = version, clone_extra

    def sleep(self, seconds):
        self.calls.append(["sleep", str(seconds)])

    def done(self, out="", rc=0):
        return subprocess.CompletedProcess([], rc, out, "")

    def run(self, args, cwd=None, check=True):
        args = [str(a) for a in args]
        self.calls.append(args)
        rest = args[1:]
        while rest and rest[0] == "-c":  # git -c name=value <subcommand>
            rest = rest[2:]
        key = (args[0], os.path.basename(rest[0]) if args[0] == "sh" else rest[0])
        if key in REAL:
            return publish.Shell().run(args, cwd=cwd, check=check)
        r = self.answer(args)
        if check and r.returncode:
            raise SystemExit(f"fake: {' '.join(args[:4])} failed")
        return r

    def has(self, *words):
        def match(w, c):
            return any(x == w or x.endswith("/" + w) for x in c)
        return any(all(match(w, c) for w in words) for c in self.calls)

    def answer(self, a):
        head = a[:2]
        if a[0] == "git" and "merge-base" in a:
            return self.done(rc=0 if self.on_main else 1)
        if a[0] == "git" and "archive" in a:
            with tarfile.open(a[a.index("-o") + 1], "w") as t:
                t.add(os.path.join(publish.ROOT, "LICENSE"), "LICENSE")
                t.add(os.path.join(publish.ROOT, publish.REL), publish.REL)
            return self.done()
        if a[0] == "git" and "ls-remote" in a:
            return self.done(f"abc\trefs/tags/{a[-1]}\n" if self.tag_taken else "")
        if a[0] == "sh":  # build-package.sh
            return self.done()
        if a[0] == "solidcraft-cli":
            return self.done(rc=0 if (a[2] != "test" or self.plugin_test_ok) else 1)
        if a[0] == "cargo":
            sub = a[a.index("--") + 1]
            if sub == "package":
                v = self.version
                return self.done(f"id=machinability\nversion={v}\nasset=machinability-{v}.zip\nsha256={'ab' * 32}\n")
            if sub == "notes":
                with open(a[a.index("--changelog") + 1]) as f:
                    log = f.read()
                return self.done("notes", 0 if publish.has_section(log, publish.bare(a[-1])) else 1)
            return self.done("ok: machinability-1.0.0.zip")
        if head == ["gh", "repo"] and a[2] == "view":
            return self.done(rc=0 if self.exists else 1)
        if head == ["gh", "repo"] and a[2] == "clone":
            return self.clone(a[4])
        if head == ["gh", "api"] and a[2] == "user":
            return self.done(json.dumps({"login": "someone", "id": 42}))
        if head == ["gh", "api"]:
            return self.done(self.previous or "", 0 if self.previous else 1)
        if head == ["gh", "run"] and a[2] == "list":
            return self.done(json.dumps([{"databaseId": 7}]))
        if head == ["gh", "run"] and a[2] == "watch":
            return self.done(rc=0 if self.workflow_ok else 1)
        if head == ["gh", "release"] and a[2] == "download":
            down = a[a.index("-D") + 1]
            os.makedirs(down)
            open(os.path.join(down, "machinability-1.0.1.zip"), "wb").close()
            return self.done()
        if head == ["gh", "release"]:
            return self.done("{}")
        return self.done()  # git push, git fetch, gh repo create

    def clone(self, dest):
        publish.Shell().run(["sh", os.path.join(publish.HERE, "make-repo.sh"), dest])
        subprocess.run(["git", "init", "--quiet", "-b", "main"], cwd=dest, check=True)
        with open(os.path.join(dest, "CHANGELOG.md"), "a") as f:
            f.write("\n## [1.0.0] - 2026-12-11\n\nFirst release.\n")
        with open(os.path.join(dest, "README.md"), "w") as f:
            f.write("old readme\n")
        if self.clone_extra:
            open(os.path.join(dest, self.clone_extra), "w").close()
        return self.done()


class PublishTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.notes = os.path.join(self.tmp.name, "notes.md")
        with open(self.notes, "w") as f:
            f.write("- First release.\n")
        self.ran_dry_run = []
        self.real_dry_run = publish.dry_run.dry_run
        publish.dry_run.dry_run = lambda cli, repo, old, new, work: self.ran_dry_run.append((repo, old, new)) or ["ok"]
        self.real_release = publish.release
        self.repo_seen = {}

        def keep(sh, a, work, today):
            try:
                return self.real_release(sh, a, work, today)
            finally:
                repo = os.path.join(work, "repo")
                for name in ("source.toml", "CHANGELOG.md", "README.md"):
                    path = os.path.join(repo, name)
                    if os.path.exists(path):
                        with open(path) as f:
                            self.repo_seen[name] = f.read()
        publish.release = keep

    def tearDown(self):
        publish.dry_run.dry_run = self.real_dry_run
        publish.release = self.real_release
        self.tmp.cleanup()

    def go(self, sh, *extra, tag="v1.0.0", notes=True):
        argv = ["--commit", COMMIT, "--tag", tag, *extra]
        if notes:
            argv += ["--notes", self.notes]
        publish.main(argv, sh=sh, today="2026-12-11")

    def test_without_go_nothing_is_pushed_or_created(self):
        sh = FakeShell()
        self.go(sh)
        self.assertTrue(sh.has("plugin", "test", "--require-cases"))
        self.assertTrue(sh.has("plugin", "check"))
        self.assertFalse(sh.has("push"))
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertIn(f'commit = "{COMMIT}"', self.repo_seen["source.toml"])
        self.assertIn("## [1.0.0] - 2026-12-11\n\n- First release.", self.repo_seen["CHANGELOG.md"])

    def test_first_release_creates_the_public_repository_and_checks_the_release(self):
        sh = FakeShell()
        self.go(sh, "--go")
        create = next(c for c in sh.calls if c[:3] == ["gh", "repo", "create"])
        self.assertIn("--public", create)
        self.assertIn(publish.PLUGIN_REPO, create)
        names = [" ".join(c[:3]) for c in sh.calls]
        order = [names.index(n) for n in ("solidcraft-cli plugin test", "gh repo create", "git tag v1.0.0",
                                          "gh run watch", "gh release download")]
        self.assertEqual(order, sorted(order))
        self.assertTrue(sh.has("check-release", "--latest-tag"))
        self.assertEqual(self.ran_dry_run, [])

    def test_a_later_release_updates_the_repository_and_runs_the_dry_run(self):
        sh = FakeShell(exists=True, previous="v1.0.0", version="1.0.1")
        self.go(sh, "--go", tag="v1.0.1")
        self.assertTrue(sh.has("git", "push", "HEAD:main"))
        self.assertFalse(sh.has("gh", "repo", "create"))
        # The reviewed files replace the repository's copies; history stays.
        self.assertNotEqual(self.repo_seen["README.md"], "old readme\n")
        self.assertIn("## [1.0.0]", self.repo_seen["CHANGELOG.md"])
        self.assertIn("## [1.0.1]", self.repo_seen["CHANGELOG.md"])
        self.assertEqual(self.ran_dry_run, [(publish.PLUGIN_REPO, "v1.0.0", "v1.0.1")])

    def test_a_commit_not_on_main_is_refused_before_building(self):
        sh = FakeShell(on_main=False)
        with self.assertRaisesRegex(SystemExit, "not on CamCraftLabs main"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("build-package.sh"))

    def test_a_failing_plugin_test_publishes_nothing(self):
        sh = FakeShell(plugin_test_ok=False)
        with self.assertRaises(SystemExit):
            self.go(sh, "--go")
        self.assertFalse(sh.has("gh", "repo"))
        self.assertFalse(sh.has("push"))

    def test_an_existing_tag_is_refused(self):
        sh = FakeShell(exists=True, previous="v1.0.0", tag_taken=True)
        with self.assertRaisesRegex(SystemExit, "already has the tag"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("push"))

    def test_changelog_notes_are_required_once(self):
        with self.assertRaisesRegex(SystemExit, "give --notes"):
            self.go(FakeShell(), notes=False)
        # 1.0.0 is already in the cloned changelog.
        with self.assertRaisesRegex(SystemExit, "already has a section"):
            self.go(FakeShell(exists=True, previous="v1.0.0"))

    def test_only_the_allowed_files_go_public(self):
        sh = FakeShell(exists=True, previous="v1.0.0", version="1.0.1", clone_extra="token.txt")
        with self.assertRaisesRegex(SystemExit, "extra \\['token.txt'\\]"):
            self.go(sh, "--go", tag="v1.0.1")
        self.assertFalse(sh.has("push"))

    def test_a_failed_workflow_stops_with_its_link(self):
        sh = FakeShell(workflow_ok=False)
        with self.assertRaisesRegex(SystemExit, "actions/runs/7"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("check-release"))

    def test_bad_arguments_are_refused(self):
        with self.assertRaisesRegex(SystemExit, "40-character"):
            publish.check_args("abc", "v1.0.0")
        with self.assertRaisesRegex(SystemExit, "stable version tag"):
            publish.check_args(COMMIT, "1.0.0-rc1")

    def test_the_allowed_files_are_the_template_and_license(self):
        template = set()
        for top, _, files in os.walk(os.path.join(publish.HERE, "repo")):
            for n in files:
                template.add(os.path.relpath(os.path.join(top, n), os.path.join(publish.HERE, "repo")))
        self.assertEqual(template | {"LICENSE"}, publish.ALLOWED)


if __name__ == "__main__":
    unittest.main()
