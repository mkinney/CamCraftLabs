"""Tests of the nc2sc plugin's release files (CamCraftLabs#1166) over the fake shell of test_publish.py.
Its code is in mkinney/nc2sc, so a release has two commits: `--commit` of nc2sc and `--labs-commit` of
CamCraftLabs. The source check runs against real git repositories too. Original tests.
"""

import contextlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402
import publish  # noqa: E402
import rehearse  # noqa: E402
import source_repo  # noqa: E402
import workshop  # noqa: E402
from test_make_parametric import LicenseOnlyShell  # noqa: E402
from test_publish import COMMIT, OTHER, Base, git  # noqa: E402
from test_publish_plugins import pictures_of, shipped, template_of  # noqa: E402

NAME = "nc2sc"
REPO = "mkinney/solidcraft-nc2sc"
SOURCE = "mkinney/nc2sc"
LABS_COMMIT = "9876543210fedcba9876543210fedcba98765432"


class TwoSourcesShell(LicenseOnlyShell):
    """`on_main` answers for CamCraftLabs, `source_on_main` for the clone of nc2sc."""

    def __init__(self, tmp, source_on_main=True, **kw):
        super().__init__(tmp, **{"exists": True, "version": "0.1.0", "package_id": NAME, **kw})
        self.source_on_main = source_on_main

    def answer(self, a):
        if "merge-base" in a and a[2].endswith("source-clone"):
            return self.done(rc=0 if self.source_on_main else 1)
        if a[0] == "sh" and len(a) == 4:  # build-package.sh <out> <code>: the fake writes into <out>
            return super().answer(a[:3])
        return super().answer(a)

    def call(self, *words):
        return next(c for c in self.calls if all(any(w in x for x in c) for w in words))


class Nc2scBase(Base):
    def tearDown(self):
        plugins.use(publish, "machinability")
        super().tearDown()

    def fake(self, **kw):
        return TwoSourcesShell(self.tmp.name, **kw)

    def release(self, sh, *extra, labs=LABS_COMMIT, **kw):
        self.go(sh, "--plugin", NAME, *(["--labs-commit", labs] if labs else []), *extra, tag="v0.1.0", **kw)

    def refused(self, why, sh=None, **kw):
        sh = sh or self.fake()
        with self.assertRaisesRegex(SystemExit, why):
            self.release(sh, "--go", **kw)
        for words in (("build-package.sh",), ("git", "push"), ("git", "tag"), ("gh", "repo", "create")):
            self.assertFalse(sh.has(*words), words)
        return sh


