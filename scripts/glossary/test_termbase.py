# Provenance: tests of the joined termbase (termbase.py) on the committed glossary files; our own code (CamCraftLabs#593).
import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402
from camcraft_terms import tsv  # noqa: E402

ISSUE_LANGS = 'de fr es sv nl ja zh-CN'.split()  # "Done when" of #593: the top 150 terms in these languages


def row(origin, confidence):
    return {'origin': origin, 'confidence': confidence}


class Termbase(unittest.TestCase):
    def test_lookup_displays_canonical_sense_without_widening_sourced_rows(self):
        rows = self.rows('ru', 'undercut')
        original = rows[0]['meaning']
        canonical = tb.meanings(tb.GLOSSARY)['undercut']
        self.assertNotEqual(original, canonical)
        self.assertEqual(tb.show('undercut', rows).splitlines()[0], 'undercut: ' + canonical)
        self.assertEqual(rows[0]['meaning'], original)
        self.assertIn(original, tb.to_tsv(rows))
        self.assertIn('    Source meaning: ' + original, tb.show('undercut', rows))

    def test_lookup_labels_only_different_source_meanings_without_mutating_rows(self):
        meaning = tb.meanings(tb.GLOSSARY)['undercut']
        common = dict(language='de', native_term='candidate', confidence='low',
                      source='test source', note='review this', meaning=meaning)
        rows = [common, dict(common, meaning='a narrower source sense')]
        before = tb.to_tsv([dict(r, rank='1', term='undercut', origin='agent') for r in rows])
        shown = tb.show('undercut', rows)
        self.assertEqual(shown.count('Source meaning:'), 1)
        self.assertIn('[low, test source] review this\n    Source meaning: a narrower source sense', shown)
        self.assertEqual(before, tb.to_tsv([
            dict(r, rank='1', term='undercut', origin='agent') for r in rows]))


    def test_product_lookup_shows_sense_context_without_changing_export(self):
        rows = self.rows('de', 'gate')
        before = tb.to_tsv(rows)
        text = tb.show('gate', rows)
        self.assertIn('Context: molding; products: moldability; translation risk: high', text)
        self.assertIn('Distinguish from: runner; a door or barrier; logic gate', text)
        self.assertEqual(tb.to_tsv(rows), before)
        code, out, _ = self.run_main('lookup', 'GATE', '--lang', 'de')
        self.assertEqual(code, 0)
        self.assertIn('Distinguish from:', out)
        self.assertIn(rows[0]['native_term'], out)

    def test_product_without_confusions_shows_context_only(self):
        text = tb.show('mold', self.rows('de', 'mold'))
        self.assertIn('products: machinability+moldability', text)
        self.assertIn('translation risk: medium', text)
        self.assertNotIn('Distinguish from:', text)

    def test_optional_product_list_keeps_legacy_display(self):
        rows = self.rows('ro', 'setup')
        with tempfile.TemporaryDirectory() as folder:
            text = tb.show('setup', rows, folder)
        self.assertEqual(text.splitlines()[0], 'setup: ' + rows[0]['meaning'])
        self.assertNotIn('Context:', text)
        self.assertIn(rows[0]['native_term'], text.splitlines()[1])

    def rows(self, lang, term=None):
        return [r for r in tb.language_rows(tb.GLOSSARY, lang) if term in (None, r['term'])]

    def test_the_top_150_terms_have_a_source_or_say_that_none_was_found(self):
        for lang in ISSUE_LANGS:
            top = [r for r in self.rows(lang) if int(r['rank']) <= 150]
            self.assertEqual(len({r['term'] for r in top}), 150, lang)
            for r in top:
                if r['native_term']:
                    self.assertTrue(r['source'], (lang, r['term']))
                else:
                    self.assertEqual(r['confidence'], 'no source found', (lang, r['term']))

    def test_no_native_term_of_a_source_file_is_lost(self):
        for name in os.listdir(tb.GLOSSARY):
            m = tb.LANG_FILE.match(name)
            if not m or m.group(2) in ('review', 'products-review'):
                continue
            joined = {(r['term'], r['native_term'], r['source']) for r in self.rows(m.group(1))}
            for r in tsv(os.path.join(tb.GLOSSARY, name)):
                if r['native_term'] and not r['source'].startswith('native review'):
                    self.assertIn((r['term'], r['native_term'], r['source']), joined, name)

    def test_the_order_is_review_then_sources_then_low_then_app_strings(self):
        want = [row('native-review', 'unsure'), row('books', 'high'), row('books', 'medium'),
                row('termbase', 'high'), row('camcraft', 'medium'), row('solidcraft', 'high'),
                row('books', 'low'), row('termbase', 'low'), row('vendor-manual', 'low'), row('wikidata', 'low'),
                row('solidcraft', 'app UI string')]
        self.assertEqual(sorted(reversed(want), key=tb.order), want)

    def test_a_maker_translation_reads_below_a_book_and_above_wikidata(self):
        peck = [r['origin'] for r in self.rows('it', 'peck')]
        self.assertIn('vendor-manual', peck)
        self.assertLess(peck.index('books'), peck.index('vendor-manual'))
        rows = sorted([row('wikidata', 'low'), row('vendor-manual', 'low'), row('books', 'low')], key=tb.order)
        self.assertEqual([r['origin'] for r in rows], ['books', 'vendor-manual', 'wikidata'])

    def test_a_filled_term_has_no_empty_termbase_row(self):
        setup = self.rows('de', 'setup')  # de.tsv has no term; the books and the catalog do
        self.assertTrue(setup)
        self.assertTrue(all(r['native_term'] for r in setup))

    def test_a_native_verdict_comes_first_and_once(self):
        setup = self.rows('ro', 'setup')
        self.assertEqual((setup[0]['native_term'], setup[0]['confidence']), ('amplasare', 'reviewer-term'))
        self.assertEqual(sum(r['source'].startswith('native review') for r in setup), 1)
        post = self.rows('ro', 'post')[0]
        self.assertEqual((post['native_term'], post['confidence']), ('post', 'keep-english'))
        stock = self.rows('ro', 'stock')[0]  # the reviewer was not sure: the doubt is shown, not hidden
        self.assertEqual((stock['origin'], stock['confidence']), ('native-review', 'unsure'))

    def run_main(self, *argv):
        out, err = io.TextIOWrapper(io.BytesIO(), encoding='utf-8'), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = tb.main(list(argv))
        out.seek(0)
        return code, out.read(), err.getvalue()

    def test_export_writes_one_file_that_reads_back(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, 'all.tsv')
            self.assertEqual(self.run_main('export', '--out', path)[0], 0)
            back = tsv(path)
            self.assertEqual({r['language'] for r in back}, set(tb.languages(tb.GLOSSARY)))
            self.assertTrue(all(list(r) == tb.COLUMNS for r in back))
            best = os.path.join(d, 'de.tsv')
            self.assertEqual(self.run_main('export', '--best', '--lang', 'de', '--out', best)[0], 0)
            terms = [r['term'] for r in tsv(best)]
            self.assertEqual(len(terms), len(set(terms)))
            self.assertGreaterEqual(len(terms), 300)

    def test_export_preserves_existing_files_and_symlink_targets(self):
        with tempfile.TemporaryDirectory() as d:
            saved = os.path.join(d, 'saved.tsv')
            with open(saved, 'w', encoding='utf-8') as fh:
                fh.write('saved human terminology\n')
            link = os.path.join(d, 'link.tsv')
            os.symlink(saved, link)
            missing = os.path.join(d, 'missing.tsv')
            dangling = os.path.join(d, 'dangling.tsv')
            os.symlink(missing, dangling)
            for path in (saved, link, dangling):
                with self.subTest(path=path):
                    code, _, err = self.run_main('export', '--lang', 'de', '--out', path)
                    self.assertEqual(code, 1)
                    self.assertIn('cannot read or export termbase:', err)
            with open(saved, encoding='utf-8') as fh:
                self.assertEqual(fh.read(), 'saved human terminology\n')
            self.assertTrue(os.path.islink(link))
            self.assertTrue(os.path.islink(dangling))
            self.assertFalse(os.path.exists(missing))

    def test_missing_input_or_output_folder_is_a_clean_error(self):
        with tempfile.TemporaryDirectory() as d:
            output = os.path.join(d, 'export.tsv')
            code, _, err = self.run_main('--glossary', os.path.join(d, 'absent'),
                                         'export', '--out', output)
            self.assertEqual(code, 1)
            self.assertIn('cannot read or export termbase:', err)
            self.assertFalse(os.path.exists(output))
            code, _, err = self.run_main('export', '--lang', 'de',
                                         '--out', os.path.join(d, 'absent', 'export.tsv'))
            self.assertEqual(code, 1)
            self.assertIn('cannot read or export termbase:', err)

    def test_lookup_prints_the_term_or_says_what_is_wrong(self):
        code, out, _ = self.run_main('lookup', 'SETUP', '--lang', 'ro')
        self.assertEqual(code, 0)
        self.assertIn('amplasare', out.splitlines()[1])
        self.assertEqual(self.run_main('lookup', 'no such term')[0], 1)
        code, _, err = self.run_main('lookup', 'setup', '--lang', 'xx')
        self.assertEqual(code, 2)
        self.assertIn('unknown language xx', err)


if __name__ == '__main__':
    unittest.main()
