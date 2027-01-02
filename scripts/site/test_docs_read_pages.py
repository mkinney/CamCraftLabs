"""Tests of a whole docs site in which a native speaker has read pages (CamCraftLabs#1718, #1753): the line on a page from
right to left, on a page of the pilots and on an old address, and the box "Unofficial" of the pages that stand for many.

Provenance: our own tests, from the lists of CamCraftLabs#1753 and of the review of CamCraftLabs#1751.
"""

import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_sample as sample  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_moved as dm  # noqa: E402
import docs_report as dr  # noqa: E402
import docs_reviewed as rv  # noqa: E402
import docs_signs as sg  # noqa: E402
import docs_site as ds  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
DAY = "2027-01-02"
BOX = re.compile(r'<div class="docs-unofficial" lang="en">.*?</div>', re.S)
NOBODY = "no one has reviewed"
SAYS = "a page that no native speaker has reviewed says so at its start"
LINE = f'<p class="docs-native-read" lang="de">Von einem Muttersprachler gelesen: {DAY}</p>'
META = f'<meta name="labs-native-review" content="{DAY}">'
NOTICE = re.compile(r"(?m)^> [^\n*]*(?:Muttersprachler)[^\n]*\n\n")  # of the German pages of both pilots


def html(out: Path, site: str) -> str:
    return (out / site / "index.html").read_text(encoding="utf-8")


def box(out: Path, site: str) -> str:
    return BOX.search(html(out, site)).group(0)


def review(folder: Path) -> None:
    """Each record of a folder of the memory is reviewed."""
    for f in folder.glob("*.jsonl"):
        records = [json.loads(line) for line in f.read_text(encoding="utf-8").splitlines() if line]
        f.write_text("".join(json.dumps({**r, "reviewed": "yes", "date": DAY}) + "\n" for r in records), encoding="utf-8")


def unmark(folder: Path) -> None:
    """The pages of FOLDER without "not natively reviewed", as tools/docs-i18n builds them when all is reviewed."""
    for f in folder.rglob("*.md"):
        text, n = NOTICE.subn("", f.read_text(encoding="utf-8"), count=1)
        assert n == 1, f
        f.write_text(text, encoding="utf-8")


class RightToLeftTests(unittest.TestCase):
    """The build puts the day of a page in Arabic or Hebrew in its own element (docs_signs.py); the check knows it."""

    def read(self, lang: str, change=lambda text: text) -> tuple[str, list[str]]:
        """A page in LANG that was read, as CHANGE leaves it, and what docs_check.py says about its line."""
        part = fl.PARTS["user-guide"]
        words = {source: dl.native_texts(dl.ROOT, part, [lang], source, ())[lang] for source in sample.NATIVE["de"]}
        with tempfile.TemporaryDirectory() as tmp, mock.patch.dict(sample.NATIVE, {lang: words}):
            root, out = Path(tmp) / "root", Path(tmp) / "out"
            sample.write(root, {(lang, "user-guide", "a.md"): "# A\n"})
            page = root / fl.SOURCE / lang / "user-guide" / lang / "a.md"
            page.write_text(sample.page(lang, "user-guide", "a.md", "# Title\n\nText.\n", notice=False), encoding="utf-8")
            with (root / fl.MEMORY / lang / "a.jsonl").open("w", encoding="utf-8") as f:
                for text in ("Title", "Text."):
                    f.write(json.dumps({"source": text, "text": text, "reviewed": "yes", "date": DAY}) + "\n")
            df.build(out, COMMIT, root)
            file = out / f"docs/guide/{lang}/user-guide/a/index.html"
            text = change(file.read_text(encoding="utf-8"))
            file.write_text(text, encoding="utf-8")
            return text, [e for e in dc.check_page(out, file, {}) if "has read it" in e or "natively reviewed" in e]

    def test_a_page_in_arabic_that_was_read_passes(self):
        self.passes("ar")

    def test_a_page_in_hebrew_that_was_read_passes(self):
        self.passes("he")

    def passes(self, lang: str):
        text, errors = self.read(lang)
        self.assertEqual(errors, [])
        words = rv.words(lang)[0].replace("{{date}}", f'<bdi dir="ltr">{DAY}</bdi>')
        self.assertEqual(text.count(f'<p class="docs-native-read" lang="{lang}">{words}</p>'), 1)

    def test_a_wrong_day_and_a_day_out_of_its_order_are_found(self):
        for lang in dl.RTL:
            if lang not in fl.languages(dl.ROOT):
                continue
            for old, new in ((f"{DAY}</bdi>", "2027-01-03</bdi>"), (f'<bdi dir="ltr">{DAY}</bdi>', DAY)):
                self.assertEqual(len(self.read(lang, lambda text: text.replace(old, new))[1]), 1, (lang, new))

    def test_the_line_is_the_same_after_the_signs_are_put_once_more(self):
        for lang in fl.languages(dl.ROOT):
            self.assertEqual(sg.put(rv.line(lang, DAY), lang), rv.line(lang, DAY))


