"""Tests of publish.py's `--plugin` choice (CamCraftLabs#371) over the fake shell of
test_publish.py: the Moldability plugin is released from release/solidcraft-moldability into
mkinney/solidcraft-moldability, whose repository the owner created empty. Original tests.
"""

import json
import os
import re
import shutil
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugins  # noqa: E402
import publish  # noqa: E402
from test_publish import COMMIT, Base, FakeShell, git  # noqa: E402
from test_screenshots import IEND, chunk, png  # noqa: E402
from test_workshop import HAND, PLUGIN_JSON, add_to, sample  # noqa: E402
import workshop  # noqa: E402

MOLD_REPO = "mkinney/solidcraft-moldability"


def template_of(name):
    return os.path.join(publish.ROOT, plugins.PLUGINS[name][0], "repo")


def shipped(name):
    """The files of the plugin's reviewed template."""
    return publish.repo_files_of(template_of(name))


def pictures(files):
    return {n for n in files if n.startswith("docs/images/")}


def cover_png():
    """A whole PNG of the Workshop cover's size, 8-bit grey."""
    width, height = workshop.COVER_SIZE
    header = width.to_bytes(4, "big") + height.to_bytes(4, "big") + b"\x08\0\0\0\0"
    rows = zlib.compress(bytes((width + 1) * height))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", rows) + IEND


