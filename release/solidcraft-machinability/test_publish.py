"""Tests of publish.py (CamCraftLabs#222) over the fake shell of fake_shell.py.

The fake answers the network, GitHub, cargo and SolidCraft calls; the local
file steps run for real, so the repository files are the real ones. The tests
cover the release flow, the build guards of publish.py and the finish path of
a published-but-uncatched release. Original tests.
"""

import os
import sys
import tempfile
import types
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import publish  # noqa: E402
from fake_shell import COMMIT, FakeShell, NOTES, OTHER, TODAY  # noqa: E402


class PublishTest(unittest.TestCase):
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

    def shell(self, **kw):
        return FakeShell(self.tmp.name, **kw)

    def later(self, **kw):
        return self.shell(exists=True, released=["v1.0.0"], version="1.0.1", **kw)

    def go(self, sh, *extra, tag="v1.0.0", notes=True, commit=COMMIT):
        argv = ["--commit", commit, "--tag", tag, *extra]
        if notes:
            argv += ["--notes", self.notes]
        publish.main(argv, sh=sh, today=TODAY)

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
        self.assertEqual(self.repo_files, publish.ALLOWED)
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

    def test_the_local_plugin_test_runs_on_the_files_that_ship(self):
        # The package folder holds a file the zip leaves out (package.rs leaves
        # tests/ and hidden files out of the zip), and the fake cli fails
        # `plugin test` unless its folder holds exactly the shipped set: the
        # zip's unpacked files plus the package's tests/. So a run that tested
        # the package folder, or tested before package, fails here.
        sh = self.shell(pkg_extra="build-info.txt")
        self.go(sh, "--go")
        package = next(i for i, c in enumerate(sh.calls) if c[0] == "cargo" and "package" in c)
        tested = next(i for i, c in enumerate(sh.calls) if c[:3] == ["solidcraft-cli", "plugin", "test"])
        self.assertLess(package, tested)
        self.assertTrue(sh.has("plugin", "test", "--require-cases"))
        self.assertTrue(sh.has("plugin", "check"))

    def test_a_package_without_a_tests_folder_is_refused(self):
        sh = self.shell(no_pkg_tests=True)
        with self.assertRaisesRegex(SystemExit, "no tests/ folder"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("plugin", "test"))
        self.assertFalse(sh.has("gh", "repo", "create"))

    def test_a_damaged_zip_stops_before_the_local_test(self):
        sh = self.shell(bad_crc=True)
        with self.assertRaisesRegex(SystemExit, "the zip is damaged at 'machinability.wasm'"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("plugin", "test"))
        self.assertFalse(sh.has("plugin", "check"))

    def test_a_zip_that_holds_a_tests_folder_is_refused(self):
        sh = self.shell(zip_has_tests=True)
        with self.assertRaisesRegex(SystemExit, "the zip holds a tests/ folder"):
            self.go(sh, "--go")
        self.assertFalse(sh.has("plugin", "test"))

    def test_a_zip_member_outside_the_folder_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            bad = os.path.join(d, "bad.zip")
            for i, name in enumerate(("/absolute.txt", "../escape.txt", "parent/../../escape.txt")):
                with zipfile.ZipFile(bad, "w") as z:
                    z.writestr(name, "x")
                with self.assertRaisesRegex(SystemExit, "member outside the folder", msg=name):
                    publish.unpack(bad, os.path.join(d, f"out{i}"))
            good = os.path.join(d, "good.zip")
            with zipfile.ZipFile(good, "w") as z:
                z.writestr("tests/case.json", "{}")
            publish.unpack(good, os.path.join(d, "out"))
            self.assertTrue(os.path.isfile(os.path.join(d, "out", "tests", "case.json")))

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

    def test_a_published_release_is_finished_without_a_new_push(self):
        # An earlier run stopped after publishing; the same command finishes it.
        sh = self.shell(exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0")
        self.go(sh, "--go", tag="v0.1.0")
        for words in (("build-package.sh",), ("git", "push"), ("git", "commit"), ("git", "tag"), ("gh", "run")):
            self.assertFalse(sh.has(*words), words)
        self.assertTrue(sh.has("check-release", "--stage", "published"))
        self.assertEqual(self.ran_dry_run, [])
        self.assertIn("finishing the check and the dry run", "\n".join(self.report))

    def test_finishing_a_published_release_runs_the_dry_run_from_the_one_before(self):
        sh = self.shell(exists=True, released=["v0.1.0", "v0.2.0"], version="0.2.0", tagged="0.2.0")
        self.go(sh, "--go", tag="v0.2.0")
        self.assertEqual(self.ran_dry_run, [(publish.PLUGIN_REPO, "v0.1.0", "v0.2.0")])

    def test_a_published_release_is_not_finished_when_it_is_not_ours(self):
        # Not a run that stopped after publishing: the tag points at a commit
        # main has moved on from. Refused with or without --go; nothing checked.
        sh = self.shell(exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0")
        sh.tag_sha["v0.1.0"] = OTHER
        with self.assertRaisesRegex(SystemExit, "not the repository's main"):
            self.go(sh, tag="v0.1.0")
        self.assertFalse(sh.has("gh", "release", "download"))

    def test_finishing_a_published_release_refuses_another_commit(self):
        # The guide: a pushed tag is never moved, so a run with another
        # --commit for that tag is refused. The tag's source.toml names it.
        sh = self.shell(exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0")
        with self.assertRaisesRegex(SystemExit, f"built from CamCraftLabs {COMMIT}"):
            self.go(sh, "--go", tag="v0.1.0", commit=OTHER)
        self.assertFalse(sh.has("gh", "release", "download"))
        self.assertFalse(sh.has("check-release"))

    def test_finishing_a_published_release_refuses_other_notes(self):
        sh = self.shell(exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0")
        other = os.path.join(self.tmp.name, "other.md")
        with open(other, "w") as f:
            f.write("- Different notes.\n")
        with self.assertRaisesRegex(SystemExit, "different section for 0.1.0"):
            publish.main(["--commit", COMMIT, "--tag", "v0.1.0", "--go", "--notes", other], sh=sh, today=TODAY)
        self.assertFalse(sh.has("gh", "release", "download"))

    def test_the_finish_path_without_go_is_read_only(self):
        # Without --go the finish path runs the read-only checks and prints
        # what it would do, as the module docstring says; nothing is built.
        sh = self.shell(exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0")
        self.go(sh, tag="v0.1.0")
        self.assertIn("would finish it", "\n".join(self.report))
        self.assertFalse(sh.has("build-package.sh"))
        self.assertFalse(sh.has("gh", "release", "download"))
        self.assertEqual(self.ran_dry_run, [])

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
            publish.only_allowed(repo)
            open(os.path.join(repo, "token.txt"), "w").close()
            with self.assertRaisesRegex(SystemExit, "extra \\['token.txt'\\]"):
                publish.only_allowed(repo)

    def test_a_secret_or_local_path_in_the_files_stops_it(self):
        bad = ["token: ghp_" + "a1" * 18, "-----BEGIN OPENSSH PRIVATE KEY-----", "see /Users/example/x",
               "key AKIA" + "A" * 16, "cd /home/example"]
        for line in bad:
            with tempfile.TemporaryDirectory() as repo:
                publish.Shell().run(["sh", os.path.join(publish.HERE, "make-repo.sh"), repo])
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
        self.assertEqual(template | {"LICENSE"}, publish.ALLOWED)


if __name__ == "__main__":
    unittest.main()
