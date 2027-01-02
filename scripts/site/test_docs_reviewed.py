"""Tests of the line "not natively reviewed" on the translated docs (CamCraftLabs#1346): docs_reviewed.py, what
docs_moved.py writes on the old addresses, and that docs_check.py finds a page without the line.

Provenance: our own tests, from the list of CamCraftLabs#1346.
"""

import json
import re
import sys
import tempfile
import unittest
from html import escape
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_sample as sample  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_moved as dm  # noqa: E402
import docs_reviewed as rv  # noqa: E402
import test_docs_start as start  # noqa: E402

WHAT = "not natively reviewed"
LINES = re.compile(r'<p class="docs-full-review" lang="[^"]*">.*?</p>\n?')


class OldAddressTests(start.Built):
    """A guide that has each page of the pilot, as pilot/docs-full does."""

    guide = classmethod(start.WholePilotTests.guide.__func__)

    def missing(self, site: str, bad: str) -> bool:
        """Whether docs_check.py finds that the page SITE, with BAD as its text, lacks the line."""
        file, good = self.file(site), self.html(site)
        self.assertNotEqual(bad, good, site)
        file.write_text(bad, encoding="utf-8")
        try:
            return any(WHAT in e for e in dc.check_page(self.out, file, {}))
        finally:
            file.write_text(good, encoding="utf-8")

    def test_the_eight_old_contents_have_the_line_in_their_language_and_in_english(self):
        langs = sorted(d.name for d in (self.out / dm.OLD).iterdir() if d.is_dir())
        self.assertEqual(len(langs), 7)
        known = dl.native_texts(self.root, fl.PARTS["site"], langs, fl.NOTICE_EN, ())
        english = ("en", "Machine translated. No native speaker has reviewed it.")
        self.assertEqual(rv.LINE.findall(self.html(dm.OLD)), [english])
        for lang in langs:
            self.assertEqual(rv.LINE.findall(self.html(f"{dm.OLD}/{lang}")), [(lang, escape(known[lang])), english])

    def test_each_old_page_has_both_lines(self):
        for file in (self.out / dm.OLD).glob("*/*/index.html"):
            lang = file.parent.parent.name
            found = rv.LINE.findall(file.read_text(encoding="utf-8"))
            self.assertEqual([tag for tag, _ in found], [lang, "en"], file)
            self.assertEqual(found[1][1], fl.NOTICE_EN)

    def test_the_check_finds_each_page_without_the_line(self):
        for file in sorted((self.out / "docs").rglob("index.html")):
            site = file.parent.relative_to(self.out).as_posix()
            if not LINES.search(self.html(site)):
                continue
            with self.subTest(site=site):
                self.assertTrue(self.missing(site, LINES.sub("", self.html(site))))

    def test_the_check_finds_a_line_that_is_lost_in_one_language(self):
        for site in (f"{dm.OLD}/de", f"{dm.OLD}/de/work-origin"):
            native, english = LINES.findall(self.html(site))
            self.assertTrue(self.missing(site, self.html(site).replace(native, "")))
            self.assertTrue(self.missing(site, self.html(site).replace(english, "")))
            words = rv.LINE.match(english).group(2)
            self.assertTrue(self.missing(site, self.html(site).replace(rv.LINE.match(native).group(2), words)))

    def test_the_check_finds_a_page_of_the_book_without_its_notice(self):
        site = "docs/solidcraft/de/introduction"
        html = self.html(site)
        self.assertTrue(self.missing(site, re.sub(r"<blockquote>.*?</blockquote>", "", html, count=1, flags=re.S)))

    def test_the_check_finds_contents_without_the_line(self):
        for site in ("docs/guide/de", "docs/solidcraft/de"):
            self.assertTrue(self.missing(site, rv.ENGLISH.sub("", self.html(site))), site)

    def test_no_page_of_today_is_marked_as_reviewed(self):
        self.assertEqual([f for f in self.out.rglob("*.html") if rv.META.search(f.read_text(encoding="utf-8"))], [])


