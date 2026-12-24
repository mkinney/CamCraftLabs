"""Tests of workshop.py: the solidcraft-workshop.json that each release writes (CamCraftLabs#558).
The expected texts have the layout of the files the owner added by hand (commits 4a66fe4 and 3ea625e in
the plugin repositories), with the listing text of CamCraftLabs#708 and the Workshop page and tags of
the listing study (CamCraftLabs#708, #742). Original tests.
"""

import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import workshop  # noqa: E402

# plugin.json of the two packages, as far as the Workshop file reads it (the permissions are those of
# crates/*-plugin/src/manifest.rs).
PLUGIN_JSON = {
    "machinability": {
        "id": "machinability", "name": "Machinability", "version": "0.2.2", "min_host_version": "0.60.2",
        "runtime": {"permissions": {"command_groups": ["file"],
                                    "files": [{"name": "work", "read": True, "write": True}], "clock": True}},
    },
    "moldability": {
        "id": "moldability", "name": "Moldability", "version": "0.1.0", "min_host_version": "0.60.2",
        "runtime": {"permissions": {"command_groups": ["file"],
                                    "files": [{"name": "work", "read": True, "write": True}]}},
    },
    # CamCraftLabs#742: no `permissions` at all.
    "make-parametric": {"id": "make-parametric", "name": "Make Parametric", "version": "0.1.0",
                        "min_host_version": "0.67.0", "runtime": {}},
    # CamCraftLabs#1166: the same; its manifest is made in mkinney/nc2sc (plugin/src/manifest.rs).
    "nc2sc": {"id": "nc2sc", "name": "nc2sc G-code Importer", "version": "0.1.0",
              "min_host_version": "0.67.0", "runtime": {}},
}
# Each plugin and its release folder.
FOLDERS = (("machinability", "solidcraft-machinability"), ("moldability", "solidcraft-moldability"),
           ("make-parametric", "solidcraft-make-parametric"), ("nc2sc", "solidcraft-nc2sc"))
HAND = {
    "machinability": """{
  "schema": 1,
  "id": "machinability",
  "name": "Machinability",
  "kind": "plugin",
  "version": "0.2.2",
  "licence": "Apache-2.0",
  "min_app_version": "0.60.2",
  "summary": "Rates how easy a part is to mill on a 3-axis mill: setups, walls, corners, holes, threads and bent sheet, with findings on the faces and one-click fixes.",
  "description": "docs/workshop.md",
  "category": "productivity",
  "tags": ["machining", "cnc", "milling", "dfm", "manufacturability", "3-axis", "cam", "design-check", "aluminum", "fillet"],
  "permissions": ["commands:file", "files:read", "files:write", "clock"],
  "files": [
    { "asset": "machinability-0.2.2.zip", "role": "package" }
  ]
}
""",
    "moldability": """{
  "schema": 1,
  "id": "moldability",
  "name": "Moldability",
  "kind": "plugin",
  "version": "0.1.0",
  "licence": "Apache-2.0",
  "min_app_version": "0.60.2",
  "summary": "Checks injection, rotational, rubber and cast parts: draft, undercuts, walls, corners, ribs, bosses, holes, threads, snap fits, living hinges.",
  "description": "docs/workshop.md",
  "category": "productivity",
  "tags": ["molding", "casting", "injection-molding", "rotational-molding", "rubber", "draft", "dfm", "mold-design", "parting-line", "undercut"],
  "permissions": ["commands:file", "files:read", "files:write"],
  "files": [
    { "asset": "moldability-0.1.0.zip", "role": "package" }
  ]
}
""",
}


def sample(plugin_id, tag, pictures=()):
    """The manifest of a release of `plugin_id` at `tag`, from a plugin.json of that version."""
    plugin_json = dict(PLUGIN_JSON[plugin_id], version=tag.lstrip("v"))
    return workshop.build(plugin_id, plugin_json, tag, f"{plugin_id}-{tag.lstrip('v')}.zip", pictures)


def page(repo, pictures=(), extra=""):
    """A Workshop page (docs/workshop.md) in `repo` that shows `pictures`, in that order."""
    os.makedirs(os.path.join(repo, "docs"), exist_ok=True)
    shown = "".join(f"\n![A picture of the part.]({rel})\n" for rel in pictures)
    with open(os.path.join(repo, workshop.DESCRIPTION), "w", encoding="utf-8") as f:
        f.write(f"# A plugin\n{shown}\n## Install\n\nSee [the README](https://github.com/o/r#readme).\n{extra}")


def add_to(repo, plugin_id="machinability", tag="v1.0.0"):
    """The Workshop file that a release writes into `repo`, with the pictures the repo has."""
    workshop.write(repo, sample(plugin_id, tag, workshop.pictures_in(repo, plugin_id)))


