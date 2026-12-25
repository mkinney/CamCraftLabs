"""Tests of the language switch, "Report a wrong translation" and the reviewers' page (CamCraftLabs#1108):
docs_report.py, and what docs_check.py says about them.

Provenance: our own tests.
"""

import json
import re
import sys
import tempfile
import unittest
from html import unescape
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_check as dc  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_report as dr  # noqa: E402
import docs_site as ds  # noqa: E402
from test_docs_site import COMMIT, pilot  # noqa: E402

FORM = dl.ROOT / ".github" / "ISSUE_TEMPLATE" / dr.report.TEMPLATE


def issue(number: int, lang: str, state: str = "OPEN", what: str = "") -> dict:
    body = f"### Page\n\ncamcraft: docs/user-guide/themes.md\n\n### Language\n\n{lang}\n\n### Segment\n\nx"
    return {"number": number, "title": "t", "state": state, "stateReason": "",
            "body": (f"### What to fix\n\n{what}\n\n" if what else "") + body}


class ReportTests(unittest.TestCase):
    """The site built from the committed pilot pages, with some issues."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.out = Path(cls.tmp.name)
        gh = cls.out / "gh.json"
        gh.write_text(json.dumps({"issues": [
            issue(7, "de"), issue(5, "de", what="translation"), issue(6, "de", what="English text"),
            issue(8, "de", state="CLOSED"), issue(9, "fr"), {**issue(10, "de"), "body": None}]}))
        ds.build(cls.out, COMMIT, gh=gh)
        (cls.out / "site.css").write_text("")
        cls.pages = dl.collect(dl.ROOT)
        for pg in cls.pages:
            pg.ids = frozenset(dl.render(pg, pg.text, {}, pg.site)[1].ids)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def html(self, site: str) -> str:
        return (self.out / site / "index.html").read_text(encoding="utf-8")

    def test_the_form_has_the_fields_of_the_link(self):
        got = re.findall(r'(?m)^    id: (\w+)\n    attributes:\n      label: "(.*)"$', FORM.read_text(encoding="utf-8"))
        self.assertEqual(got, list(dr.report.FIELDS.items()))

    def test_the_switch_has_each_language_of_the_page_and_the_official_english_page(self):
        for pg in self.pages:
            with self.subTest(page=pg.site):
                nav = dc.SWITCH.search(self.html(pg.site)).group(1)
                same = [o for o in self.pages if o.project is pg.project and o.path == pg.path]
                self.assertEqual(re.findall(r'hreflang="([^"]+)"', nav), [o.lang for o in same if o is not pg] + ["en"])
                self.assertIn(f'<strong lang="{pg.lang}" aria-current="page">{dl.LANGS[pg.lang]}</strong>', nav)
                self.assertIn(f'<a href="{pg.project.official(pg.path)}" hreflang="en"', nav)

    def test_the_link_of_the_page_is_beside_the_machine_translation_notice(self):
        for pg in self.pages:
            with self.subTest(page=pg.site):
                quotes = re.findall(r"<blockquote>.*?</blockquote>", self.html(pg.site), re.S)
                self.assertEqual(sum('class="docs-report-page"' in q for q in quotes), 1)

    def test_nearly_each_text_has_a_link_with_its_segment(self):
        for pg in self.pages:
            with self.subTest(page=pg.site):
                links = [parse_qs(urlsplit(unescape(u)).query) for page, u in dc.REPORT.findall(self.html(pg.site)) if not page]
                known = {r["hash"] for r in dr.records(dl.ROOT, pg.project, pg.lang)}
                self.assertTrue(links and all(q["segment"][0] in known for q in links))
                body = dl.split_banner(pg.text, "")[1].rsplit("\n---\n", 1)[0]
                texts = [s.text for s in dr.segment.segments(body) if dr.has_words(dr.hide(s.text, {})[0])]
                self.assertGreaterEqual(len(links), 0.95 * (len(texts) - 1))  # not the notice; some have no one id

    def test_the_links_change_no_text_and_no_heading_id(self):
        by_key = {(pg.project.name, pg.lang, pg.path): pg for pg in self.pages}
        for pg in self.pages:
            with self.subTest(page=pg.site):
                body = dl.split_banner(pg.text, "")[1].rsplit("\n---\n", 1)[0]
                plain = dl.render(pg, body, by_key, pg.site)[0]
                got = re.search(r"<article>\n(.*)\n</article>", self.html(pg.site), re.S).group(1)
                got = re.sub(r' ?<a class="docs-report[^>]*>[^<]*</a>', "", got)
                self.assertEqual(re.sub(r'<div class="docs-heading">(.*?)</div>', r"\1", got, flags=re.S), plain)

    def test_the_reviewers_page_has_the_state_of_each_language(self):
        html = self.html(dr.REVIEW)
        rows = {m[0]: m[1:] for m in re.findall(
            r'<tr><td><a href="\.\./(camcraft/[\w-]+|solidcraft/[\w-]+)/".*?</td><td class="al-right">(\d+)</td>'
            r'<td class="al-right">(\d+) of (\d+)</td><td>(.*?)</td></tr>', html)}
        self.assertEqual(set(rows), {f"{pg.project.name}/{pg.lang}" for pg in self.pages})
        for name, (pages, done, segments, _) in rows.items():
            self.assertEqual(int(pages), sum(f"{pg.project.name}/{pg.lang}" == name for pg in self.pages))
            self.assertLessEqual(int(done), int(segments))
            self.assertGreater(int(segments), 0)
        self.assertEqual(rows["camcraft/de"][3], f'2 (<a href="{dl.LABS}/issues/5">#5</a> <a href="{dl.LABS}/issues/7">#7</a>)')
        self.assertTrue(rows["camcraft/fr"][3].startswith("1 ("))
        self.assertEqual(rows["camcraft/ja"][3], "0")
        self.assertIn('href="review/"', self.html("docs"))

    def test_a_flag_is_no_part_of_a_copied_text_or_of_a_heading(self):
        css = (self.out / "docs/docs.css").read_text(encoding="utf-8")
        self.assertIn(".docs-report,.docs-report-page{-webkit-user-select:none;user-select:none}", css)
        for pg in self.pages:
            html = self.html(pg.site)
            self.assertNotRegex(html, r"<h[1-6][^>]*>(?:(?!</h[1-6]>).)*docs-report")
            self.assertRegex(html, r'<div class="docs-heading"><h[1-6][^>]*>.*?</h[1-6]><a class="docs-report"[^>]*>⚑</a></div>')

    def test_no_script_is_needed(self):
        for site in ("docs/camcraft/de/work-origin", dr.REVIEW):
            self.assertNotIn("<script", self.html(site))
        self.assertEqual(dc.check(self.out), [])

    def test_the_check_finds_a_lost_switch_or_a_wrong_report_link(self):
        page = self.out / "docs/camcraft/de/themes/index.html"
        good = page.read_text(encoding="utf-8")
        self.addCleanup(page.write_text, good, encoding="utf-8")
        flag = re.search(r'<a class="docs-report" .*?</a>', good).group(0)
        cases = {
            "no language switch": [good.replace("docs-langs", "x"), good.replace('hreflang="en"', 'hreflang="x"')],
            "not one link": [good.replace("docs-report-page", "x")],
            "a report link that is not for": [
                good.replace(flag, flag.replace("language=de", "language=fr")),
                good.replace(flag, flag.replace("themes.md", "work-origin.md")),
                good.replace(flag, re.sub(r"segment=\w+", "segment=x", flag)),
                good.replace(flag, flag.replace("&amp;segment=", "&amp;suggestion=me&amp;segment="))],
        }
        for what, pages in cases.items():
            for n, html in enumerate(pages):
                with self.subTest(what=what, n=n):
                    self.assertNotEqual(html, good)
                    page.write_text(html, encoding="utf-8")
                    self.assertTrue(any(what in e for e in dc.check_page(self.out, page, {})))


class SmallPilotTests(unittest.TestCase):
    def build(self, change) -> str:
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            pilot(root, notice="")  # its counts are of the other segments
            change(root)
            ds.build(root / "out", COMMIT, root, (dl.CAMCRAFT,))
            review = (root / "out" / dr.REVIEW / "index.html").read_text(encoding="utf-8")
            return review + (root / "out/docs/camcraft/de/a/index.html").read_text(encoding="utf-8")

    @staticmethod
    def add(root: Path, *rows) -> None:
        with (root / dl.CAMCRAFT.memory / "de" / "a.jsonl").open("a") as fh:
            fh.writelines(json.dumps({"source": s, "text": t, "reviewed": r}) + "\n" for s, t, r in rows)

    def test_a_page_with_no_notice_has_the_link_on_top_and_unknown_reports_are_not_zero(self):
        html = self.build(lambda root: None)
        self.assertIn('<article>\n<p><a class="docs-report-page"', html)
        self.assertIn('<td class="al-right">0 of 2</td><td>not known</td>', html)

    def test_the_reviewed_segments_are_counted(self):
        html = self.build(lambda root: self.add(root, ("Title", "Titel", "yes"), ("Text.", "Text.", "no")))
        self.assertIn('<td class="al-right">1 of 2</td>', html)
        self.assertEqual(len(re.findall(r'<a class="docs-report" ', html)), 2)

    def test_two_reviewed_segments_with_one_translation_are_reviewed(self):
        rows = [("Title", "Titel", "yes"), ("Text.", "Text.", "yes"), ("The text.", "Text.", "yes")]
        self.assertIn('<td class="al-right">2 of 2</td>', self.build(lambda root: self.add(root, *rows)))
        rows[2] = ("The text.", "Text.", "no")  # one of the two is not reviewed, and the page does not say which it has
        self.assertIn('<td class="al-right">1 of 2</td>', self.build(lambda root: self.add(root, *rows)))

    def test_a_file_that_is_not_from_fetch_gh_is_an_error(self):
        with tempfile.TemporaryDirectory() as t:
            for text in ("x", "[]", "{}", '{"issues": [{}]}'):
                (Path(t) / "gh.json").write_text(text)
                with self.subTest(text=text), self.assertRaisesRegex(dl.DocsError, "not the issues of fetch_gh.py"):
                    dr.open_reports(Path(t) / "gh.json")


if __name__ == "__main__":
    unittest.main()