class Release(Nc2scBase):
    def test_the_release_takes_the_code_from_nc2sc_and_the_folder_from_camcraftlabs(self):
        sh = self.fake()
        self.release(sh, "--go")
        self.assertEqual(sh.call("git", "clone")[-2], "https://github.com/mkinney/nc2sc.git")
        self.assertIn(LABS_COMMIT, sh.call("merge-base", publish.ROOT))
        self.assertIn(COMMIT, sh.call("merge-base", "source-clone"))
        self.assertIn(LABS_COMMIT, sh.call("archive", publish.ROOT))
        self.assertIn(COMMIT, sh.call("archive", "source-clone"))
        build = sh.call("build-package.sh")
        self.assertTrue(build[1].endswith("src/release/solidcraft-nc2sc/build-package.sh"), build)
        self.assertTrue(build[3].endswith("/code"), build)
        self.assertTrue(sh.has("package", "--repo", REPO))
        self.assertTrue(sh.has("plugin", "test", "--require-cases"))
        self.assertTrue(sh.has("git", "push", "origin", "v0.1.0"))
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertEqual(self.repo_files, shipped(NAME) | {"LICENSE", workshop.FILE})
        self.assertIn(f'repository = "{SOURCE}"\n', self.repo_seen["source.toml"])
        self.assertRegex(self.repo_seen["source.toml"], f'(?m)^commit = "{COMMIT}"$')
        self.assertRegex(self.repo_seen["source.toml"], f'(?m)^labs_commit = "{LABS_COMMIT}"$')
        self.assertIn(f"Release v0.1.0 from nc2sc {COMMIT[:12]}", sh.call("git", "commit")[-1])
        self.assertIn(f"code: {SOURCE} {COMMIT} is on its main", self.report)
        self.assertIn(f"source: CamCraftLabs {LABS_COMMIT} is on main", self.report)

    def test_without_go_nothing_is_pushed(self):
        sh = self.fake()
        self.release(sh)
        self.assertFalse(sh.has("git", "push"))
        self.assertIn("not pushed: run again with --go to publish v0.1.0", self.report)

    def test_a_commit_that_is_not_on_nc2sc_main_is_refused(self):
        self.refused(f"{COMMIT} is not on mkinney/nc2sc main", self.fake(source_on_main=False))

    def test_a_camcraftlabs_commit_that_is_not_on_main_is_refused(self):
        self.refused(f"{LABS_COMMIT} is not on CamCraftLabs main", self.fake(on_main=False))

    def test_each_commit_must_be_a_full_one(self):
        for bad in (COMMIT[:12], "main", "v0.1.0", COMMIT.upper()):
            sh = self.refused("--commit must be a full 40-character commit", commit=bad)
            self.assertFalse(sh.has("git", "clone"))
        for bad in (None, LABS_COMMIT[:12], "main"):
            self.refused("--labs-commit must be a full 40-character CamCraftLabs commit", labs=bad)

    def test_the_other_plugins_keep_one_commit_and_never_clone_a_source(self):
        self.assertEqual(plugins.SOURCES, {NAME: SOURCE})
        with self.assertRaisesRegex(SystemExit, "--labs-commit is only for a plugin whose code is in another"):
            self.go(self.shell(), "--labs-commit", LABS_COMMIT)
        self.assertEqual(publish.SOURCE_REPO, source_repo.LABS)
        sh = self.shell()
        self.go(sh)
        self.assertFalse(sh.has("git", "clone"))
        self.assertFalse(any(SOURCE in word for call in sh.calls for word in call))
        build = next(c for c in sh.calls if c[0] == "sh" and c[1].endswith("build-package.sh"))
        self.assertEqual(len(build), 3)

    def test_no_option_names_a_source_repository(self):
        for option in ("--source", "--source-repo", "--repository"):
            with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
                self.release(self.fake(), option, "someone/nc2sc")

    def test_a_published_release_is_finished_only_with_its_two_commits(self):
        def published():
            sh = self.fake(released=["v0.1.0"])
            os.makedirs(os.path.join(sh.remote, "x"))
            with open(os.path.join(sh.remote, "source.toml"), "w", encoding="utf-8") as f:
                f.write(f'repository = "{SOURCE}"\ncommit = "{COMMIT}"\nlabs_commit = "{LABS_COMMIT}"\n')
            sh.tag_sha["v0.1.0"] = sh.main_sha
            return sh

        sh = published()
        self.release(sh, "--go")
        self.assertTrue(any("published release checked" in line for line in self.report))
        self.assertFalse(sh.has("git", "push"))
        self.refused("published with another CamCraftLabs commit than --labs-commit", published(), labs=OTHER)
        self.refused(f"published from nc2sc {COMMIT}, not --commit {OTHER}", published(), commit=OTHER)


class WorkshopFile(Nc2scBase):
    def test_the_listing_shows_the_four_pictures_and_asks_for_nothing(self):
        self.release(self.fake())
        manifest = json.loads(self.repo_seen[workshop.FILE])
        self.assertEqual((manifest["id"], manifest["name"], manifest["version"], manifest["min_app_version"]),
                         (NAME, "nc2sc G-code Importer", "0.1.0", "0.67.0"))
        self.assertEqual(manifest["permissions"], [])
        self.assertEqual(manifest["category"], "importers")
        self.assertEqual(manifest["files"], [{"asset": "nc2sc-0.1.0.zip", "role": "package"}]
                         + [{"path": rel, "role": "image"} for rel in pictures_of(NAME)])
        self.assertEqual(pictures_of(NAME), [workshop.COVER, "docs/images/01-program-as-part.png",
                                             "docs/images/02-toolpath-by-tool.png",
                                             "docs/images/03-fault-and-message.png"])

    def test_the_summary_is_short_and_says_that_a_program_with_errors_is_shown(self):
        summary = workshop.META[NAME]["summary"]
        self.assertLessEqual(len(summary), 160)
        self.assertIn("errors are shown", summary)
        self.assertIn("with the line", summary)
        self.assertIsNone(re.search(r"(?i)translat|language|safe", summary))


class SourceCheck(unittest.TestCase):
    """clone_on_main against real repositories: only a commit of the source's main passes."""

    def test_only_a_commit_of_main_passes(self):
        with tempfile.TemporaryDirectory() as t:
            origin = os.path.join(t, "origin")
            os.makedirs(origin)
            git(origin, "init", "-q", "-b", "main")
            shas = {}
            for name, branch in (("old", None), ("main", None), ("side", "side")):
                if branch:
                    git(origin, "switch", "-q", "-c", branch)
                with open(os.path.join(origin, "name"), "w", encoding="utf-8") as f:
                    f.write(name)
                git(origin, "add", "-A")
                git(origin, "commit", "-q", "-m", name)
                shas[name] = git(origin, "rev-parse", "HEAD").strip()
            git(origin, "switch", "-q", "main")

            class Local(publish.Shell):
                def run(self, args, cwd=None, check=True):
                    args = [origin if a == f"https://github.com/{SOURCE}.git" else a for a in args]
                    return super().run(args, cwd=cwd, check=check)

            for n, (name, ok) in enumerate((("old", True), ("main", True), ("side", False), ("nowhere", False))):
                work = os.path.join(t, str(n))
                os.makedirs(work)
                sha = shas.get(name, OTHER)
                if ok:
                    clone = source_repo.clone_on_main(Local(), SOURCE, sha, work)
                    publish.snapshot(Local(), sha, os.path.join(work, "code"), clone)
                    with open(os.path.join(work, "code", "name"), encoding="utf-8") as f:
                        self.assertEqual(f.read(), name)
                else:
                    with self.assertRaisesRegex(SystemExit, f"{sha} is not on {SOURCE} main"):
                        source_repo.clone_on_main(Local(), SOURCE, sha, work)


