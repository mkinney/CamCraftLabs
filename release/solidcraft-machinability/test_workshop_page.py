"""Tests of the Workshop's About page of each plugin, docs/workshop.md (CamCraftLabs#708, #742): the
check that workshop.py makes of it, and the pages of the reviewed templates. Original tests.
"""

import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import workshop  # noqa: E402
from test_workshop import FOLDERS, page, png_header, sample  # noqa: E402

PICTURE = re.compile(r"!\[([^\]]*)\]\(([^)\s]+)")


class Page(unittest.TestCase):
    """The Workshop's About tab, docs/workshop.md: listed pictures only, in order, absolute links."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = self.tmp.name
        self.listed = [workshop.COVER, "docs/images/a.png"]
        os.makedirs(os.path.join(self.repo, "docs/images"))
        for rel in self.listed:
            with open(os.path.join(self.repo, rel), "wb") as f:
                f.write(png_header(1200, 900))

    def tearDown(self):
        self.tmp.cleanup()

    def problems(self, pictures=None, extra=""):
        page(self.repo, self.listed if pictures is None else pictures, extra)
        return workshop.check_page(self.repo, workshop.DESCRIPTION, self.listed)

    def test_a_page_that_shows_the_listed_pictures_in_order_passes(self):
        self.assertEqual(self.problems(), [])
        manifest = sample("machinability", "v1.0.0", self.listed)
        self.assertEqual(manifest["description"], workshop.DESCRIPTION)
        workshop.write(self.repo, manifest)
        self.assertEqual(workshop.check_repo(self.repo, "v1.0.0")["files"][1:],
                         [{"path": rel, "role": "image"} for rel in self.listed])

    def test_a_picture_that_is_not_listed_is_refused(self):
        for rel in ("docs/images/b.png", "a.png", "images/a.png", "https://example.com/a.png", ""):
            problems = self.problems([*self.listed, rel])
            self.assertTrue(any(f"shows {rel or 'an empty picture'}, which" in p for p in problems), problems)

    def test_a_listed_picture_left_out_or_out_of_order_is_refused(self):
        for pictures in (self.listed[:1], self.listed[::-1], [*self.listed, self.listed[1]]):
            problems = self.problems(pictures)
            self.assertEqual(len(problems), 1, problems)
            self.assertIn("in the listed order", problems[0])

    def test_a_link_that_is_not_absolute_https_is_refused(self):
        for link in ("[the README](README.md)", "[docs](docs/guide.md)", "[top](#install)",
                     "[plain](http://example.com/)", "[x]( ../README.md )", "[x]()", "[web][w]\n\n[w]: README.md"):
            with self.subTest(link=link):
                problems = self.problems(extra=f"\n{link}\n")
                self.assertTrue(any("absolute https:// link" in p for p in problems), problems)
        self.assertEqual(self.problems(extra="\n[web][w]\n\n[w]: https://example.com/a\n"), [])
        self.assertEqual(self.problems(extra="\n[web](<https://example.com/a>)\n"), [])

    def test_a_picture_or_link_the_check_cannot_match_is_refused(self):
        # A reference picture (full, collapsed or shortcut), HTML pictures and links, and a plain-http
        # autolink could show or link what the check does not see; a footnote is not a link.
        for extra in ("![x][r]\n\n[r]: https://example.com/other.png", "![x][]\n\n[x]: https://example.com/o.png",
                      "![extra]\n\n[extra]: https://example.com/unlisted.png", '<img src="docs/images/b.png">',
                      "<IMG SRC=x>", '<a href="README.md">Manual</a>', "<A HREF=x>y</A>", "<http://example.com/>"):
            with self.subTest(extra=extra):
                self.assertTrue(any("write a picture as" in p for p in self.problems(extra=f"\n{extra}\n")))
        self.assertEqual(self.problems(extra="\nA note.[^1]\n\n[^1]: Some text.\n"), [])
        self.assertEqual(self.problems(extra="\n<https://example.com/>\n"), [])

    def test_the_page_is_a_small_utf8_markdown_file_of_the_repository(self):
        self.assertEqual(workshop.check_page(self.repo, "docs/none.md", []),
                         ["description docs/none.md is not in the repository"])
        for bad in ("/etc/x.md", "../x.md", "docs/cover.png"):
            self.assertIn("is not a Markdown file of the repository", workshop.check_page(self.repo, bad, [])[0])
        page(self.repo, self.listed, "x" * workshop.DESCRIPTION_MAX_BYTES)
        self.assertIn("over 200 KB", workshop.check_page(self.repo, workshop.DESCRIPTION, self.listed)[0])
        with open(os.path.join(self.repo, workshop.DESCRIPTION), "wb") as f:
            f.write(b"\x89PNG")
        self.assertIn("not UTF-8", workshop.check_page(self.repo, workshop.DESCRIPTION, self.listed)[0])

    def test_check_repo_holds_the_page_to_the_rules(self):
        workshop.write(self.repo, sample("machinability", "v1.0.0", self.listed))
        page(self.repo, self.listed[:1])
        with self.assertRaisesRegex(SystemExit, "in the listed order"):
            workshop.check_repo(self.repo, "v1.0.0")
        os.remove(os.path.join(self.repo, workshop.DESCRIPTION))
        with self.assertRaisesRegex(SystemExit, "description docs/workshop.md is not in the repository"):
            workshop.check_repo(self.repo, "v1.0.0")

    def test_at_most_20_files(self):
        manifest = sample("machinability", "v1.0.0")
        manifest["files"] += [{"path": f"docs/images/{n}.png", "role": "image"} for n in range(19)]
        self.assertEqual(workshop.check(manifest), [])
        manifest["files"].append({"path": "docs/images/19.png", "role": "image"})
        self.assertEqual(workshop.check(manifest), ["files are 1 to 20 entries"])


class Templates(unittest.TestCase):
    """The pages that ship: short, the cover first, one picture for each section, no other language."""

    def each(self):
        for plugin_id, folder in FOLDERS:
            repo = os.path.join(HERE, "..", folder, "repo")
            with open(os.path.join(repo, workshop.DESCRIPTION), encoding="utf-8") as f:
                yield plugin_id, repo, f.read()

    def test_each_page_passes_the_check_with_the_templates_pictures(self):
        for plugin_id, repo, _ in self.each():
            self.assertEqual(workshop.META[plugin_id]["description"], workshop.DESCRIPTION)
            pictures = workshop.pictures_in(repo, plugin_id)
            self.assertEqual(workshop.check_page(repo, workshop.DESCRIPTION, pictures), [], plugin_id)

    def test_each_page_has_the_layout_of_the_listing_study(self):
        for plugin_id, _, text in self.each():
            self.assertLess(len(text.splitlines()), 100, plugin_id)
            parts = re.split(r"(?m)^## ", text)
            intro, sections = parts[0], parts[1:]
            # The intro paragraph says where the button is (an importer has none: it says how to open a
            # file), and is followed by the cover only.
            self.assertIn({"nc2sc": "**File > Open**"}.get(plugin_id, "tab"), intro, plugin_id)
            self.assertEqual([rel for _, rel in PICTURE.findall(intro)], [workshop.COVER], plugin_id)
            names = [s.split("\n", 1)[0] for s in sections]
            self.assertEqual(names[-2:], ["Install", "More"], plugin_id)
            for name, section in zip(names[:-2], sections):
                self.assertEqual(len(PICTURE.findall(section)), 1, f"{plugin_id}: {name}")
            for name, section in zip(names[-2:], sections[-2:]):
                self.assertEqual(PICTURE.findall(section), [], f"{plugin_id}: {name}")
            for alt, rel in PICTURE.findall(text):
                self.assertTrue(alt.strip() and "\n" not in alt and alt.count(". ") == 0, f"{plugin_id}: {rel}")
            install = sections[names.index("Install")]
            self.assertIn("network", install, plugin_id)
            self.assertIn("account", install, plugin_id)

    def test_each_page_links_the_manual_and_the_other_plugins(self):
        for plugin_id, _, text in self.each():
            self.assertIn(f"https://github.com/mkinney/solidcraft-{plugin_id}#readme", text, plugin_id)
            for other, _ in FOLDERS:
                if other != plugin_id:
                    self.assertIn(f"https://github.com/mkinney/solidcraft-{other})", text, plugin_id)

    def test_no_page_claims_another_language(self):
        # SolidCraft does not yet tell a plugin the interface language, so none is shown but English.
        for plugin_id, _, text in self.each():
            self.assertIsNone(re.search(r"(?i)translat|language", text), plugin_id)

    def test_every_4_by_3_readme_picture_is_listed(self):
        # The Workshop shows a picture of a page only when the manifest lists it: the README's model
        # pictures are the listed files; the install dialogs, not 4:3, are the README's alone.
        for plugin_id, repo, _ in self.each():
            with open(os.path.join(repo, "README.md"), encoding="utf-8") as f:
                shown = {rel for _, rel in PICTURE.findall(f.read())}
            listed = set(workshop.pictures_in(repo, plugin_id))
            for rel in sorted(shown - listed):
                size = workshop.png_size(os.path.join(repo, rel))
                self.assertFalse(workshop.card_sized(size), f"{plugin_id}: {rel} is 4:3 but not listed")


if __name__ == "__main__":
    unittest.main()
