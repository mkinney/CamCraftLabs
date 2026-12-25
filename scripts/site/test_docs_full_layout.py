"""Tests of the full translated guide (CamCraftLabs#1114) on the layout and the text of the `labs/docs-<lang>` PRs.

Provenance: our own tests. The layout is the one that those PRs of CamCraftLabs#768 commit; the text is ours. When
pilot/docs-full is in the repository, its real pages are built and checked too.
"""

import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_sample as sample  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
import sitelib as sl  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"


class LayoutTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name) / "root"
        self.out = Path(self.tmp.name) / "out"
        self.folder = self.root / fl.SOURCE

    def tearDown(self):
        self.tmp.cleanup()

    def site(self, root: Path) -> list[str]:
        ds.build(self.out, COMMIT)
        (self.out / "site.css").write_text(sl.SITE_CSS)
        return df.build(self.out, COMMIT, root)

    def html(self, rel: str) -> str:
        return (self.out / fl.SITE / rel / "index.html").read_text(encoding="utf-8")

    def test_the_sample_has_the_files_of_a_language_branch(self):
        """The names of a real branch, for example labs/docs-de, without the pages below the language."""
        sample.write(self.root)
        names = {f.relative_to(self.folder).as_posix() for f in self.folder.glob("de/*")}
        self.assertEqual(names, {"de/REPORT.md", "de/site", "de/site-check.json", "de/user-guide",
                                 "de/user-guide-check.json"})
        for part in fl.PARTS:
            self.assertEqual({f.name for f in (self.folder / "de" / part).iterdir()}, {"de", "index.md"})
        self.assertTrue((self.folder / "memory/de/_index.jsonl").is_file())

    def test_the_files_of_the_pipeline_are_no_pages(self):
        sample.write(self.root)
        written = self.site(self.root)
        self.assertEqual(len(written), 1 + 2 + len(sample.PAGES))
        self.assertFalse(any("index.md" in w or "REPORT" in w or "memory" in w for w in written))
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])

    def test_a_page_at_another_place_stops_the_build(self):
        """Left out without a word, it would be a missing page that nobody sees."""
        for rel in ("de/site/guide/a.md", "de/site/ja/a.md", "de/notes.md", "de/user-guide/a.md"):
            with self.subTest(rel), tempfile.TemporaryDirectory() as tmp:
                folder = sample.write(Path(tmp))
                (folder / rel).parent.mkdir(parents=True, exist_ok=True)
                (folder / rel).write_text("Text.\n", encoding="utf-8")
                with self.assertRaisesRegex(dl.DocsError, "not a part of the guide"):
                    fl.collect(Path(tmp))

    def test_the_words_of_banner_and_footer_are_those_of_the_memory(self):
        for old, new, what in (("nicht die offizielle Dokumentation", "die offizielle Dokumentation", "banner"),
                               ("**Änderung vorschlagen:**", "**Kaufen:**", "footer")):
            with self.subTest(what):
                f = sample.write(self.root) / "de/site/de/guide/_index.md"
                f.write_text(f.read_text(encoding="utf-8").replace(old, new), encoding="utf-8")
                with self.assertRaisesRegex(dl.DocsError, f"{what}.* is not the one of the translation memory"):
                    df.build(self.out, COMMIT, self.root)

    def test_a_language_without_memory_stops_the_build(self):
        sample.write(self.root)
        (self.folder / "memory/ja/_index.jsonl").unlink()
        with self.assertRaisesRegex(dl.DocsError, "the translation memory has no ja banner"):
            df.build(self.out, COMMIT, self.root)

    def test_example_cases_and_picture_pairs_are_no_raw_marks(self):
        """The two forms of CamCraft's operation pages: a comment right above bold text, and a pair of pictures."""
        body = ("+++\ntitle = \"Kontur\"\n+++\n\n<!-- catalog:examples:start -->\n**Beispielfälle** "
                "[Nut](https://github.com/NeoTech/Camcraft)\n<!-- catalog:examples:end -->\n\n"
                '<div class="guide-pair">\n\n![Vorher](../../images/a.png) *Ohne Anfahrweg.*\n\n'
                "![Nachher](../../images/b.png) *Mit Anfahrweg.*\n\n</div>\n\nText.\n")
        sample.write(self.root, {("de", "site", "guide/op.md"): body})
        self.site(self.root)
        text = self.html("de/site/guide/op")
        self.assertIn('<p><strong>Beispielfälle</strong> <a href="https://github.com/NeoTech/Camcraft">Nut</a></p>', text)
        for shown in ("**", "catalog:", "guide-pair", "&lt;div", "&lt;/div"):
            self.assertNotIn(shown, text)
        self.assertEqual(text.count('class="docs-media"'), 2)
        self.assertIn("<em>Mit Anfahrweg.</em>", text)
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])

    def test_another_div_is_still_shown_as_text(self):
        """Only CamCraft's pair of pictures is known to be a mere frame; the output check names any other."""
        sample.write(self.root, {("de", "site", "a.md"): '+++\ntitle = "A"\n+++\n\n<div class="x">\n\nText.\n\n</div>\n'})
        self.site(self.root)
        self.assertIn("&lt;div class=", self.html("de/site/a"))
        self.assertTrue(any("shown as text: </div, <div" in e for e in dfc.check(self.out)))

    def test_no_page_says_that_a_language_has_all_pages(self):
        """One language alone: nobody here knows how many pages CamCraft has."""
        sample.write(self.root, {k: v for k, v in sample.PAGES.items() if k[0] == "de"})
        self.site(self.root)
        docs = (self.out / "docs/index.html").read_text(encoding="utf-8")
        self.assertIn("7 pages are translated.", self.html("de"))
        self.assertIn("CamCraft may have more", self.html("de"))
        self.assertIn('<span lang="en">(de, 7 pages)</span>', self.html(""))
        self.assertIn('<li><a href="guide/de/" hreflang="de" lang="de">Deutsch</a></li>', docs)  # no number: it lacks none
        for text in (docs, self.html(""), self.html("de")):
            self.assertNotRegex(text, r"(?i)\ball (\d+ )?pages")

    @unittest.skipUnless((dl.ROOT / fl.SOURCE).is_dir(), "pilot/docs-full is not in the repository yet")
    def test_the_real_pages_build_and_pass_both_checks(self):
        self.assertTrue(self.site(dl.ROOT))
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])


if __name__ == "__main__":
    unittest.main()
