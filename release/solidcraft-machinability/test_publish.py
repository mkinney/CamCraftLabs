"""Tests of publish.py (CamCraftLabs#222) over a fake shell.

Network, GitHub, cargo and SolidCraft calls are answered by the fake; the
local file steps (make-repo.sh, git init/add/status/commit/tag/rev-parse in the
scratch repository) run for real, so the repository files are the real ones.
The plugin repository on GitHub is a real local git repository that the fake
"clones". Original tests.
"""

import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import types
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import example_files  # noqa: E402
import publish  # noqa: E402
import test_workshop  # noqa: E402

COMMIT = "1234567890abcdef1234567890abcdef12345678"
OTHER = "abcdefabcdefabcdefabcdefabcdefabcdefabcd"
NOTES = "- First release.\n"
TODAY = "2026-12-11"
REAL = {("sh", "make-repo.sh"), ("git", "init"), ("git", "add"), ("git", "status"), ("git", "commit"),
        ("git", "tag"), ("git", "rev-parse")}


def git(cwd, *args):
    who = ["-c", "user.name=t", "-c", "user.email=t@example.invalid"]
    return subprocess.run(["git", *who, *args], cwd=cwd, check=True, capture_output=True, text=True).stdout


class FakeShell:
    """released: tags with a published release. tagged: a version whose tag is
    pushed with no release, its commit made as publish.py makes it from
    `tagged_commit`. run_state: the tag's last workflow run."""

    def __init__(self, tmp, exists=False, released=(), on_main=True, plugin_test_ok=True, workflow_ok=True,
                 version="1.0.0", clone_extra=None, package_id="machinability", zips=1, tagged=None,
                 tagged_commit=COMMIT, run_state=("completed", "success")):
        self.calls = []
        self.exists, self.released, self.on_main = exists, list(released), on_main
        self.plugin_test_ok, self.workflow_ok, self.version = plugin_test_ok, workflow_ok, version
        self.package_id, self.zips, self.run_state = package_id, zips, run_state
        self.tag_sha = {}
        self.remote = os.path.join(tempfile.mkdtemp(dir=tmp), "remote")
        if exists:
            self.make_remote(clone_extra, tagged, tagged_commit)

    def make_remote(self, extra, tagged, tagged_commit):
        publish.Shell().run(["sh", os.path.join(publish.HERE, "make-repo.sh"), self.remote])
        git(self.remote, "init", "--quiet", "-b", "main")
        test_workshop.add_to(self.remote)  # the file the release before this one wrote (CamCraftLabs#558)
        with open(os.path.join(self.remote, "CHANGELOG.md"), "a") as f:
            f.write("\n## [1.0.0] - 2026-12-10\n\nFirst release.\n")
        if not tagged:
            with open(os.path.join(self.remote, "README.md"), "w") as f:
                f.write("old readme\n")
        if extra:
            open(os.path.join(self.remote, extra), "w").close()
        git(self.remote, "add", "-A")
        git(self.remote, "commit", "--quiet", "-m", "1.0.0")
        if tagged:
            publish.set_source(self.remote, tagged_commit)
            publish.add_notes(self.remote, tagged, NOTES, TODAY)
            test_workshop.add_to(self.remote, self.package_id, "v" + tagged)
            git(self.remote, "add", "-A")
            git(self.remote, "commit", "--quiet", "-m", tagged)
            self.tag_sha["v" + tagged] = git(self.remote, "rev-parse", "HEAD").strip()
        self.main_sha = git(self.remote, "rev-parse", "HEAD").strip()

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

    def index(self, *words):
        return next(i for i, c in enumerate(self.calls) if all(w in c for w in words))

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
            tag = a[-1].rsplit("/", 1)[1]
            sha = self.tag_sha.get(tag) or ("f" * 40 if tag in self.released else None)
            return self.done(f"{sha}\trefs/tags/{tag}\n" if sha else "")
        if a[0] == "sh":  # build-package.sh writes the package folder
            for name in ("plugin.json", "machinability.wasm", "tests/case.json"):
                os.makedirs(os.path.dirname(os.path.join(a[-1], name)), exist_ok=True)
                open(os.path.join(a[-1], name), "w").close()
            return self.done()
        if a[0] == "solidcraft-cli":
            return self.done(rc=0 if (a[2] != "test" or self.plugin_test_ok) else 1)
        if a[0] == "cargo":
            sub = a[a.index("--") + 1]
            if sub == "package":
                v, out = self.version, a[a.index("--out") + 1]
                asset = f"{self.package_id}-{v}.zip"  # a real zip, without tests/ and hidden files
                os.makedirs(out, exist_ok=True)
                with zipfile.ZipFile(os.path.join(out, asset), "w") as z:
                    z.writestr("plugin.json", json.dumps(dict(test_workshop.PLUGIN_JSON.get(self.package_id, test_workshop.PLUGIN_JSON['machinability']), version=v)))
                    z.writestr("machinability.wasm", "wasm")
                return self.done(f"id={self.package_id}\nversion={v}\nasset={asset}\nsha256={'ab' * 32}\n")
            if sub == "notes":
                with open(a[a.index("--changelog") + 1]) as f:
                    log = f.read()
                return self.done("notes", 0 if publish.has_section(log, publish.bare(a[-1])) else 1)
            return self.done("ok (published): machinability-1.0.0.zip")
        if head == ["gh", "repo"] and a[2] == "view":
            return self.done(rc=0 if self.exists else 1)
        if head == ["gh", "repo"] and a[2] == "clone":
            shutil.copytree(self.remote, a[4])
            return self.done()
        if head == ["gh", "api"] and a[2] == "user":
            return self.done(json.dumps({"login": "someone", "id": 42}))
        if head == ["gh", "api"] and any(x.endswith("/git/ref/heads/main") for x in a):
            return self.done(self.main_sha)
        if head == ["gh", "api"] and any("/contents/source.toml?ref=" in x for x in a):
            with open(os.path.join(self.remote, "source.toml")) as f:  # the tag is main here
                return self.done(f.read())
        if head == ["gh", "api"]:
            top = publish.newest(self.released)
            return self.done(top or "", 0 if top else 1)
        if head == ["gh", "run"] and a[2] == "list":
            status, conclusion = self.run_state
            return self.done(json.dumps([{"databaseId": 7, "status": status, "conclusion": conclusion}]))
        if head == ["gh", "run"] and a[2] == "watch":
            return self.done(rc=0 if self.workflow_ok else 1)
        if head == ["gh", "release"] and a[2] == "list":
            return self.done("".join(t + "\n" for t in self.released))
        if head == ["gh", "release"] and a[2] == "download":
            down = a[a.index("-D") + 1]
            os.makedirs(down)
            for n in range(self.zips):
                open(os.path.join(down, f"machinability-1.0.{n}.zip"), "wb").close()
            return self.done()
        if head == ["gh", "release"]:
            return self.done("{}")
        return self.done()  # git push, git fetch, gh repo create, gh run rerun