class Generated(unittest.TestCase):
    def test_the_file_has_the_layout_the_owner_added_by_hand(self):
        for plugin_id, tag in (("machinability", "v0.2.2"), ("moldability", "v0.1.0")):
            self.assertEqual(workshop.render(sample(plugin_id, tag)), HAND[plugin_id], plugin_id)

    def test_the_cover_is_a_second_file_entry_after_the_package(self):
        manifest = sample("machinability", "v0.2.2", [workshop.COVER])
        self.assertEqual(manifest["files"], [{"asset": "machinability-0.2.2.zip", "role": "package"},
                                             {"path": "docs/cover.png", "role": "image"}])
        self.assertIn('    { "path": "docs/cover.png", "role": "image" }\n  ]', workshop.render(manifest))

    def test_the_gallery_follows_the_cover_in_its_order(self):
        manifest = sample("moldability", "v0.1.1", [workshop.COVER, *workshop.GALLERY["moldability"]])
        self.assertEqual([e.get("path") for e in manifest["files"]],
                         [None, workshop.COVER, *workshop.GALLERY["moldability"]])
        self.assertEqual({e["role"] for e in manifest["files"][1:]}, {"image"})
        self.assertEqual(workshop.check(manifest, "v0.1.1"), [])

    def test_the_version_is_the_tag_and_the_minimum_is_the_hosts(self):
        plugin_json = dict(PLUGIN_JSON["moldability"], min_host_version="0.70.1")
        manifest = workshop.build("moldability", plugin_json, "v2.3.4", "moldability-2.3.4.zip")
        self.assertEqual((manifest["version"], manifest["min_app_version"]), ("2.3.4", "0.70.1"))
        self.assertEqual(workshop.check(manifest, "v2.3.4"), [])

    def test_each_permission_maps_to_its_workshop_name(self):
        def perms(**granted):
            return workshop.permissions_of({"runtime": {"permissions": granted}})

        self.assertEqual(perms(command_groups=["sketch", "file"]), ["commands:sketch", "commands:file"])
        self.assertEqual(perms(files=[{"name": "a", "read": True}]), ["files:read"])
        self.assertEqual(perms(files=[{"name": "a", "write": True}, {"name": "b", "read": True}]),
                         ["files:read", "files:write"])
        self.assertEqual(perms(files=[{"name": "a", "read": False, "write": False}]), [])
        self.assertEqual(perms(clock=True, settings=True, input_folder=True), ["clock", "settings", "input_folder"])
        self.assertEqual(perms(clock=False), [])
        self.assertEqual(perms(), [])

    def test_a_network_permission_is_refused(self):
        for key in ("network", "net", "http_hosts", "Network"):
            with self.assertRaisesRegex(SystemExit, "network"):
                workshop.permissions_of({"runtime": {"permissions": {key: ["example.com"]}}})

    def test_a_permission_with_no_workshop_name_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "no name in the Workshop"):
            workshop.permissions_of({"runtime": {"permissions": {"camera": True}}})

    def test_a_plugin_without_listing_text_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "no Workshop listing text"):
            workshop.build("gears", PLUGIN_JSON["moldability"], "v1.0.0", "gears-1.0.0.zip")

    def test_the_listing_text_follows_the_rules(self):
        for plugin_id in workshop.META:
            self.assertEqual(workshop.check(sample(plugin_id, "v1.0.0")), [], plugin_id)