class Rehearsal(Nc2scBase):
    def rehearse(self, sh, out):
        notes = os.path.join(publish.ROOT, "release/solidcraft-nc2sc/notes/0.1.0.md")
        with contextlib.redirect_stdout(io.StringIO()) as said:
            rehearse.main(["--plugin", NAME, "--commit", COMMIT, "--labs-commit", LABS_COMMIT, "--tag", "v0.1.0",
                           "--notes", notes, "--out", out], sh)
        return said.getvalue()

    def test_the_rehearsal_checks_nc2sc_main_and_writes_nothing(self):
        out = os.path.join(self.tmp.name, "prepared")
        sh = self.fake(on_main=False)
        said = self.rehearse(sh, out)
        self.assertIn(f"rehearsal of {LABS_COMMIT}: not checked to be on main", said)
        self.assertIn(f"code: {SOURCE} {COMMIT} is on its main", said)
        for words in (("git", "push"), ("git", "commit"), ("git", "tag"), ("gh", "repo", "create")):
            self.assertFalse(sh.has(*words), words)
        self.assertEqual(publish.repo_files_of(out), shipped(NAME) | {"LICENSE", workshop.FILE})
        with self.assertRaisesRegex(SystemExit, "is not on mkinney/nc2sc main"):
            self.rehearse(self.fake(source_on_main=False), os.path.join(self.tmp.name, "other"))

    def test_the_read_only_shell_takes_the_source_check_and_still_refuses_each_write(self):
        sh = rehearse.ReadOnlyShell()
        with tempfile.TemporaryDirectory() as t:
            git(t, "init", "-q", "-b", "main")
            git(t, "commit", "-q", "--allow-empty", "-m", "one")
            sh.run(["git", "clone", "--quiet", t, os.path.join(t, "clone")])
            sh.run(["git", "-C", os.path.join(t, "clone"), "merge-base", "--is-ancestor", "HEAD", "origin/main"])
        for args in (["git", "-C", ".", "push"], ["git", "-C", ".", "tag", "v0.1.0"], ["git", "push"],
                     ["git", "-C", ".", "commit"], ["gh", "release", "create", "v0.1.0"]):
            with self.assertRaisesRegex(SystemExit, "a rehearsal does not run"):
                sh.run(args)


class Template(unittest.TestCase):
    def read(self, rel):
        with open(os.path.join(template_of(NAME), rel), encoding="utf-8") as f:
            return f.read()

    def test_the_readme_says_what_it_is_not_and_where_the_code_is(self):
        readme = " ".join(self.read("README.md").split())
        for words in ("**It is not a safety check.**", f"https://github.com/{SOURCE}", "asks for no permission",
                      "You need SolidCraft 0.67.0 or later", "There is no default"):
            self.assertIn(words, readme)

    def test_the_issue_form_keeps_the_clean_room_rule(self):
        form = self.read(".github/ISSUE_TEMPLATE/bug.yml")
        self.assertIn("Never attach G-code made by Autodesk Fusion, HSMWorks or Inventor CAM", form)
        self.assertIn("probing macro", form)

    def test_the_template_passes_the_public_files_check(self):
        with tempfile.TemporaryDirectory() as t:
            repo = os.path.join(t, "repo")
            publish.Shell().run(["sh", os.path.join(template_of(NAME), "..", "make-repo.sh"), repo])
            plugin_json = {"id": NAME, "name": "nc2sc G-code Importer", "version": "0.1.0",
                           "min_host_version": "0.67.0"}
            workshop.write(repo, workshop.build(NAME, plugin_json, "v0.1.0", "nc2sc-0.1.0.zip",
                                                workshop.pictures_in(repo, NAME)))
            publish.only_allowed(repo, "v0.1.0")

    def test_the_build_script_refuses_a_checkout_without_the_plugin(self):
        script = os.path.join(template_of(NAME), "..", "build-package.sh")
        with tempfile.TemporaryDirectory() as t:
            for args, why in (([t], "usage"), ([t, t], "no plugin to package")):
                r = subprocess.run(["sh", script, *args], capture_output=True, text=True, check=False)
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(why, r.stderr)


if __name__ == "__main__":
    unittest.main()
