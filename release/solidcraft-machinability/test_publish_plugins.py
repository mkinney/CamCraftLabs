"""Tests of publish.py's `--plugin` choice (CamCraftLabs#371) over the fake shell of
test_publish.py: the Moldability plugin is released from release/solidcraft-moldability into
mkinney/solidcraft-moldability, whose repository the owner created empty. Original tests.
"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402
import publish  # noqa: E402
from test_publish import COMMIT, Base, FakeShell, git  # noqa: E402

MOLD_REPO = "mkinney/solidcraft-moldability"


class EmptyRemoteShell(FakeShell):
    """The plugin repository exists on GitHub with no commit and no release."""

    def make_remote(self, extra, tagged, tagged_commit):
        os.makedirs(self.remote)
        git(self.remote, "init", "--quiet", "-b", "main")
        self.main_sha = None


class PluginChoiceTest(Base):
    def tearDown(self):
        plugins.use(publish, "machinability")
        super().tearDown()

    def test_the_default_is_machinability(self):
        self.go(self.shell(), "--go")
        self.assertEqual(publish.PLUGIN_REPO, "mkinney/solidcraft-machinability")
        self.assertEqual(publish.PLUGIN_ID, "machinability")
        self.assertEqual(publish.REL, "release/solidcraft-machinability")

    def test_moldability_points_every_name_at_its_own_repository(self):
        plugins.use(publish, "moldability")
        self.assertEqual(publish.PLUGIN_REPO, MOLD_REPO)
        self.assertEqual(publish.PLUGIN_ID, "moldability")
        self.assertEqual(publish.dry_run.PLUGIN_ID, "moldability")
        self.assertEqual(publish.REL, "release/solidcraft-moldability")
        self.assertTrue(os.path.isdir(os.path.join(publish.ROOT, publish.REL, "repo")))
        with self.assertRaisesRegex(SystemExit, "--plugin must be one of"):
            plugins.use(publish, "moldmaker")

    def test_first_release_into_the_empty_repository_pushes_the_reviewed_files(self):
        sh = EmptyRemoteShell(self.tmp.name, exists=True, version="0.1.0", package_id="moldability")
        self.go(sh, "--go", "--plugin", "moldability", tag="v0.1.0")
        # The repository exists, so it is cloned and pushed to, never created.
        self.assertFalse(sh.has("gh", "repo", "create"))
        self.assertTrue(sh.has("gh", "repo", "clone", MOLD_REPO))
        self.assertTrue(sh.has("git", "push", "origin", "HEAD:main"))
        self.assertTrue(sh.has("git", "push", "origin", "v0.1.0"))
        self.assertTrue(sh.has("plugin", "test", "--require-cases"))
        # Built from the moldability release folder, packaged for its repository.
        self.assertTrue(sh.has("sh", "release/solidcraft-moldability/build-package.sh"))
        self.assertTrue(sh.has("package", "--repo", MOLD_REPO))
        self.assertEqual(self.repo_files, publish.CORE)  # moldability ships no extras
        self.assertIn(f'commit = "{COMMIT}"', self.repo_seen["source.toml"])
        self.assertIn("## [0.1.0] - 2026-12-11", self.repo_seen["CHANGELOG.md"])
        self.assertIn("# Moldability for SolidCraft", self.repo_seen["README.md"])
        self.assertIn(f"pushed v0.1.0 to {MOLD_REPO}", self.report)
        self.assertTrue(any("needs an earlier release" in line for line in self.report))

    def test_a_package_with_another_id_is_refused(self):
        sh = EmptyRemoteShell(self.tmp.name, exists=True, version="0.1.0", package_id="machinability")
        with self.assertRaisesRegex(SystemExit, "the package id is 'machinability', not 'moldability'"):
            self.go(sh, "--go", "--plugin", "moldability", tag="v0.1.0")
        self.assertFalse(sh.has("git", "push"))

    def refused_by_hand(self, *plugin):
        # v0.1.0 is published, but the repository's main moved on: not a stopped run.
        sh = FakeShell(self.tmp.name, exists=True, released=["v0.1.0"], version="0.1.0", tagged="0.1.0")
        sh.main_sha = "e" * 40
        with self.assertRaisesRegex(SystemExit, "check the release by hand") as said:
            self.go(sh, "--go", *plugin, tag="v0.1.0")
        self.assertFalse(sh.has("git", "push"))
        return str(said.exception)

    def test_a_release_checked_by_hand_points_to_its_own_plugin_s_guide(self):
        self.assertIn("(docs/moldability-plugin.md)", self.refused_by_hand("--plugin", "moldability"))
        self.assertIn("(docs/machinability-plugin-release.md)", self.refused_by_hand())
        for name, guide in plugins.GUIDES.items():
            self.assertIn(name, plugins.PLUGINS)
            self.assertTrue(os.path.isfile(os.path.join(publish.ROOT, guide)), guide)
        self.assertEqual(set(plugins.GUIDES), set(plugins.PLUGINS))


class RefreshEmptyTest(unittest.TestCase):
    def test_an_empty_clone_gets_the_kept_files_from_the_reviewed_copy(self):
        with tempfile.TemporaryDirectory() as t:
            repo = os.path.join(t, "repo")
            os.makedirs(repo)
            git(repo, "init", "--quiet", "-b", "main")
            template = os.path.join(publish.ROOT, "release/solidcraft-moldability/repo")
            dropped = publish.refresh(repo, template, os.path.join(publish.ROOT, "LICENSE"))
            self.assertEqual(dropped, [])
            self.assertEqual(publish.repo_files_of(repo), publish.CORE)
            publish.only_allowed(repo)

    def test_the_moldability_template_ships_no_machinability_extras(self):
        # CamCraftLabs#222: the screenshots and the issue forms are the
        # machinability template's; moldability is not asked for another
        # plugin's files, and its repository holds only the core.
        template = os.path.join(publish.ROOT, "release/solidcraft-moldability/repo")
        shipped = {os.path.relpath(os.path.join(top, n), template).replace(os.sep, "/")
                   for top, _, files in os.walk(template) for n in files}
        self.assertFalse(shipped & publish.EXTRA)


if __name__ == "__main__":
    unittest.main()
