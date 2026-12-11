"""Tests of publish.py (CamCraftLabs#222): the local test on the files that
ship, and the finish path of a published release. Same fake shell as
test_publish.py. Original tests.
"""

import os
import sys
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import publish  # noqa: E402
from test_publish import COMMIT, OTHER, Base, FakeShell  # noqa: E402

SHIPPED = {"plugin.json", "machinability.wasm", "tests/case.json"}


def files_under(top):
    return {os.path.relpath(os.path.join(d, n), top).replace(os.sep, "/")
            for d, _, names in os.walk(top) for n in names}


class ShippedShell(FakeShell):
    """The package folder has a file the zip leaves out, so a `plugin test` on
    the package folder sees another set of files than one on the unpacked zip.
    members: the zip's members instead of the fake's; damage: bytes to change
    in the written zip; no_tests: build-package.sh writes no tests/."""

    def __init__(self, tmp, members=None, damage=None, no_tests=False, **kw):
        super().__init__(tmp, **kw)
        self.members, self.damage, self.no_tests, self.tested = members, damage, no_tests, []

    def answer(self, a):
        if a[0] == "solidcraft-cli" and a[2] == "test":
            self.tested.append((a[3], files_under(a[3])))
        r = super().answer(a)
        if a[0] == "sh":
            open(os.path.join(a[-1], "left-out-of-the-zip.txt"), "w").close()
            if self.no_tests:
                os.remove(os.path.join(a[-1], "tests", "case.json"))
                os.rmdir(os.path.join(a[-1], "tests"))
        if a[0] == "cargo" and a[a.index("--") + 1] == "package":
            path = os.path.join(a[a.index("--out") + 1], f"machinability-{self.version}.zip")
            if self.members is not None:
                with zipfile.ZipFile(path, "w") as z:
                    for name, data in self.members.items():
                        z.writestr(name, data)
            if self.damage:
                with open(path, "rb") as f:
                    data = f.read()
                with open(path, "wb") as f:
                    f.write(data.replace(*self.damage))
        return r


class BuildTest(Base):
    def build_shell(self, **kw):
        return ShippedShell(self.tmp.name, **kw)

    def test_plugin_test_runs_on_the_unpacked_zip_plus_tests_after_packaging(self):
        sh = self.build_shell()
        self.go(sh)
        [(folder, files)] = sh.tested
        self.assertEqual(os.path.basename(folder), "shipped")
        self.assertEqual(files, SHIPPED)  # not the package folder's left-out-of-the-zip.txt
        self.assertLess(sh.index("cargo", "package"), sh.index("plugin", "test"))
        self.assertLess(sh.index("plugin", "test"), sh.index("plugin", "check"))

    def test_a_zip_member_outside_the_folder_is_refused(self):
        for name in ("../escape.txt", "/abs.txt", "a/../../escape.txt"):
            sh = self.build_shell(members={"plugin.json": "{}", name: "x"})
            with self.assertRaisesRegex(SystemExit, "member outside the folder"):
                self.go(sh)
            self.assertEqual(sh.tested, [], name)

    def test_a_damaged_zip_is_named_before_it_is_unpacked(self):
        sh = self.build_shell(members={"plugin.json": "{}", "machinability.wasm": "wasm-bytes-here"},
                              damage=(b"wasm-bytes-here", b"WASM-BYTES-HERE"))
        with self.assertRaisesRegex(SystemExit, "damaged at 'machinability.wasm'"):
            self.go(sh)
        self.assertEqual(sh.tested, [])

    def test_a_package_without_tests_is_refused(self):
        sh = self.build_shell(no_tests=True)
        with self.assertRaisesRegex(SystemExit, "no tests/ folder"):
            self.go(sh)
        self.assertEqual(sh.tested, [])

    def test_a_zip_with_its_own_tests_folder_is_refused_with_the_reason(self):
        sh = self.build_shell(members={"plugin.json": "{}", "tests/case.json": "{}"})
        with self.assertRaisesRegex(SystemExit, "the zip has a tests/ folder"):
            self.go(sh)
        self.assertEqual(sh.tested, [])


class FinishTest(Base):
    def published(self, **kw):
        return self.shell(exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0", **kw)

    def test_a_published_release_is_finished_without_a_new_push(self):
        # An earlier run stopped after publishing; the same command finishes it.
        sh = self.published()
        self.go(sh, "--go", tag="v0.1.0")
        for words in (("build-package.sh",), ("git", "push"), ("git", "commit"), ("git", "tag"), ("gh", "run")):
            self.assertFalse(sh.has(*words), words)
        self.assertTrue(sh.has("check-release", "--stage", "published"))
        self.assertEqual(self.ran_dry_run, [])
        report = "\n".join(self.report)
        self.assertIn("finishing the check and the dry run", report)
        self.assertIn("--notes not used", report)

    def test_finishing_a_published_release_runs_the_dry_run_from_the_one_before(self):
        sh = self.shell(exists=True, released=["v0.1.0", "v0.2.0"], version="0.2.0", tagged="0.2.0")
        self.go(sh, "--go", tag="v0.2.0")
        self.assertEqual(self.ran_dry_run, [(publish.PLUGIN_REPO, "v0.1.0", "v0.2.0")])

    def test_without_go_the_read_only_checks_run_and_nothing_is_checked(self):
        sh = self.published()
        with self.assertRaisesRegex(SystemExit, f"published from {COMMIT}: run again with --go"):
            self.go(sh, tag="v0.1.0")
        self.assertTrue(sh.has("contents/source.toml?ref=v0.1.0"))
        self.assertFalse(sh.has("gh", "release", "download"))

    def test_a_published_release_is_not_finished_when_its_tag_is_not_main(self):
        # The tag points at a commit main has moved on from; told so with or without --go.
        for extra in (("--go",), ()):
            sh = self.published()
            sh.tag_sha["v0.1.0"] = OTHER
            with self.assertRaisesRegex(SystemExit, "not the repository's main"):
                self.go(sh, *extra, tag="v0.1.0")
            self.assertFalse(sh.has("gh", "release", "download"))

    def test_a_published_release_of_another_commit_is_refused(self):
        # source.toml at the tag names another CamCraftLabs commit than --commit.
        sh = self.published(tagged_commit=OTHER)
        with self.assertRaisesRegex(SystemExit, f"published from CamCraftLabs {OTHER}, not --commit {COMMIT}"):
            self.go(sh, "--go", tag="v0.1.0")
        self.assertFalse(sh.has("gh", "release", "download"))
        self.assertEqual(self.ran_dry_run, [])


if __name__ == "__main__":
    unittest.main()
