"""Tests of publish.py's `--plugin` choice (CamCraftLabs#371) over the fake shell of
test_publish.py: the Moldability plugin is released from release/solidcraft-moldability into
mkinney/solidcraft-moldability, whose repository the owner created empty. Original tests.
"""

import os
import re
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402
import publish  # noqa: E402
from test_publish import COMMIT, Base, FakeShell, git  # noqa: E402
from test_readme import png  # noqa: E402

MOLD_REPO = "mkinney/solidcraft-moldability"


def template_of(name):
    return os.path.join(publish.ROOT, plugins.PLUGINS[name][0], "repo")


def shipped(name):
    """The files of the plugin's reviewed template."""
    return publish.repo_files_of(template_of(name))


def pictures(files):
    return {n for n in files if n.startswith("docs/images/")}


def picture_problems(text, have):
    """What is wrong between the pictures `text` shows and the shipped ones."""
    shown = re.findall(r"!\[([^\]]*)\]\((docs/images/[^)\s]+)\)", text)
    names = {rel for _, rel in shown}
    return ([f"not shown: {rel}" for rel in sorted(have - names)]
            + [f"not shipped: {rel}" for rel in sorted(names - have)]
            + [f"no alt text: {rel}" for alt, rel in shown if not alt.strip()])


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
        self.assertEqual(self.repo_files, shipped("moldability") | {"LICENSE"})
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
            self.assertEqual(publish.repo_files_of(repo), shipped("moldability") | {"LICENSE"})
            publish.only_allowed(repo)


class PicturesTest(unittest.TestCase):
    """The README screenshots of both plugins (CamCraftLabs#222, CamCraftLabs#431)."""

    def test_a_template_ships_only_the_core_and_its_own_extras(self):
        for name in plugins.PLUGINS:
            extras = shipped(name) - publish.CORE
            self.assertLessEqual(extras, publish.EXTRAS[name], name)

    def test_the_readme_shows_every_shipped_picture_with_alt_text_and_no_other(self):
        for name in plugins.PLUGINS:
            with open(os.path.join(template_of(name), "README.md"), encoding="utf-8") as f:
                self.assertEqual(picture_problems(f.read(), pictures(shipped(name))), [], name)

    def test_the_moldability_pictures_ship_all_or_none(self):
        have = pictures(shipped("moldability"))
        self.assertIn(have, (set(), pictures(publish.EXTRAS["moldability"])))

    def test_each_picture_is_a_png_no_wider_than_the_machinability_set(self):
        for name in plugins.PLUGINS:
            for rel in sorted(pictures(shipped(name))):
                with open(os.path.join(template_of(name), rel), "rb") as f:
                    head = f.read(24)
                self.assertEqual(head[:8], b"\x89PNG\r\n\x1a\n", rel)
                self.assertLessEqual(int.from_bytes(head[16:20], "big"), 1600, f"{name}: {rel}")

    def test_the_readme_text_of_the_guide_shows_the_whole_moldability_set(self):
        # The text to paste when the pictures arrive passes the README test above.
        with open(os.path.join(publish.ROOT, plugins.GUIDES["moldability"]), encoding="utf-8") as f:
            guide = f.read()
        self.assertEqual(picture_problems(guide, pictures(publish.EXTRAS["moldability"])), [])

    def test_a_missing_extra_or_unlabelled_picture_is_a_problem(self):
        a, b = "docs/images/a.png", "docs/images/b.png"
        self.assertEqual(picture_problems(f"![A]({a})", {a}), [])
        self.assertEqual(picture_problems("", {a}), [f"not shown: {a}"])
        self.assertEqual(picture_problems(f"![A]({a}) ![B]({b})", {a}), [f"not shipped: {b}"])
        self.assertEqual(picture_problems(f"![ ]({a})", {a}), [f"no alt text: {a}"])

    def test_a_publish_carries_the_moldability_pictures(self):
        with tempfile.TemporaryDirectory() as t:
            template, repo = os.path.join(t, "template"), os.path.join(t, "repo")
            shutil.copytree(template_of("moldability"), template)
            os.makedirs(os.path.join(template, "docs/images"), exist_ok=True)
            for rel in publish.EXTRAS["moldability"]:
                with open(os.path.join(template, rel), "wb") as f:
                    f.write(png())
            # The README text that the guide gives for the pictures: each shipped one is shown.
            with open(os.path.join(publish.ROOT, plugins.GUIDES["moldability"]), encoding="utf-8") as f:
                blocks = re.findall(r"(?ms)^```markdown\n(.*?)^```$", f.read())
            with open(os.path.join(template, "README.md"), "a", encoding="utf-8") as f:
                f.write("\n" + "\n".join(blocks))
            os.makedirs(repo)
            git(repo, "init", "--quiet", "-b", "main")
            publish.refresh(repo, template, os.path.join(publish.ROOT, "LICENSE"))
            self.assertEqual(publish.repo_files_of(repo), publish.CORE | publish.EXTRAS["moldability"])
            publish.only_allowed(repo)
            # The picture checks of CamCraftLabs#319 hold for this plugin's pictures too.
            with open(os.path.join(repo, "docs/images/06-draft-marked-on-model.png"), "wb") as f:
                f.write(b"\x89PNG\r\n\x1a\n")
            with self.assertRaisesRegex(SystemExit, "06-draft-marked-on-model.png is not a whole PNG"):
                publish.only_allowed(repo)


if __name__ == "__main__":
    unittest.main()
