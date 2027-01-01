"""Tests of the glossary page of the Labs site (CamCraftLabs#1225): glossary_data.py, glossary_page.py.

Provenance: our own tests, from the "Done means" of CamCraftLabs#1225. glossary-test.mjs tests the page in a browser.
"""

import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import check_site as cs  # noqa: E402
import docs_check as dc  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_site as ds  # noqa: E402
import glossary_data as gd  # noqa: E402
import glossary_page as gp  # noqa: E402
import sitelib as sl  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"


def row(word="x", origin="books", confidence="high", source="B p. 1", note="", meaning="m", term="t"):
    return dict(term=term, meaning=meaning, language="de", native_term=word, source=source, confidence=confidence,
                origin=origin, note=note)


def parsed(script: str) -> dict:
    return json.loads(script.split("window.LABS_GLOSSARY = ", 1)[1].rstrip().removesuffix(";"))


class SiteTests(unittest.TestCase):
    """The page of the committed glossary, beside the committed docs previews."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        cls.out = Path(cls.tmp.name)
        ds.build(cls.out, COMMIT)
        (cls.out / "site.css").write_text(sl.SITE_CSS)
        for site in (cls.out, cls.out / "nclint-web"):
            site.mkdir(exist_ok=True)
            (site / "index.html").write_text(sl.banner("" if site == cls.out else site.name) + sl.build_line(COMMIT))
        gp.build(cls.out, COMMIT)
        cls.data = gd.load()

    def text(self, site: str) -> str:
        return (self.out / site / "index.html").read_text(encoding="utf-8")

    def test_the_checks_of_the_site_pass(self):
        for check in (gp.problems, cs.check, dc.check):
            self.assertEqual(check(self.out), [], check.__module__)

    def test_the_size_stays_under_2_mb(self):
        self.assertLess(sum(f.stat().st_size for f in (self.out / gp.SITE).iterdir()), 2_000_000)

    def test_every_language_has_its_names_and_counts(self):
        self.assertEqual(set(self.data["langs"]), set(gd.termbase.languages(str(dl.ROOT / "data" / "glossary"))))
        for lang, (name, own, have, good, native) in self.data["langs"].items():
            with self.subTest(lang=lang):
                self.assertTrue(name and own)
                self.assertTrue(len(self.data["terms"]) >= have >= good >= native >= 0 and have)

    def test_the_page_has_every_term_of_the_data_and_says_how_many_are_open(self):
        folder = dl.ROOT / "data" / "glossary"
        want = [r["term"] for f in sorted(folder.glob("terms*.tsv")) for r in gd.termbase.tsv(str(f))]
        shown = parsed((self.out / gp.SITE / gp.DATA).read_text(encoding="utf-8"))["terms"]
        self.assertEqual(sorted(t[0] for t in shown), sorted(want))
        n = len(gd.open_terms(self.data))
        self.assertIn(f"<p>{len(want)} terms of the machine shop", self.text(gp.SITE))
        self.assertIn(f"; {n} of them are open: no\nlanguage has a word yet.", self.text(gp.SITE))

    def test_the_docs_pages_link_it_with_the_language_of_the_guide(self):
        self.assertIn('href="glossary/"', self.text("docs"))
        self.assertIn('href="../glossary/"', self.text("docs/review"))
        self.assertIn('href="../../glossary/?lang=de"', self.text("docs/camcraft/de"))
        self.assertIn('href="../../../../glossary/?lang=zh-CN"', self.text("docs/solidcraft/zh-CN/guide/parameters"))
        self.assertNotIn(gp.LINK, self.text("docs/solidcraft/licence"))
        # The tag of the glossary, and no language that it lacks.
        langs = self.data["langs"]
        self.assertIn("?lang=pt\"", gp.link("docs/guide/pt-BR", "pt-BR", langs))
        self.assertIn("?lang=no\"", gp.link("docs/guide/nb", "nb", langs))
        self.assertNotIn("?lang", gp.link("docs/guide/zh-TW", "zh-TW", langs))

    def test_a_second_run_or_a_missing_link_is_an_error(self):
        with self.assertRaises(dl.DocsError):
            gp.add_links(self.out, self.data["langs"], COMMIT)
        page = self.out / "docs" / "index.html"
        before = page.read_text(encoding="utf-8")
        self.addCleanup(page.write_text, before, encoding="utf-8")
        page.write_text(before.replace(gp.LINK, ""), encoding="utf-8")
        self.assertEqual(gp.problems(self.out), ["docs: not one link to the glossary"])

    def test_the_glossary_and_each_page_of_a_guide_have_the_button_for_suggestions(self):
        for site, lang in (("docs/camcraft/de", "de"), ("docs/solidcraft/zh-CN/guide/parameters", "zh-CN")):
            self.assertIn(gp.suggest.button(site, lang, COMMIT), self.text(site))
            self.assertEqual(gp.suggest.READ_LABEL in self.text(site), site.endswith("parameters"))  # not on the contents
        self.assertNotIn(gp.suggest.MARK, self.text("docs"))
        page = self.text(gp.SITE)
        self.assertLess(page.index('id="gl-ideas"'), page.index('id="gl-app"'))  # there without JavaScript too
        self.assertIn(gp.suggest.SAYS, page)

    def test_a_source_whose_terms_nobody_read_is_not_on_the_page(self):
        text = (self.out / gp.SITE / gp.DATA).read_text(encoding="utf-8")
        self.assertNotIn('"EURLEX-', text)
        page = self.text(gp.SITE)
        for line in ("© European Union", "Open Government Licence – Canada", "MIT OR Apache-2.0", "CC0", "TERMCAT",
                     "CC BY-SA 4.0", "Xunta de Galicia"):
            self.assertIn(line, page)

    def test_no_note_cites_a_source_that_is_left_out(self):
        # CamCraftLabs#1242: the EUR-Lex terms are not on the page, so no note of a shown word may cite them.
        for term, _, by in self.data["terms"]:
            for words in by.values():
                for _, _, sources in words:
                    for source, note in sources:
                        self.assertNotIn("EURLEX", source + " " + note, term)

    def test_each_cited_book_and_manual_has_its_citation(self):
        ids = {s.split(" ")[0] for _, _, by in self.data["terms"] for ws in by.values() for w in ws for s, _ in w[2]}
        plain = {"IATE", "TERMIUM", "wikidata", "agent", "native", "reader", "SolidCraft", "CamCraft"}
        self.assertEqual({i for i in ids - set(self.data["cites"]) if i.rstrip(";") not in plain}, set())

    def test_a_web_source_says_where_its_address_and_licence_are(self):
        cite = self.data["cites"]["CA-TERMCAT-INDUSTRIA-2026"]
        for part in ("TERMCAT, Centre de Terminologia", "read 2026-", "address and licence", "ca-web-sources.tsv"):
            self.assertIn(part, cite)

    def test_the_short_citation_of_the_script_gives_the_same_text_again(self):
        # The words that every web source has are in glossary.js only (CamCraftLabs#756: the page has a limit of 2 MB).
        words = "`${what} [read ${day}; address and licence: ${id} in ${lang}-web-sources.tsv]`"
        self.assertIn(words, (dl.ROOT / "scripts" / "site" / "glossary.js").read_text(encoding="utf-8"))
        cites = parsed(gd.script(self.data))["cites"]
        self.assertTrue(any(isinstance(c, list) for c in cites.values()))
        full = {i: c if isinstance(c, str) else f"{c[0]} [read {c[1]}; address and licence: {i} in {c[2]}-web-sources.tsv]"
                for i, c in cites.items()}
        self.assertEqual(full, self.data["cites"])


class DataTests(unittest.TestCase):
    def test_the_grades(self):
        for origin, confidence, want in (("native-review", "confirmed", 4), ("native-review", "keep-english", 4),
                                         ("native-review", "unsure", 2), ("books", "high", 3), ("termbase", "medium", 3),
                                         ("vendor-manual", "low", 2), ("solidcraft", "app UI string", 2),
                                         ("agent", "agent", 1), ("agent", "agent-doubt", 1)):
            self.assertEqual(gd.grade(row(origin=origin, confidence=confidence)), want, (origin, confidence))

    def test_the_surest_word_is_first_and_keeps_all_its_sources(self):
        got = gd.words([row("b", confidence="low"), row("a", source="C p. 2", note="n"), row("a", "agent", "agent-doubt")], "m")
        self.assertEqual([w[:2] for w in got], [["a", 3], ["b", 2]])
        self.assertEqual(got[0][2], [["C p. 2", "n"], ["B p. 1", "the model is not sure"]])

    def test_a_native_doubt_is_shown_and_no_word_is_good(self):
        doubt = row("", "native-review", "see-note", "native review", "another thing")
        got = gd.words([doubt, row("a")], "m")
        self.assertEqual([w[:2] for w in got], [["a", 2], ["", 2]])
        self.assertIn("the native reader disagreed; another thing", got[1][2][0][1])

    def test_a_row_with_another_sense_says_so_and_eur_lex_is_left_out(self):
        self.assertEqual(gd.words([row(meaning="old")], "m")[0][2][0][1], "source meaning: old")
        self.assertEqual(gd.words([row(source="EURLEX-2023-1230-NL p. 1")], "m"), [])

    def test_a_word_with_the_divider_of_the_feedback_stops_the_build(self):
        with self.assertRaises(dl.DocsError):
            gd.words([row("a|b")], "m")

    def test_a_new_web_file_with_its_sources_closes_an_open_term(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "data" / "glossary"
            folder.mkdir(parents=True)
            for name in (*gd.TERM_FILES, *gd.SOURCE_FILES):
                shutil.copy(dl.ROOT / "data" / "glossary" / name, folder)
            before = gd.load(Path(tmp))
            r = gd.termbase.tsv(str(folder / "terms-more.tsv"))[0]
            (folder / "ka-web.tsv").write_text(
                "rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote\n"
                f"{r['rank']}\t{r['term']}\t{r['meaning']}\tka\tx\tKA-A p. 1\tmedium\t\n", encoding="utf-8")
            (folder / "ka-web-sources.tsv").write_text(
                "id\tkind\tlanguage\tcitation\turl\tlicence\tread\nKA-A\tweb\tka\tA book\tu\tl\t2026-12-24\n",
                encoding="utf-8")
            after = gd.load(Path(tmp))
        self.assertEqual(gd.open_terms(before), [t[0] for t in before["terms"]])
        self.assertEqual(set(gd.open_terms(before)) - set(gd.open_terms(after)), {r["term"]})
        self.assertEqual(len(after["terms"]), len(before["terms"]))
        self.assertIn("A book", after["cites"]["KA-A"])

    def test_markup_and_quotes_in_a_term_stay_text(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "data" / "glossary"
            shutil.copytree(dl.ROOT / "data" / "glossary", folder)
            evil = '</script><img src=x onerror="a()">\u2028'
            for name in ("terms.tsv", "de.tsv", "de-books.tsv"):
                f = folder / name
                f.write_text(f.read_text(encoding="utf-8").replace("\tstock\t", f"\t{evil}\t"), encoding="utf-8")
            for f in folder.glob("*.tsv"):  # the other languages: the same term
                f.write_text(f.read_text(encoding="utf-8").replace("\tstock\t", f"\t{evil}\t"), encoding="utf-8")
            data = gd.load(Path(tmp))
        script = gd.script(data)
        self.assertNotIn("<", script)
        self.assertNotIn("\u2028", script)
        self.assertIn(evil, [t[0] for t in parsed(script)["terms"]])
        self.assertNotIn(evil, gp.page(data, COMMIT))

    def test_the_script_puts_no_text_in_as_html(self):
        js = (HERE / "glossary.js").read_text(encoding="utf-8")
        self.assertNotRegex(js, r"innerHTML|outerHTML|insertAdjacentHTML|document\.write|\beval\(|fetch\(|XMLHttpRequest|sendBeacon")

    def test_shared_notes_come_back_from_their_number(self):
        by = {"de": [["a", 3, [["S", "same"]]], ["b", 3, [["S", "same"], ["T", "one"], ["U", ""]]]]}
        got = parsed(gd.script({"terms": [["t", "m", by]]}))
        self.assertEqual(got["notes"], ["same"])
        self.assertEqual(got["terms"][0][2]["de"], [["a", 3, [["S", 0]]], ["b", 3, [["S", 0], ["T", "one"], ["U"]]]])

    def test_the_legend_and_the_script_have_the_same_signs(self):
        js = (HERE / "glossary.js").read_text(encoding="utf-8")
        signs = dict(re.findall(r'(\d): "(.)"', re.search(r"const SIGN = \{(.*?)\}", js).group(1)))
        self.assertEqual(signs, {str(g): s for g, s, _ in gp.LEGEND})


if __name__ == "__main__":
    unittest.main()