class Site(unittest.TestCase):
    """The committed pilots, where the German pages of READ (folders of a pilot, and their memory) were read."""

    READ: tuple[tuple[str, str], ...] = ()
    GUIDE = False  # the guide has each page of the CamCraft pilot

    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        cls.root, cls.out = Path(tmp.name) / "root", Path(tmp.name) / "out"
        for folder in ("pilot/docs-i18n", "pilot/scbook"):
            shutil.copytree(dl.ROOT / folder, cls.root / folder)
        if cls.GUIDE:
            for lang in (d for d in (dl.ROOT / dl.CAMCRAFT.pages).iterdir() if d.is_dir()):
                shutil.copytree(lang, cls.root / fl.SOURCE / lang.name / "user-guide" / lang.name)
            shutil.copytree(dl.ROOT / dl.CAMCRAFT.memory, cls.root / fl.MEMORY)
        for pages, memory in cls.READ:
            unmark(cls.root / pages)
            review(cls.root / memory / "de")
        ds.build(cls.out, COMMIT, cls.root)
        cls.before = {site: box(cls.out, site) for site in ("docs", dr.REVIEW)}
        (cls.out / "site.css").write_text("")
        if cls.GUIDE:
            df.build(cls.out, COMMIT, cls.root)

    def both(self) -> list[str]:
        return [box(self.out, site) for site in ("docs", dr.REVIEW)]


class NothingReadTests(Site):
    GUIDE = True

    def test_the_boxes_say_that_no_one_has_reviewed_the_pages(self):
        for text in [*self.both(), box(self.out, "docs/solidcraft"), box(self.out, "docs/solidcraft/de")]:
            self.assertIn(NOBODY, text)
            self.assertNotIn(SAYS, text)
            self.assertNotIn("docs-some-read", text)


class GuideReadTests(Site):
    """The German pages of the guide were read; those of the two pilots were not."""

    GUIDE = True
    READ = ((f"{fl.SOURCE}/de/user-guide/de", fl.MEMORY),)

    def test_the_boxes_of_docs_and_review_say_it_in_english_and_in_the_language_that_was_read(self):
        for text in self.before.values():  # docs_site.py does not know the guide
            self.assertIn(NOBODY, text)
        for text in self.both():
            self.assertNotIn(NOBODY, text)
            self.assertIn(f"{SAYS}, and the English page is right where they differ.", text)
            self.assertEqual(re.findall(r'<p class="docs-some-read" lang="([^"]+)">([^<]+)</p>', text),
                             [("de", rv.words("de", rv.SOME)[0])])

    def test_the_book_that_nobody_read_says_so(self):
        for site in ("docs/solidcraft", "docs/solidcraft/de"):
            self.assertIn(NOBODY, box(self.out, site))

    def test_the_old_address_of_a_page_that_was_read_has_the_line_and_the_mark(self):
        for site in (f"{dm.OLD}/de/work-origin", f"{dm.OLD}/de"):  # a page, and the contents of the language
            with self.subTest(site=site):
                text = html(self.out, site)
                self.assertIsNotNone(dm.target(text))
                self.assertEqual((text.count(LINE), text.count(META)), (1, 1))
                self.assertNotIn("docs-full-review", text)
        self.assertNotIn("docs-native-read", html(self.out, f"{dm.OLD}/fr"))

    def test_the_check_passes(self):
        self.assertEqual(dc.check(self.out), [])


class BookReadTests(Site):
    """The German pages of the SolidCraft book were read."""

    READ = ((f"{dl.SOLIDCRAFT.pages}/de", dl.SOLIDCRAFT.memory),)

    def test_a_page_of_the_pilot_that_was_read_has_the_line_and_the_mark(self):
        text = html(self.out, "docs/solidcraft/de/introduction")
        self.assertEqual((text.count(LINE), text.count(META)), (1, 1))
        self.assertNotIn(NOBODY, text)
        other = html(self.out, "docs/solidcraft/fr/introduction")
        self.assertNotIn("docs-native-read", other)
        self.assertIn(NOBODY, other)

    def test_each_box_that_stands_for_a_page_that_was_read_says_so(self):
        for text in [*self.both(), box(self.out, "docs/solidcraft"), box(self.out, "docs/solidcraft/de")]:
            self.assertIn(SAYS, text)
            self.assertNotIn(NOBODY, text)
            self.assertEqual(text.count('<p class="docs-some-read" lang="de">'), 1)
        self.assertIn(NOBODY, box(self.out, "docs/solidcraft/fr"))

    def test_the_line_above_the_list_of_the_book_is_true(self):
        said = re.findall(r'<p class="docs-review">([^<]*)</p>', html(self.out, "docs"))
        self.assertEqual(said, ["Unofficial and machine translated. No native speaker has reviewed it.",
                                "Unofficial and machine translated. A page that no native speaker has reviewed says so at its start."])

    def test_the_check_passes(self):
        self.assertEqual(dc.check(self.out), [])


class WordsTests(unittest.TestCase):
    def test_each_language_has_its_own_words_for_the_box_marked_as_not_reviewed(self):
        seen = {}
        for lang in fl.languages(dl.ROOT):
            text, of = rv.words(lang, rv.SOME)
            self.assertEqual(of, lang, f"no words in {rv.MEMORY}/{lang}/read.jsonl")
            seen.setdefault(text, []).append(lang)
            records = [json.loads(line) for line in
                       (dl.ROOT / rv.MEMORY / lang / "read.jsonl").read_text(encoding="utf-8").splitlines()]
            self.assertEqual([r["reviewed"] for r in records if r["source"] == rv.SOME], ["no"], lang)
        self.assertEqual([langs for langs in seen.values() if len(langs) > 1], [["bs", "hr"]])

    def test_a_second_build_step_adds_a_language_once_in_the_order_of_the_site(self):
        one = dl.unofficial(list(dl.PROJECTS), 1)
        two = rv.box(rv.box(one, {"fi", "ar"}), {"de", "fi"})
        self.assertEqual(re.findall(r'docs-some-read" lang="([^"]+)"([^>]*)>', two),
                         [("de", ""), ("fi", ""), ("ar", ' dir="rtl"')])
        self.assertEqual(rv.box(one, set()), one)


if __name__ == "__main__":
    unittest.main()