class Rules(unittest.TestCase):
    def problems(self, tag="v1.0.0", **changes):
        manifest = sample("machinability", "v1.0.0")
        for key, value in changes.items():
            if value is None:
                del manifest[key]
            else:
                manifest[key] = value
        return workshop.check(manifest, tag)

    def test_a_good_manifest_has_no_problems(self):
        self.assertEqual(self.problems(), [])

    def test_unknown_keys_are_refused(self):
        for key in ("cover", "icon", "images", "screenshots"):
            self.assertEqual(self.problems(**{key: "docs/cover.png"}), [f'Unrecognized key: "{key}"'])

    def test_the_version_is_the_tag(self):
        self.assertEqual(self.problems(tag="v1.0.1"), ["version 1.0.0 is not the tag v1.0.1"])
        self.assertEqual(self.problems(tag="1.0.0"), [])
        self.assertTrue(self.problems(version="1.0.0-rc1"))
        self.assertTrue(self.problems(version="1.0"))

    def test_tags_are_lowercase_words_up_to_30_characters_and_at_most_ten(self):
        self.assertTrue(self.problems(tags=["CNC"]))
        self.assertTrue(self.problems(tags=["two words"]))
        self.assertTrue(self.problems(tags=["a" * 31]))
        self.assertEqual(self.problems(tags=["a" * 30]), [])
        self.assertTrue(self.problems(tags=[f"t{n}" for n in range(11)]))
        self.assertEqual(self.problems(tags=[f"t{n}" for n in range(10)]), [])
        self.assertTrue(self.problems(tags="cnc"))

    def test_the_summary_is_one_line_of_4_to_160_characters(self):
        self.assertTrue(self.problems(summary="abc"))
        self.assertEqual(self.problems(summary="abcd"), [])
        self.assertEqual(self.problems(summary="x" * 160), [])
        self.assertTrue(self.problems(summary="x" * 161))
        self.assertTrue(self.problems(summary="two\nlines"))

    def test_the_fields_have_their_limits(self):
        self.assertTrue(self.problems(name="x"))
        self.assertTrue(self.problems(name="x" * 81))
        self.assertTrue(self.problems(id="Machinability"))
        self.assertTrue(self.problems(id="a" * 65))
        self.assertTrue(self.problems(kind="model"))
        self.assertTrue(self.problems(schema=2))
        self.assertTrue(self.problems(licence="Proprietary"))
        self.assertTrue(self.problems(category="cnc"))
        self.assertTrue(self.problems(min_app_version="0.60"))
        self.assertTrue(self.problems(min_app_version=None))

    def test_permissions_are_known_and_never_the_network(self):
        self.assertTrue(self.problems(permissions=["network"]))
        self.assertTrue(self.problems(permissions=["commands:file", "network:http"]))
        self.assertTrue(self.problems(permissions=["files:delete"]))
        self.assertTrue(self.problems(permissions=["commands:"]))
        self.assertEqual(self.problems(permissions=["commands:sketch", "settings", "input_folder"]), [])

    def test_files_have_one_package_and_valid_entries(self):
        package = {"asset": "machinability-1.0.0.zip", "role": "package"}
        self.assertTrue(self.problems(files=[]))
        self.assertTrue(self.problems(files=[{"path": "docs/cover.png", "role": "image"}]))
        self.assertTrue(self.problems(files=[package, package]))
        self.assertTrue(self.problems(files=[{"asset": "a.zip", "path": "b.zip", "role": "package"}]))
        self.assertTrue(self.problems(files=[{"role": "package"}]))
        self.assertTrue(self.problems(files=[package, {"path": "docs/cover.svg", "role": "image"}]))
        self.assertTrue(self.problems(files=[package, {"path": "/docs/cover.png", "role": "image"}]))
        self.assertTrue(self.problems(files=[package, {"path": "../cover.png", "role": "image"}]))
        self.assertTrue(self.problems(files=[package, {"path": "docs/cover.png", "role": "cover"}]))
        self.assertTrue(self.problems(files=[package, {"path": "docs/cover.png", "role": "image", "alt": "x"}]))
        self.assertTrue(self.problems(files=[{"asset": "a.tar", "role": "package"}]))
        self.assertEqual(self.problems(files=[package, {"path": "docs/cover.png", "role": "image"}]), [])