def picture_problems(text, have, optional=frozenset()):
    """What is wrong between the pictures `text` shows and the shipped ones; the `optional` ones
    (Workshop gallery pictures, which solidcraft-workshop.json lists) need not be shown."""
    shown = re.findall(r"!\[([^\]]*)\]\((docs/images/[^)\s]+)\)", text)
    names = {rel for _, rel in shown}
    return ([f"not shown: {rel}" for rel in sorted(have - names - optional)]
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
        self.assertEqual(self.repo_files, shipped("moldability") | {"LICENSE", workshop.FILE})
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


class WorkshopFileTest(Base):
    """Each release writes solidcraft-workshop.json, so the replaced files do not drop it (CamCraftLabs#558)."""

    def tearDown(self):
        plugins.use(publish, "machinability")
        super().tearDown()

    def test_a_later_release_rewrites_the_file_the_owner_added_by_hand(self):
        sh = FakeShell(self.tmp.name, exists=True, released=["v1.0.0"], version="1.0.1")
        with open(os.path.join(sh.remote, workshop.FILE), "w") as f:  # hand-made: older version, no cover
            f.write(HAND_OLD)
        git(sh.remote, "add", "-A")
        git(sh.remote, "commit", "--quiet", "-m", "by hand")
        sh.main_sha = git(sh.remote, "rev-parse", "HEAD").strip()
        self.go(sh, "--go", tag="v1.0.1")
        manifest = json.loads(self.repo_seen[workshop.FILE])
        self.assertEqual((manifest["version"], manifest["id"]), ("1.0.1", "machinability"))
        self.assertEqual(manifest["files"], [{"asset": "machinability-1.0.1.zip", "role": "package"}]
                         + [{"path": rel, "role": "image"} for rel in pictures_of("machinability")])
        self.assertEqual(manifest["files"][1], {"path": "docs/cover.png", "role": "image"})
        self.assertIn(workshop.FILE, self.repo_files)
        self.assertIn(workshop.COVER, self.repo_files)
        self.assertTrue(sh.has("git", "push", "HEAD:main"))

    def test_moldability_lists_the_pictures_its_template_has(self):
        listed = pictures_of("moldability")
        sh = EmptyRemoteShell(self.tmp.name, exists=True, version="0.1.0", package_id="moldability")
        self.go(sh, "--plugin", "moldability", tag="v0.1.0")
        manifest = json.loads(self.repo_seen[workshop.FILE])
        self.assertEqual(manifest["files"], [{"asset": "moldability-0.1.0.zip", "role": "package"}]
                         + [{"path": rel, "role": "image"} for rel in listed])
        self.assertEqual(manifest["permissions"], ["commands:file", "files:read", "files:write"])
        self.assertEqual(self.repo_seen[workshop.FILE], render_of("moldability", "v0.1.0", listed))
        self.assertLessEqual(set(listed), self.repo_files)

    def test_the_manifest_is_the_zips_plugin_json_at_the_tag(self):
        sh = self.shell()
        self.go(sh, tag="v1.0.0")
        manifest = json.loads(self.repo_seen[workshop.FILE])
        self.assertEqual((manifest["version"], manifest["min_app_version"], manifest["licence"]),
                         ("1.0.0", "0.60.2", "Apache-2.0"))
        self.assertEqual(manifest["permissions"], ["commands:file", "files:read", "files:write", "clock"])

    def test_a_network_permission_in_the_package_stops_before_any_push(self):
        sh = self.shell()
        bad = dict(PLUGIN_JSON["machinability"], runtime={"permissions": {"command_groups": ["file"],
                                                                         "network": ["example.com"]}})
        original = dict(PLUGIN_JSON["machinability"])
        PLUGIN_JSON["machinability"].update(bad)
        try:
            with self.assertRaisesRegex(SystemExit, "asks for the network"):
                self.go(sh, "--go")
        finally:
            PLUGIN_JSON["machinability"].update(original)
        self.assertFalse(sh.has("git", "push"))
        self.assertFalse(sh.has("gh", "repo", "create"))

    def test_a_manifest_that_breaks_the_rules_stops_before_any_push(self):
        sh = self.shell()
        real = workshop.META["machinability"]["summary"]
        workshop.META["machinability"]["summary"] = "x" * 161
        try:
            with self.assertRaisesRegex(SystemExit, "summary must be 4 to 160"):
                self.go(sh, "--go")
        finally:
            workshop.META["machinability"]["summary"] = real
        self.assertFalse(sh.has("git", "push"))


HAND_OLD = HAND["machinability"].replace("0.2.2", "0.9.0")


def render_of(plugin_id, tag, pictures=()):
    return workshop.render(sample(plugin_id, tag, pictures))


def pictures_of(name):
    """The Workshop pictures of the plugin's reviewed template: the cover, then the gallery."""
    return workshop.pictures_in(template_of(name), name)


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
            add_to(repo, "moldability")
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
                gallery = set(workshop.GALLERY[name])
                self.assertEqual(picture_problems(f.read(), pictures(shipped(name)), gallery), [], name)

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
        # With the Workshop cover and without it, whether or not the template has one yet.
        for cover in (False, True):
            with self.subTest(cover=cover):
                self.publish_moldability_pictures(cover)

    def publish_moldability_pictures(self, cover):
        extras = publish.EXTRAS["moldability"] - {workshop.COVER} | ({workshop.COVER} if cover else set())
        with tempfile.TemporaryDirectory() as t:
            template, repo = os.path.join(t, "template"), os.path.join(t, "repo")
            shutil.copytree(template_of("moldability"), template)
            if os.path.isfile(os.path.join(template, workshop.COVER)):
                os.remove(os.path.join(template, workshop.COVER))
            os.makedirs(os.path.join(template, "docs/images"), exist_ok=True)
            for rel in extras:
                with open(os.path.join(template, rel), "wb") as f:
                    f.write(cover_png() if rel in (workshop.COVER, *workshop.GALLERY["moldability"]) else png())
            # The README text that the guide gives for the pictures: each shipped one is shown.
            with open(os.path.join(publish.ROOT, plugins.GUIDES["moldability"]), encoding="utf-8") as f:
                blocks = re.findall(r"(?ms)^```markdown\n(.*?)^```$", f.read())
            with open(os.path.join(template, "README.md"), "a", encoding="utf-8") as f:
                f.write("\n" + "\n".join(blocks))
            os.makedirs(repo)
            git(repo, "init", "--quiet", "-b", "main")
            publish.refresh(repo, template, os.path.join(publish.ROOT, "LICENSE"))
            self.assertEqual(publish.repo_files_of(repo), publish.CORE - {workshop.FILE} | extras)
            add_to(repo, "moldability")
            publish.only_allowed(repo)
            listed = [e["path"] for e in workshop.check_repo(repo)["files"] if "path" in e]
            self.assertEqual(listed, [workshop.COVER] * cover + list(workshop.GALLERY["moldability"]))
            # The picture checks of CamCraftLabs#319 hold for this plugin's pictures too.
            with open(os.path.join(repo, "docs/images/06-draft-marked-on-model.png"), "wb") as f:
                f.write(b"\x89PNG\r\n\x1a\n")
            with self.assertRaisesRegex(SystemExit, "06-draft-marked-on-model.png is not a whole PNG"):
                publish.only_allowed(repo)


if __name__ == "__main__":
    unittest.main()
