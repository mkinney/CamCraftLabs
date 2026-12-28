"""Tests of the notice "the English page has changed" and of its numbers (CamCraftLabs#1491): docs_behind.py.

Provenance: our own tests, on the sample guide of docs_full_sample.py and the committed pages of the SolidCraft book.
"""

import copy
import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_behind as db  # noqa: E402
import docs_check as dc  # noqa: E402
import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_full_sample as sample  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
BOOK = dl.source_commit(dl.ROOT, dl.SOLIDCRAFT)
SITE_PAGES = sorted({path for (_lang, part_name, path) in sample.PAGES if part_name == "site"})
BOOK_PAGES = sorted({pg.path for pg in dl.collect(dl.ROOT, (dl.SOLIDCRAFT,))})


def part(shown: str, source: str, changed: dict, pages: list[str]) -> dict:
    """A part of the count: PAGES are the pages SOURCE was compared for; a page outside them was never counted."""
    return {"shown": shown, "commit": COMMIT, "date": "2026-12-27",
            "sources": {source: {"date": "2026-12-20", "changed": changed, "pages": pages}}}


COUNT = {"format": db.FORMAT, "counted": "2026-12-27", "parts": {
    "site": part("v9.9.0", sample.SOURCE_COMMIT,
                 {"guide/set-up/tools.md": "safety", "guide/_index.md": "text"}, SITE_PAGES),
    "user-guide": part("main", sample.SOURCE_COMMIT, {"work-origin.md": "text"}, ["work-origin.md"]),
    "book": part("main", BOOK, {"introduction.md": "gone", "guide/parameters.md": "text"}, BOOK_PAGES)}}


class BuiltTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        root, cls.out, count = Path(tmp.name) / "root", Path(tmp.name) / "out", Path(tmp.name) / "count.json"
        count.write_text(json.dumps(COUNT), encoding="utf-8")
        sample.write(root)
        ds.build(cls.out, COMMIT, count=count)
        (cls.out / "site.css").write_text("")
        df.build(cls.out, COMMIT, root, count=count)

    def html(self, site: str) -> str:
        return (self.out / site / "index.html").read_text(encoding="utf-8")

    def notice(self, site: str) -> str:
        found = re.findall(r'</div><p class="docs-behind.*?</p>', self.html(site))  # right below the banner
        self.assertEqual(len(found), len(db.NOTICE.findall(self.html(site))), site)
        return "".join(found)

    def test_a_page_that_is_behind_says_so_in_its_language_with_a_link_to_what_was_compared(self):
        html = self.notice("docs/guide/de/site/guide")
        self.assertIn('class="docs-behind" role="note" lang="de">Die <a href="https://github.com/NeoTech/Camcraft/blob/v9.9.0/'
                      'site/content/guide/_index.md">englische Seite</a> hat sich geändert', html)
        self.assertIn('/blob/main/docs/user-guide/work-origin.md"', self.notice("docs/guide/de/user-guide/work-origin"))
        self.assertIn('<a href="https://docs.solidcraft.io/guide/parameters.html">page anglaise</a>',
                      self.notice("docs/solidcraft/fr/guide/parameters"))

    def test_a_changed_safety_warning_says_it_more_strongly(self):
        html = self.notice("docs/guide/de/site/guide/set-up/tools")
        self.assertIn('class="docs-behind docs-behind-safety"', html)
        self.assertIn("Sicherheitshinweise", html)

    def test_a_page_that_is_gone_says_so_in_english(self):
        self.assertIn('lang="en">This page is no longer in the <a href="https://docs.solidcraft.io/">',
                      self.notice("docs/solidcraft/de/introduction"))

    def test_the_other_pages_have_no_notice(self):
        for site in ("docs/guide/de/site/guide/set-up/setups", "docs/guide/de/site", "docs/solidcraft/de/guide/getting-started",
                     "docs", "docs/guide", "docs/guide/de"):
            self.assertEqual(self.notice(site), "", site)

    def test_the_start_pages_have_the_numbers_and_their_dates(self):
        for site in ("docs", "docs/guide"):
            html = self.html(site)
            self.assertIn("3 of 7 pages behind, 1 with a changed safety warning; English of 2026-12-20</span>", html)
            self.assertIn("Counted on 2026-12-27 against what readers see of CamCraft's website (<code>v9.9.0</code>) and "
                          "its user guide (<code>main</code>).", html)
        self.assertEqual(self.html("docs").count("2 of 4 pages behind; English of 2026-12-20</span></h3>"), 3)
        self.assertIn("readers see of the SolidCraft book (<code>main</code>).", self.html("docs"))

    def test_the_other_checks_pass(self):
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])