class InARepository(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_missing_or_broken_file_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "missing or not JSON"):
            workshop.check_repo(self.repo)
        with open(os.path.join(self.repo, workshop.FILE), "w") as f:
            f.write("{")
        with self.assertRaisesRegex(SystemExit, "missing or not JSON"):
            workshop.check_repo(self.repo)

    def test_a_listed_picture_must_be_in_the_repository_and_the_right_size(self):
        workshop.write(self.repo, sample("machinability", "v1.0.0", [workshop.COVER]))
        page(self.repo, [workshop.COVER])
        with self.assertRaisesRegex(SystemExit, "docs/cover.png is listed .* not in the repository"):
            workshop.check_repo(self.repo, "v1.0.0")
        path = os.path.join(self.repo, workshop.COVER)
        with open(path, "wb") as f:
            f.write(b"not a picture")
        with self.assertRaisesRegex(SystemExit, SIZE):
            workshop.check_repo(self.repo, "v1.0.0")
        # 4:3 and at least 1200 x 900 (the publishing guide); larger pictures are fine.
        for width, height in ((1200, 900), (1600, 1200), (2400, 1800)):
            with open(path, "wb") as f:
                f.write(png_header(width, height))
            self.assertEqual(workshop.check_repo(self.repo, "v1.0.0")["version"], "1.0.0", (width, height))
        for width, height in ((1200, 901), (800, 600), (1600, 1199), (1600, 900), (900, 1200)):
            with open(path, "wb") as f:
                f.write(png_header(width, height))
            with self.assertRaisesRegex(SystemExit, SIZE, msg=(width, height)):
                workshop.check_repo(self.repo, "v1.0.0")

    def test_only_the_pictures_the_repository_has_are_listed_each_1200_by_900(self):
        gallery = workshop.GALLERY["machinability"]
        os.makedirs(os.path.join(self.repo, "docs/images"))
        for rel in (workshop.COVER, gallery[1]):
            with open(os.path.join(self.repo, rel), "wb") as f:
                f.write(png_header(1200, 900))
        self.assertEqual(workshop.pictures_in(self.repo, "machinability"), [workshop.COVER, gallery[1]])
        add_to(self.repo)
        page(self.repo, [workshop.COVER, gallery[1]])
        self.assertEqual(workshop.check_repo(self.repo, "v1.0.0")["files"][1:],
                         [{"path": workshop.COVER, "role": "image"}, {"path": gallery[1], "role": "image"}])
        with open(os.path.join(self.repo, gallery[1]), "wb") as f:
            f.write(png_header(1600, 1312))
        with self.assertRaisesRegex(SystemExit, f"{gallery[1]} {SIZE}"):
            workshop.check_repo(self.repo, "v1.0.0")

    def test_the_version_must_be_the_tag(self):
        workshop.write(self.repo, sample("moldability", "v1.0.0"))
        with self.assertRaisesRegex(SystemExit, "version 1.0.0 is not the tag v1.0.1"):
            workshop.check_repo(self.repo, "v1.0.1")

    def test_the_file_is_written_from_the_zips_plugin_json(self):
        zip_path = os.path.join(self.repo, "moldability-0.1.0.zip")
        with zipfile.ZipFile(zip_path, "w") as z:
            z.writestr("plugin.json", json.dumps(PLUGIN_JSON["moldability"]))
        workshop.write_for(self.repo, "moldability", zip_path, "moldability-0.1.0.zip", "v0.1.0")
        with open(os.path.join(self.repo, workshop.FILE)) as f:
            self.assertEqual(f.read(), HAND["moldability"])
        with zipfile.ZipFile(zip_path, "w") as z:
            z.writestr("other.json", "{}")
        with self.assertRaisesRegex(SystemExit, "no readable plugin.json"):
            workshop.write_for(self.repo, "moldability", zip_path, "moldability-0.1.0.zip", "v0.1.0")

    def test_a_release_by_hand_writes_and_checks_the_file(self):
        zip_path = os.path.join(self.repo, "moldability-0.1.0.zip")
        with zipfile.ZipFile(zip_path, "w") as z:
            z.writestr("plugin.json", json.dumps(PLUGIN_JSON["moldability"]))
        args = ["--repo", self.repo, "--zip", zip_path, "--tag"]
        page(self.repo)
        with self.assertRaisesRegex(SystemExit, "version 0.1.0, not the tag v0.1.1"):
            workshop.main([*args, "v0.1.1"])
        self.assertFalse(os.path.exists(os.path.join(self.repo, workshop.FILE)))
        with contextlib.redirect_stdout(io.StringIO()) as said:
            workshop.main([*args, "v0.1.0"])
        self.assertIn("written and checked for v0.1.0", said.getvalue())
        with open(os.path.join(self.repo, workshop.FILE)) as f:
            self.assertEqual(f.read(), HAND["moldability"])


SIZE = "must be a 4:3 PNG of 1200 x 900 or larger"


def png_header(width, height):
    """The first bytes of a PNG: its signature and IHDR (enough for the size check)."""
    return (b"\x89PNG\r\n\x1a\n" + (13).to_bytes(4, "big") + b"IHDR" + width.to_bytes(4, "big")
            + height.to_bytes(4, "big") + b"\x08\x06\0\0\0")


class Template(unittest.TestCase):
    def test_the_machinability_cover_is_a_4_by_3_png(self):
        path = os.path.join(HERE, "repo", workshop.COVER)
        self.assertTrue(workshop.card_sized(workshop.png_size(path)))

    def test_each_template_ships_its_cover_and_whole_gallery_at_4_by_3(self):
        import repo_files

        for plugin_id, folder in FOLDERS:
            repo = os.path.join(HERE, "..", folder, "repo")
            self.assertEqual(workshop.pictures_in(repo, plugin_id), [workshop.COVER, *workshop.GALLERY[plugin_id]])
            for rel in workshop.pictures_in(repo, plugin_id):
                self.assertIn(rel, repo_files.EXTRAS[plugin_id], rel)
                self.assertTrue(workshop.card_sized(workshop.png_size(os.path.join(repo, rel))), rel)

    def test_the_cover_ships_only_where_the_template_has_it(self):
        import repo_files

        self.assertIn(workshop.COVER, repo_files.EXTRAS["machinability"])
        for plugin_id, folder in FOLDERS:
            shipped = os.path.isfile(os.path.join(HERE, "..", folder, "repo", workshop.COVER))
            self.assertEqual(workshop.COVER in repo_files.EXTRAS[plugin_id], shipped, plugin_id)
        self.assertIn(workshop.FILE, repo_files.CORE)


if __name__ == "__main__":
    unittest.main()
