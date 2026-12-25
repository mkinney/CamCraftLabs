"""Tests of the start pages of the translated docs, /docs/ and /docs/guide/, and of the old addresses of the CamCraft
pilot (CamCraftLabs#1336): docs_start.py, docs_moved.py, docs-lang.js, and what the two checks say about them.

Provenance: our own tests, from the list of CamCraftLabs#1336. docs-start-look.mjs tests the pages in a browser.
"""

import re
import shutil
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
import docs_moved as dm  # noqa: E402
import docs_report as dr  # noqa: E402
import docs_site as ds  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
OLD = "docs/camcraft/de/work-origin"
NEW = "docs/guide/de/user-guide/work-origin"


class Built(unittest.TestCase):
    """The docs part of a site: the committed pilots, and the guide of ROOT."""

    @classmethod
    def setUpClass(cls):
        tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(tmp.cleanup)
        cls.root, cls.out = Path(tmp.name) / "root", Path(tmp.name) / "out"
        cls.guide()
        ds.build(cls.out, COMMIT)
        (cls.out / "site.css").write_text("")
        df.build(cls.out, COMMIT, cls.root)

    @classmethod
    def guide(cls):
        sample.write(cls.root)

    def file(self, site: str) -> Path:
        return self.out / site / "index.html"

    def html(self, site: str) -> str:
        return self.file(site).read_text(encoding="utf-8")


class StartTests(Built):
    """The sample guide: German and Japanese; of the pilot it has the German page work-origin only."""

    def test_the_languages_come_before_the_warnings_in_other_languages(self):
        for site, langs in (("docs/guide", ["de", "ja"]), ("docs", ["zh-CN", "de", "fr", "ja"])):
            with self.subTest(site=site):
                html = self.html(site)
                top = dc.WIP.match(dc.MAIN.search(html).group(1)).group(1)
                self.assertEqual(re.findall(r'<p lang="([^"]+)">', top), ["en"])
                box = dl.OTHERS.search(html)
                self.assertEqual([lang for lang, _ in dl.other_lines(box.group(0))], langs)
                self.assertLess(html.rindex('<ul class="docs-pick">'), box.start())
                self.assertLess(html.index('class="docs-review"'), html.index('<ul class="docs-pick">'))
                self.assertLess(html.index('<ul class="docs-pick">'), html.index('<div class="docs-unofficial"'))

    def test_the_number_of_languages_comes_from_the_pages(self):
        self.assertIn("<h1>The CamCraft guide in 2 languages</h1>", self.html("docs/guide"))
        self.assertIn('<h2 id="guide"><a href="guide/">The CamCraft guide in 2 languages</a></h2>', self.html("docs"))
        self.assertEqual(fl.languages(self.root), ["de", "ja"])
        self.assertEqual(fl.guide_title(1), "The CamCraft guide in 1 language")

    def test_the_guide_is_on_top_of_docs_and_the_book_second(self):
        html = self.html("docs")
        self.assertLess(html.index('id="guide"'), html.index('id="camcraft"'))
        self.assertIn('<a href="guide/ja/" hreflang="ja" lang="ja">日本語</a>', html)
        self.assertIn(">The SolidCraft book</a></h2>", html)
        self.assertIn('<a href="solidcraft/licence/">', html)

    def test_a_page_of_the_guide_is_not_listed_as_a_pilot_page(self):
        html = self.html("docs")
        self.assertNotIn('href="camcraft/de/work-origin/"', html)
        self.assertIn('href="camcraft/de/themes/"', html)  # the guide of the sample lacks it
        self.assertIn('href="camcraft/fr/work-origin/"', html)

    def test_the_old_address_goes_on(self):
        html = self.html(OLD)
        self.assertEqual(dm.target(html), "../../../guide/de/user-guide/work-origin/")
        self.assertIn(f'<a href="{dm.target(html)}">', html)
        self.assertIn('<html lang="de">', html)
        self.assertIn(sample.NATIVE["de"][fl.NOTICE_EN], html)  # "not natively reviewed" stays on it
        for site in ("docs/camcraft", "docs/camcraft/de", "docs/camcraft/de/themes", NEW):  # these stay
            self.assertIsNone(dm.target(self.html(site)), site)

    def test_the_script_is_on_the_start_pages_only_and_keeps_nothing(self):
        with_script = [f for f in (self.out / "docs").rglob("*.html") if dl.LANG_SCRIPT in f.read_text(encoding="utf-8")]
        self.assertEqual(sorted(with_script), sorted([self.file("docs"), self.file("docs/guide")]))
        js = (self.out / "docs" / dl.LANG_SCRIPT).read_text(encoding="utf-8")
        self.assertNotRegex(js, r"localStorage|sessionStorage|cookie|indexedDB|location|fetch|XMLHttp|sendBeacon|window\.open")

    def test_the_text_has_no_place_before_its_order_is_right(self):
        """Else a page that comes in parts moves when the script sorts it (CamCraftLabs#1354). docs-start-look.mjs shows it,
        and swaps this very rule for the old one as a control."""
        self.assertIn("\n.docs-wait .docs{display:none}\n", (self.out / "docs" / "docs.css").read_text(encoding="utf-8"))

    def test_both_checks_pass(self):
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])

    def test_the_checks_find_what_is_wrong(self):
        to = 'content="0; url=../../../guide/de/user-guide/work-origin/"'
        script = f'<script src="../../../{dl.SITE}/{dl.LANG_SCRIPT}"></script></head>'
        cases = (
            (OLD, to, to.replace("guide/de/user-guide/work-origin", "solidcraft/de/introduction"), "no page of the guide"),
            (OLD, to, to.replace("user-guide/work-origin", "site"), "the old address does not go there"),
            (OLD, '<a href="../../../guide/de/user-guide/work-origin/">', "<a>", "no link to the page that it sends"),
            (NEW, '<meta name="robots"', f'<meta http-equiv="refresh" {to}>\n<meta name="robots"', "is no old address"),
            (NEW, "<article>", '<article><a href="../../../../camcraft/de/work-origin/">x</a>', "a link to an old address"),
            (NEW, "</head>", script, "not the shared top bar's"),
            ("docs/guide", '<p lang="en"><strong>Work', '<p lang="de">x</p><p lang="en"><strong>Work', "not in English only"),
            ("docs/guide", '<section id="docs-others">', "<section>", "not below the languages"),
            ("docs", 'class="docs-review"', 'class="x"', "unofficial and not natively reviewed"),
        )
        for site, old, new, what in cases:
            with self.subTest(what=what):
                good = self.html(site)
                self.assertIn(old, good)
                self.file(site).write_text(good.replace(old, new), encoding="utf-8")
                errs = dc.check(self.out) + dfc.check(self.out)
                self.file(site).write_text(good, encoding="utf-8")
                self.assertTrue(any(what in e for e in errs), errs)