class CountTests(unittest.TestCase):
    def test_a_translation_that_the_last_known_count_does_not_know(self):
        behind = db.Behind(COUNT)
        self.assertIsNone(behind.state("site/content", "guide/_index.md", COMMIT))
        self.assertEqual(behind.amount([("site/content", "guide/_index.md", COMMIT)]), "changes in English not counted yet")

    def test_a_page_the_count_never_compared_is_not_up_to_date(self):
        behind = db.Behind(COUNT)
        self.assertIsNone(behind.state("site/content", "guide/never-counted.md", sample.SOURCE_COMMIT))
        self.assertEqual(behind.amount([("site/content", "guide/never-counted.md", sample.SOURCE_COMMIT)]),
                         "changes in English not counted yet")

    def test_without_a_count_nothing_is_said(self):
        behind = db.Behind.read(None)
        self.assertEqual((behind.about("site"), behind.amount([("site/content", "a.md", COMMIT)])), ("", ""))

    def test_a_file_that_is_no_count_stops_the_build(self):
        wrong = [{}, [], {**COUNT, "format": 0}, {**COUNT, "counted": "today"}]
        broken = copy.deepcopy(COUNT)
        del broken["parts"]["book"]
        no_pages = copy.deepcopy(COUNT)
        for part_data in no_pages["parts"].values():
            for source in part_data["sources"].values():
                del source["pages"]
        not_compared = copy.deepcopy(COUNT)
        not_compared["parts"]["site"]["sources"][sample.SOURCE_COMMIT]["changed"]["guide/not-there.md"] = "text"
        with tempfile.TemporaryDirectory() as tmp:
            f = Path(tmp) / "count.json"
            for data in (*wrong, broken, no_pages, not_compared):
                f.write_text(json.dumps(data), encoding="utf-8")
                with self.assertRaisesRegex(dl.DocsError, "count.json: not a count"):
                    db.Behind.read(f)

    def test_the_last_known_count_can_be_read(self):
        self.assertIsNotNone(db.Behind.read(dl.ROOT / "tools" / "docs-i18n" / "behind.last.json").data)

    def test_each_language_has_the_words(self):
        for lang in fl.languages(dl.ROOT):
            for state in db.WORDS:
                text, of = db.words(state, lang)
                self.assertEqual(of, lang, f"{lang} {state}: no words in {fl.MEMORY}/{lang}/behind.jsonl")
                self.assertEqual(text.count("{{url}}"), 1)


class CheckTests(unittest.TestCase):
    """The check on the real pages, built once; it is what build.sh runs."""

    def test_it_finds_a_notice_that_is_missing_and_one_that_is_wrong(self):
        with tempfile.TemporaryDirectory() as tmp:
            out, count = Path(tmp), Path(tmp) / "count.json"
            pages = dl.collect(dl.ROOT, (dl.SOLIDCRAFT,))
            behind = db.Behind(COUNT)
            count.write_text(json.dumps(COUNT), encoding="utf-8")
            for pg in pages:
                dl.write(out, pg.site, behind.notice(pg, BOOK))
            for site in (dl.SITE, fl.SITE):
                dl.write(out, site, behind.about("site", "user-guide"))
            real, db.guide_pages = db.guide_pages, lambda: []
            self.addCleanup(setattr, db, "guide_pages", real)
            self.assertEqual(db.errors(out, behind), [])
            dl.write(out, "docs/solidcraft/de/guide/parameters", "")
            dl.write(out, "docs/solidcraft/de/guide/design-approach", '<p class="docs-behind" lang="de">x</p>')
            dl.write(out, "docs", "")
            errs = db.errors(out, behind)
            self.assertEqual([e.split(":")[0] for e in errs],
                             ["docs/solidcraft/de/guide/design-approach", "docs/solidcraft/de/guide/parameters", "docs"])


if __name__ == "__main__":
    unittest.main()