class ReviewedTests(unittest.TestCase):
    """A page without the notice: good when the translation memory says that each segment is reviewed."""

    LINE = '<p class="docs-native-read" lang="de">Von einem Muttersprachler gelesen: 2027-01-02</p>'

    def errors(self, reviewed: str, change=lambda html: html, more=(), end: str = "") -> list[str]:
        with tempfile.TemporaryDirectory() as tmp:
            root, out = Path(tmp) / "root", Path(tmp) / "out"
            sample.write(root, {("de", "user-guide", "a.md"): "# A\n\nText.\n"})
            page = root / fl.SOURCE / "de/user-guide/de/a.md"
            page.write_text(sample.page("de", "user-guide", "a.md", "# Titel\n\nEin Satz.\n" + end, notice=False), encoding="utf-8")
            with (root / fl.MEMORY / "de/a.jsonl").open("w", encoding="utf-8") as f:
                for source, text, state, day in (("Title", "Titel", "yes", "2027-01-01"),
                                                 ("A sentence.", "Ein Satz.", reviewed, "2027-01-02"), *more):
                    f.write(json.dumps({"source": source, "text": text, "reviewed": state, "date": day}) + "\n")
            df.build(out, start.COMMIT, root)
            file = out / "docs/guide/de/user-guide/a/index.html"
            self.html = change(file.read_text(encoding="utf-8"))
            file.write_text(self.html, encoding="utf-8")
            return [e for e in dc.check_page(out, file, {}) if WHAT in e or "has read it" in e]

    def test_a_page_that_was_read_has_the_new_line_with_the_last_day(self):
        self.assertEqual(self.errors("yes"), [])
        self.assertEqual(self.html.count(self.LINE), 1)
        self.assertNotIn("docs-full-review", self.html)

    def test_a_page_with_one_segment_that_is_not_reviewed_has_no_new_line(self):
        self.errors("no")
        self.assertNotIn("docs-native-read", self.html)

    def test_a_translation_of_two_english_texts_needs_one_reviewed_record(self):
        self.assertEqual(self.errors("yes", more=[("One sentence.", "Ein Satz.", "no", "2026-12-23")]), [])
        self.assertIn(self.LINE, self.html)

    def test_a_label_of_the_app_has_no_record_and_a_bold_text_has_one(self):
        self.assertEqual(self.errors("yes", end="\n| A1 |\n|---|\n| 3. **Post** |\n"), [])
        self.assertIn(self.LINE, self.html)
        bold = ("**In short**", "**Kurz**", "no", "2026-12-23")
        self.assertEqual(len(self.errors("yes", end="\n**Kurz**\n", more=[bold])), 1)
        self.assertEqual(len(self.errors("yes", end="\nNoch ein Satz.\n")), 1)  # no record at all

    def test_the_check_finds_a_new_line_that_is_lost_wrong_or_beside_the_old_one(self):
        old = '<p class="docs-full-review" lang="de">Nicht geprüft.</p>'
        for change in (lambda h: h.replace(self.LINE, ""), lambda h: h.replace("gelesen: 2027-01-02", "gelesen: 2027-01-03"),
                       lambda h: h.replace(self.LINE, self.LINE + old), lambda h: rv.META.sub("", h),
                       lambda h: h.replace(self.LINE, self.LINE * 2)):
            self.assertEqual(len(self.errors("yes", change)), 1)

    def test_a_page_that_lost_its_notice_is_found(self):
        self.assertEqual(len(self.errors("no")), 1)

    def test_each_language_has_the_words_of_the_new_line(self):
        for lang in fl.languages(dl.ROOT):
            text, of = rv.words(lang)
            self.assertEqual((of, text.count("{{date}}")), (lang, 1), f"no words in {rv.MEMORY}/{lang}/read.jsonl")


if __name__ == "__main__":
    unittest.main()
