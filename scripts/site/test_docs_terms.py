"""Tests of the note on shop terms with no source (CamCraftLabs#1223): docs_terms.py, and its place in the guide.

Provenance: our own tests, from point 1 of CamCraftLabs#1223.
"""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import docs_full as df  # noqa: E402
import docs_full_check as dfc  # noqa: E402
import docs_full_lib as fl  # noqa: E402
import docs_lib as dl  # noqa: E402
import docs_terms as dt  # noqa: E402

COMMIT = "0123456789abcdef0123456789abcdef01234567"
COLUMNS = "rank term meaning language native_term source confidence note".split()


class RuleTests(unittest.TestCase):
    def count(self, files: dict[str, list[tuple[str, str]]]) -> int:
        """The count for Croatian with FILES: kind of file -> (term, confidence)."""
        with tempfile.TemporaryDirectory() as tmp:
            for kind, rows in files.items():
                lines = ["\t".join(COLUMNS)]
                lines += ["\t".join([str(i), term, "m", "hr", "riječ", "s", grade, ""])
                          for i, (term, grade) in enumerate(rows, 1)]
                Path(tmp, f"hr{kind}.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
            for kind in ("products", "gaps"):  # termbase.py reads both for each language
                f = Path(tmp, f"hr-{kind}-agent.tsv")
                if not f.exists():
                    f.write_text("\t".join(COLUMNS) + "\n", encoding="utf-8")
            return dt.sourced("hr", Path(tmp))

    def test_books_termbases_and_manuals_count_each_term_once(self):
        self.assertEqual(self.count({"": [("a", "high")], "-books": [("a", "medium"), ("b", "medium")],
                                     "-vendor-2": [("c", "high")]}), 3)

    def test_weak_rows_catalogs_wikidata_and_agents_do_not_count(self):
        self.assertEqual(self.count({"-books": [("a", "low")], "-solidcraft": [("b", "app UI string"), ("c", "high")],
                                     "-wikidata": [("d", "low")], "-products-agent": [("e", "agent")]}), 0)

    def test_only_a_verdict_that_settles_the_term_counts(self):
        self.assertLessEqual({"confirmed", "reviewer-term", "keep-english"}, dt.TRUSTED)
        self.assertFalse({"unsure", "see-note", "low"} & dt.TRUSTED)

    def test_the_note_goes_at_the_limit(self):
        for n, there in ((dt.FEW - 1, True), (dt.FEW, False)):
            with mock.patch.object(dt, "sourced", return_value=n):
                self.assertEqual(bool(dt.note("hr")), there)
                self.assertEqual("not checked yet" in dt.amount("hr"), there)

    def test_a_language_has_the_count_of_its_name_in_the_glossary(self):
        self.assertGreater(dt.sourced("pt"), 0)
        self.assertEqual(dt.sourced("pt-BR"), dt.sourced("pt"))


class TextTests(unittest.TestCase):
    def test_each_language_online_with_the_note_has_it_in_its_language(self):
        online = {pg.lang for pg in fl.collect(dl.ROOT)}
        self.assertEqual([lang for lang in sorted(online) if dt.few(lang) and not dt.native(lang)], [],
                         "write scripts/site/terms.d/<lang>.txt")

    def test_each_text_is_one_line_with_both_numbers(self):
        for f in sorted(dt.NOTES.iterdir()):
            with self.subTest(file=f.name):
                self.assertIn(f.stem, dl.LANGS)
                text = f.read_text(encoding="utf-8")
                self.assertEqual((text.count("\n"), text.count("{n}"), text.count("{total}")), (1, 1, 1))
                self.assertNotIn("{", text.format(n=1, total=2))


class GuideTests(unittest.TestCase):
    """The committed Croatian and German guides, with counts given by the test."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root, self.out = Path(self.tmp.name) / "root", Path(self.tmp.name) / "out"
        for lang in ("hr", "de"):
            shutil.copytree(dl.ROOT / fl.SOURCE / lang, self.root / fl.SOURCE / lang)
            shutil.copytree(dl.ROOT / fl.MEMORY / lang, self.root / fl.MEMORY / lang)

    def build(self, counts: dict[str, int]) -> None:
        patch = mock.patch.object(dt, "sourced", side_effect=counts.get)
        patch.start()
        self.addCleanup(patch.stop)
        df.build(self.out, COMMIT, self.root)

    def noted(self, lang: str) -> tuple[int, int]:
        """(pages with the note once in the language and once in English, all pages) of LANG."""
        texts = [f.read_text(encoding="utf-8") for f in (self.out / fl.SITE / lang).rglob("index.html")]
        both = [t for t in texts if all(t.count(f'<p class="docs-full-terms" lang="{tag}">') == 1
                                        for tag in (lang, "en"))]
        return len(both), len(texts)

    def test_each_page_of_a_language_below_the_limit_has_the_note(self):
        self.build({"hr": 3, "de": 300})
        noted, pages = self.noted("hr")
        self.assertGreater(pages, 1)
        self.assertEqual(noted, pages)
        self.assertEqual(self.noted("de")[0], 0)
        start = (self.out / fl.SITE / "index.html").read_text(encoding="utf-8")
        self.assertIn(f"<strong>shop terms with a source: 3 of {dt.total()}, not checked yet</strong>", start)
        self.assertIn(f"· shop terms with a source: 300 of {dt.total()}</span>", start)
        self.assertEqual(dfc.check(self.out), [])

    def test_a_language_with_enough_terms_loses_the_note_and_the_check_sees_an_old_page(self):
        self.build({"hr": dt.FEW, "de": 300})
        noted, pages = self.noted("hr")
        self.assertEqual(noted, 0)
        self.assertEqual(dfc.check(self.out), [])
        with mock.patch.object(dt, "sourced", side_effect={"hr": 0, "de": 300}.get):
            errors = dfc.check(self.out)
        self.assertEqual(len(errors), pages)
        self.assertIn("the note on the shop terms", errors[0])


if __name__ == "__main__":
    unittest.main()