class WholePilotTests(Built):
    """A guide that has each page of the pilot, as pilot/docs-full does."""

    @classmethod
    def guide(cls):
        for lang in (d for d in (dl.ROOT / dl.CAMCRAFT.pages).iterdir() if d.is_dir()):
            shutil.copytree(lang, cls.root / fl.SOURCE / lang.name / "user-guide" / lang.name)
        shutil.copytree(dl.ROOT / dl.CAMCRAFT.memory, cls.root / fl.MEMORY)

    def test_every_old_address_goes_on(self):
        old = sorted((self.out / dm.OLD).rglob("index.html"))
        self.assertEqual(len(old), 1 + 7 + 7 * 8)
        for f in old:
            self.assertTrue((f.parent / dm.target(f.read_text(encoding="utf-8")) / "index.html").is_file(), f)
        self.assertEqual(dm.target(self.html("docs/camcraft/sv")), "../../guide/sv/")
        self.assertEqual(dm.target(self.html("docs/camcraft")), "../guide/")

    def test_the_pilot_is_in_no_list_any_more(self):
        self.assertNotIn("camcraft/", re.sub(r'"https://[^"]*"', "", self.html("docs")))
        review = self.html(dr.REVIEW)
        self.assertNotIn('id="camcraft"', review)
        self.assertNotIn("in both CamCraft tables", review)
        self.assertIn('id="solidcraft"', review)
        self.assertIn('id="guide"', review)

    def test_both_checks_pass(self):
        self.assertEqual(dc.check(self.out) + dfc.check(self.out), [])

    def test_the_real_guide_has_the_whole_pilot(self):
        full = {(pg.lang, pg.path) for pg in fl.collect(dl.ROOT) if pg.part == "user-guide"}
        self.assertEqual([pg.site for pg in dl.collect(dl.ROOT, (dl.CAMCRAFT,)) if (pg.lang, pg.path) not in full], [])


if __name__ == "__main__":
    unittest.main()