class Base(unittest.TestCase):
    """The fake shell, the --go runner and the kept report; no tests."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.notes = os.path.join(self.tmp.name, "notes.md")
        with open(self.notes, "w") as f:
            f.write(NOTES)
        self.ran_dry_run = []
        self.real_dry_run = publish.dry_run.dry_run
        publish.dry_run.dry_run = lambda cli, repo, old, new, work: self.ran_dry_run.append((repo, old, new)) or ["ok"]
        self.real_release = publish.release
        self.repo_seen, self.repo_files, self.report = {}, set(), []

        def keep(sh, a, work, today):
            try:
                self.report = self.real_release(sh, a, work, today)
                return self.report
            finally:
                repo = os.path.join(work, "repo")
                if os.path.isdir(repo):
                    self.repo_files = publish.repo_files_of(repo)
                for name in ("source.toml", "CHANGELOG.md", "README.md", "solidcraft-workshop.json"):
                    path = os.path.join(repo, name)
                    if os.path.exists(path):
                        with open(path) as f:
                            self.repo_seen[name] = f.read()
        publish.release = keep

    def tearDown(self):
        publish.dry_run.dry_run = self.real_dry_run
        publish.release = self.real_release
        self.tmp.cleanup()

    def shell(self, **kw):
        return FakeShell(self.tmp.name, **kw)

    def later(self, **kw):
        return self.shell(exists=True, released=["v1.0.0"], version="1.0.1", **kw)

    def go(self, sh, *extra, tag="v1.0.0", notes=True, commit=COMMIT):
        argv = ["--commit", commit, "--tag", tag, *extra]
        if notes:
            argv += ["--notes", self.notes]
        publish.main(argv, sh=sh, today=TODAY)


class PublishTest(Base):
    def test_without_go_nothing_is_pushed_or_created(self):
        sh = self.shell()
        self.go(sh)
        self.assertTrue(sh.has("plugin", "test", "--require-cases"))
        self.assertTrue(sh.has("plugin", "check"))
        self.assertFalse(sh.has("git", "push"))
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertIn(f'commit = "{COMMIT}"', self.repo_seen["source.toml"])
        self.assertIn("## [1.0.0] - 2026-12-11\n\n- First release.", self.repo_seen["CHANGELOG.md"])

    def test_first_release_creates_the_public_repository_and_checks_the_release(self):
        sh = self.shell()
        self.go(sh, "--go")
        create = next(c for c in sh.calls if c[:3] == ["gh", "repo", "create"])
        self.assertIn("--public", create)
        self.assertIn(publish.PLUGIN_REPO, create)
        names = [" ".join(c[:3]) for c in sh.calls]
        order = [names.index(n) for n in ("solidcraft-cli plugin test", "gh repo create", "git tag v1.0.0",
                                          "gh run watch", "gh release download")]
        self.assertEqual(order, sorted(order))
        self.assertTrue(sh.has("check-release", "--stage", "published", "--latest-tag"))
        self.assertFalse(sh.has("gh", "run", "rerun"))
        self.assertEqual(self.ran_dry_run, [])

    def test_a_later_release_updates_the_repository_and_runs_the_dry_run(self):
        sh = self.later()
        self.go(sh, "--go", tag="v1.0.1")
        self.assertTrue(sh.has("git", "push", "HEAD:main"))
        self.assertFalse(sh.has("gh", "repo", "create"))
        # The reviewed files replace the repository's copies; history stays.
        self.assertNotEqual(self.repo_seen["README.md"], "old readme\n")
        self.assertIn("## [1.0.0]", self.repo_seen["CHANGELOG.md"])
        self.assertIn("## [1.0.1]", self.repo_seen["CHANGELOG.md"])
        self.assertEqual(self.ran_dry_run, [(publish.PLUGIN_REPO, "v1.0.0", "v1.0.1")])

    def test_a_file_the_template_no_longer_has_is_removed(self):
        # A renamed or dropped template file does not stay behind in the repository.
        sh = self.later(clone_extra="ci/install-solidcraft-cli.sh")
        self.go(sh, tag="v1.0.1")
        import repo_files  # the install screenshots (CamCraftLabs#319) go public too

        images = repo_files.images_of(os.path.join(publish.HERE, "repo"))
        self.assertEqual(self.repo_files, publish.CORE | publish.EXTRAS["machinability"] | images
                         | example_files.of(self.repo_files))
        self.assertIn("not allowed there: ci/install-solidcraft-cli.sh", "\n".join(self.report))
        self.assertTrue(sh.has("git", "commit"))

    def test_a_commit_not_on_main_is_refused_before_building(self):
        sh = self.shell(on_main=False)
        with self.assertRaisesRegex(SystemExit, "not on CamCraftLabs main"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("build-package.sh"))

    def test_a_failing_plugin_test_publishes_nothing(self):
        sh = self.shell(plugin_test_ok=False)
        with self.assertRaises(SystemExit):
            self.go(sh, "--go")
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertFalse(sh.has("git", "push"))

    def test_a_released_or_older_tag_is_refused_before_building(self):
        for tag in ("v1.0.0", "v0.9.0", "v1.0.2"):
            sh = self.shell(exists=True, released=["v1.0.0", "v1.1.0"])
            with self.assertRaisesRegex(SystemExit, "not newer than the published release v1.1.0"):
                self.go(sh, "--go", tag=tag)
            self.assertFalse(sh.has("build-package.sh"), tag)
            self.assertFalse(sh.has("git", "push"), tag)

    def test_a_stopped_release_is_finished_without_a_new_push(self):
        # The earlier --go pushed main and the tag, then its workflow failed.
        sh = self.later(tagged="1.0.1", run_state=("completed", "failure"))
        self.go(sh, "--go", tag="v1.0.1")
        self.assertFalse(sh.has("git", "push"))
        self.assertFalse(sh.has("git", "commit"))
        self.assertFalse(sh.has("git", "tag"))
        self.assertLess(sh.index("gh", "run", "rerun", "7", "--failed"), sh.index("gh", "run", "watch"))
        self.assertTrue(sh.has("check-release", "--stage", "published"))
        self.assertEqual(self.ran_dry_run, [(publish.PLUGIN_REPO, "v1.0.0", "v1.0.1")])

    def test_a_stopped_release_whose_workflow_still_runs_is_only_watched(self):
        sh = self.later(tagged="1.0.1", run_state=("in_progress", ""))
        self.go(sh, "--go", tag="v1.0.1", notes=False)
        self.assertFalse(sh.has("gh", "run", "rerun"))
        self.assertTrue(sh.has("gh", "run", "watch"))

    def test_a_pushed_tag_of_another_commit_is_never_moved(self):
        sh = self.later(tagged="1.0.1", tagged_commit=OTHER)
        with self.assertRaisesRegex(SystemExit, "a pushed tag is never moved"):
            self.go(sh, "--go", tag="v1.0.1")
        self.assertFalse(sh.has("git", "push"))
        self.assertFalse(sh.has("gh", "run"))

    def test_changelog_notes_are_required_once(self):
        with self.assertRaisesRegex(SystemExit, "give --notes"):
            self.go(self.shell(), notes=False)
        # 1.0.0 is already in the cloned changelog, with other text.
        with self.assertRaisesRegex(SystemExit, "different section"):
            self.go(self.shell(exists=True, released=[]))

    def test_only_the_allowed_files_go_public(self):
        sh = self.later(clone_extra="token.txt")
        self.go(sh, tag="v1.0.1")  # removed: token.txt is not a template file
        self.assertNotIn("token.txt", self.repo_files)
        self.assertIn("not allowed there: token.txt", "\n".join(self.report))
        with tempfile.TemporaryDirectory() as repo:
            publish.Shell().run(["sh", os.path.join(publish.HERE, "make-repo.sh"), repo])
            with self.assertRaisesRegex(SystemExit, "missing \\['solidcraft-workshop.json'\\]"):
                publish.only_allowed(repo)  # the release writes it (CamCraftLabs#558)
            test_workshop.add_to(repo)
            publish.only_allowed(repo)
            open(os.path.join(repo, "token.txt"), "w").close()
            with self.assertRaisesRegex(SystemExit, "extra \\['token.txt'\\]"):
                publish.only_allowed(repo)

    def test_a_secret_or_local_path_in_the_files_stops_it(self):
        bad = ["token: ghp_" + "a1" * 18, "-----BEGIN OPENSSH PRIVATE KEY-----", "see /Users/example/x",
               "key AKIA" + "A" * 16, "cd /home/example", r"see C:\Users\Example\x", r"see c:\\users\\example\\x",
               "see d:/users/example/x", r"see \\server\Users\example"]
        for line in bad:
            with tempfile.TemporaryDirectory() as repo:
                publish.Shell().run(["sh", os.path.join(publish.HERE, "make-repo.sh"), repo])
                test_workshop.add_to(repo)
                with open(os.path.join(repo, "README.md"), "a") as f:
                    f.write(line + "\n")
                with self.assertRaisesRegex(SystemExit, "README.md:\\d+ looks like", msg=line):
                    publish.only_allowed(repo)

    def test_a_failed_workflow_stops_with_its_link(self):
        sh = self.shell(workflow_ok=False)
        with self.assertRaisesRegex(SystemExit, "actions/runs/7"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("check-release"))

    def test_a_release_with_two_zips_is_refused(self):
        sh = self.shell(zips=2)
        with self.assertRaisesRegex(SystemExit, "has 2 .zip assets"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("check-release"))

    def test_a_package_with_another_id_is_refused_before_publishing(self):
        sh = self.shell(package_id="other")
        with self.assertRaisesRegex(SystemExit, "package id is 'other'"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertFalse(sh.has("plugin", "check"))

    def test_bad_arguments_are_refused(self):
        with self.assertRaisesRegex(SystemExit, "40-character"):
            publish.check_args("abc", "v1.0.0")
        with self.assertRaisesRegex(SystemExit, "stable version tag"):
            publish.check_args(COMMIT, "1.0.0-rc1")

    def test_an_old_python_is_refused_with_the_reason(self):
        with self.assertRaisesRegex(SystemExit, "extraction filters"):
            publish.need_tar_filters(types.SimpleNamespace())
        publish.need_tar_filters()

    def test_versions_order_numerically(self):
        self.assertEqual(publish.newest(["v1.9.0", "v1.10.0", "notes", "v1.2.0"]), "v1.10.0")
        self.assertIsNone(publish.newest([]))
        publish.must_be_newer("v1.10.1", ["v1.9.0", "v1.10.0"])

    def test_the_allowed_files_are_the_template_and_license(self):
        template = set()
        for top, _, files in os.walk(os.path.join(publish.HERE, "repo")):
            for n in files:
                template.add(os.path.relpath(os.path.join(top, n), os.path.join(publish.HERE, "repo")))
        import repo_files  # the install screenshots (CamCraftLabs#319) go public too

        images = repo_files.images_of(os.path.join(publish.HERE, "repo"))
        self.assertEqual(template | {"LICENSE", test_workshop.workshop.FILE}, publish.CORE | publish.EXTRAS["machinability"] | images
                         | example_files.of(template))


if __name__ == "__main__":
    unittest.main()
