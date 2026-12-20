"""Tests of the Make Parametric plugin's release files (CamCraftLabs#742) over the fake shell of
test_publish.py: `publish.py --plugin make-parametric`, its Workshop file, its README, and the
rehearsal that CI runs. Original tests.
"""

import contextlib
import io
import json
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402
import publish  # noqa: E402
import rehearse  # noqa: E402
import workshop  # noqa: E402
from test_publish import COMMIT, Base, FakeShell, git  # noqa: E402
from test_publish_plugins import pictures_of, shipped, template_of  # noqa: E402

NAME = "make-parametric"
REPO = "mkinney/solidcraft-make-parametric"


class LicenseOnlyShell(FakeShell):
    """The plugin repository as it was created: a LICENSE on main, no release."""

    def make_remote(self, extra, tagged, tagged_commit):
        os.makedirs(self.remote)
        git(self.remote, "init", "--quiet", "-b", "main")
        with open(os.path.join(self.remote, "LICENSE"), "w", encoding="utf-8") as f:
            f.write("license\n")
        git(self.remote, "add", "-A")
        git(self.remote, "commit", "--quiet", "-m", "Initial commit")
        self.main_sha = git(self.remote, "rev-parse", "HEAD").strip()


class Release(Base):
    def tearDown(self):
        plugins.use(publish, "machinability")
        super().tearDown()

    def fake(self):
        return LicenseOnlyShell(self.tmp.name, exists=True, version="0.1.0", package_id=NAME)

    def test_the_first_release_fills_the_repository_that_has_only_a_license(self):
        sh = self.fake()
        self.go(sh, "--go", "--plugin", NAME, tag="v0.1.0")
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertTrue(sh.has("gh", "repo", "clone", REPO))
        self.assertTrue(sh.has("sh", "release/solidcraft-make-parametric/build-package.sh"))
        self.assertTrue(sh.has("package", "--repo", REPO))
        self.assertTrue(sh.has("git", "push", "origin", "v0.1.0"))
        self.assertEqual(self.repo_files, shipped(NAME) | {"LICENSE", workshop.FILE})
        self.assertIn(f'commit = "{COMMIT}"', self.repo_seen["source.toml"])
        self.assertIn("## [0.1.0] - ", self.repo_seen["CHANGELOG.md"])

    def test_without_go_nothing_is_pushed(self):
        sh = self.fake()
        self.go(sh, "--plugin", NAME, tag="v0.1.0")
        self.assertFalse(sh.has("git", "push"))
        self.assertIn("not pushed: run again with --go to publish v0.1.0", self.report)

    def test_the_workshop_file_names_the_plugin_and_asks_for_nothing(self):
        self.go(self.fake(), "--plugin", NAME, tag="v0.1.0")
        manifest = json.loads(self.repo_seen[workshop.FILE])
        self.assertEqual((manifest["id"], manifest["name"], manifest["version"], manifest["min_app_version"]),
                         (NAME, "Make Parametric", "0.1.0", "0.67.0"))
        self.assertEqual(manifest["permissions"], [])
        self.assertEqual(manifest["files"], [{"asset": "make-parametric-0.1.0.zip", "role": "package"}]
                         + [{"path": rel, "role": "image"} for rel in pictures_of(NAME)])
        self.assertEqual(manifest["files"][1]["path"], workshop.COVER)


class Rehearsal(Base):
    def tearDown(self):
        plugins.use(publish, "machinability")
        super().tearDown()

    def test_a_rehearsal_runs_the_release_steps_and_never_claims_main(self):
        sh = LicenseOnlyShell(self.tmp.name, exists=True, version="0.1.0", package_id=NAME, on_main=False)
        notes = os.path.join(self.tmp.name, "notes.md")
        with open(notes, "w", encoding="utf-8") as f:
            f.write("- First.\n")
        out = os.path.join(self.tmp.name, "prepared")
        with contextlib.redirect_stdout(io.StringIO()) as said:
            rehearse.main(["--plugin", NAME, "--commit", COMMIT, "--tag", "v0.1.0", "--notes", notes,
                           "--out", out], sh)
        self.assertIn(f"rehearsal of {COMMIT}: not checked to be on main", said.getvalue())
        self.assertNotIn("is on main", said.getvalue())
        self.assertIn("nothing was committed, pushed or published", said.getvalue())
        self.assertTrue(sh.has("plugin", "test", "--require-cases"))
        for words in (("git", "push"), ("git", "commit"), ("git", "tag"), ("gh", "repo", "create")):
            self.assertFalse(sh.has(*words), words)
        self.assertEqual(publish.repo_files_of(out), shipped(NAME) | {"LICENSE", workshop.FILE})
        # publish.py's own steps are back: it still refuses a commit that is not on main.
        with self.assertRaisesRegex(SystemExit, "is not on CamCraftLabs main"):
            self.go(sh, "--plugin", NAME, tag="v0.1.0")

    def test_a_rehearsal_has_no_go_and_refuses_each_command_that_writes(self):
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            rehearse.main(["--plugin", NAME, "--commit", COMMIT, "--tag", "v0.1.0", "--notes", "n", "--go"])
        sh = rehearse.ReadOnlyShell()
        for args in (["git", "push", "origin", "v0.1.0"], ["git", "tag", "v0.1.0"], ["gh", "repo", "create", REPO],
                     ["gh", "release", "create", "v0.1.0"], ["gh", "run", "rerun", "1"], ["git", "-C", ".", "push"],
                     ["gh", "api", "user"]):
            with self.assertRaisesRegex(SystemExit, "a rehearsal does not run"):
                sh.run(args)


class Text(unittest.TestCase):
    def setUp(self):
        with open(os.path.join(template_of(NAME), "README.md"), encoding="utf-8") as f:
            self.readme = f.read()

    def test_the_readme_has_three_steps_and_the_limits(self):
        heads = re.findall(r"(?m)^## (.+)$", self.readme)
        for head in ("Three steps", "Install", "Limits", "Updates", "About"):
            self.assertIn(head, heads)
        steps = self.readme.split("## Three steps\n")[1].split("\n## ")[0]
        self.assertEqual(re.findall(r"(?m)^(\d)\. ", steps), ["1", "2", "3"])

    def test_the_readme_names_the_buttons_and_the_minimum_of_the_plugin(self):
        crate = os.path.join(publish.ROOT, "crates", "make-parametric-plugin")
        with open(os.path.join(crate, "locales", "en.json"), encoding="utf-8") as f:
            text = json.load(f)
        for key in ("panel.button.scan", "panel.button.apply", "panel.button.rename", "ribbon.label", "panel.col.used_by"):
            self.assertIn(f"**{text[key]}**", self.readme, key)
        with open(os.path.join(crate, "src", "manifest.rs"), encoding="utf-8") as f:
            least = re.search(r'MIN_HOST_VERSION: &str = "([^"]+)"', f.read()).group(1)
        self.assertIn(f"You need SolidCraft {least} or later", self.readme)

    def test_the_template_passes_the_public_files_check(self):
        with tempfile.TemporaryDirectory() as t:
            repo = os.path.join(t, "repo")
            publish.Shell().run(["sh", os.path.join(template_of(NAME), "..", "make-repo.sh"), repo])
            plugin_json = {"id": NAME, "name": "Make Parametric", "version": "0.1.0", "min_host_version": "0.67.0"}
            workshop.write(repo, workshop.build(NAME, plugin_json, "v0.1.0", "make-parametric-0.1.0.zip",
                                                workshop.pictures_in(repo, NAME)))
            publish.only_allowed(repo, "v0.1.0")


if __name__ == "__main__":
    unittest.main()
