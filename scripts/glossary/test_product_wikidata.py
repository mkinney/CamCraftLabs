# Provenance: checks the Wikidata pass for the product terms (<lang>-wikidata-products.tsv, CamCraftLabs#756); our own code.
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402
from camcraft_terms import tsv  # noqa: E402

ROOT = tb.GLOSSARY
FILE = re.compile(r'^([a-z]{2}(?:-CN)?)-wikidata-products\.tsv$')
SOURCE = re.compile(r'^wikidata Q\d+$')
PASS_NOTE = 'Wikidata pass 2026-12-23; '
SAME, ONLY = 'same word as the agent translation', 'no other source has a word'
COLUMNS = 'rank term meaning language native_term source confidence note'.split()


def files():
    return [(FILE.match(n).group(1), tsv(os.path.join(ROOT, n))) for n in sorted(os.listdir(ROOT)) if FILE.match(n)]


def others(lang):
    """The rows of a language without this pass, by term; and without the words of readers, who may answer it later."""
    out = {}
    for r in tb.language_rows(ROOT, lang):
        if r['native_term'] and not r['note'].startswith(PASS_NOTE) and r['origin'] not in ('native-review', 'reader'):
            out.setdefault(r['term'], []).append(r)
    return out


class ProductWikidata(unittest.TestCase):
    def test_the_file_kind_is_read_as_wikidata(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, 'de-wikidata-products.tsv'), 'w', encoding='utf-8') as fh:
                fh.write('# provenance: test\n' + '\t'.join(COLUMNS) + '\n'
                         + '\t'.join(['427', 'sprue', 'channel', 'de', 'Anguss', 'wikidata Q1', 'low', PASS_NOTE]) + '\n')
            self.assertEqual([(r['native_term'], r['origin']) for r in tb.language_rows(d, 'de')], [('Anguss', 'wikidata')])

    def test_rows_cite_an_item_and_stay_low(self):
        terms = {r['term']: r for r in tsv(os.path.join(ROOT, 'terms-products.tsv'))}
        self.assertTrue(files())
        for lang, cells in files():
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), lang)
            self.assertEqual(len({c['term'] for c in cells}), len(cells), lang + ': one row per term')
            for c in cells:
                where = '%s %s' % (lang, c['term'])
                term = terms[c['term']]
                self.assertEqual((c['language'], c['rank'], c['meaning']), (lang, term['rank'], term['meaning']), where)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, where + ': a label, not a text')
                self.assertRegex(c['source'], SOURCE, where)
                self.assertEqual(c['confidence'], 'low', where)
                self.assertTrue(c['note'].startswith(PASS_NOTE), where)

    def test_a_label_never_replaces_another_word(self):
        """A low row outranks an agent row, so a label is offered only when it is the same word or the cell was empty."""
        for lang, cells in files():
            had = others(lang)
            for c in cells:
                where = '%s %s %s' % (lang, c['term'], c['native_term'])
                rows = had.get(c['term'], [])
                self.assertNotIn('books', {r['origin'] for r in rows}, where + ': a book filled this term')
                if rows:
                    self.assertEqual(c['native_term'], rows[0]['native_term'], where)
                    self.assertIn(SAME, c['note'], where)
                    self.assertIn(rows[0]['note'], c['note'], where + ': the agent note is lost in --best')
                    self.assertEqual(rows[0]['confidence'] == 'agent-doubt', 'the agent was not sure' in c['note'], where)
                else:
                    self.assertIn(ONLY, c['note'], where)

    def test_the_record_of_differing_labels_is_not_offered(self):
        ranks = {r['term']: r['rank'] for r in tsv(os.path.join(ROOT, 'terms-products.tsv'))}
        cells = tsv(os.path.join(ROOT, 'wikidata-differs-products.tsv'))
        self.assertTrue(cells)
        offered = {(lang, c['term']) for lang, rows in files() for c in rows}
        for c in cells:
            where = '%s %s' % (c['language'], c['term'])
            self.assertEqual(c['rank'], ranks[c['term']], where)
            self.assertRegex(c['source'], SOURCE, where)
            self.assertNotEqual(c['agent_word'].casefold(), c['wikidata_label'].casefold(), where)
            self.assertNotIn((c['language'], c['term']), offered, where)


if __name__ == '__main__':
    unittest.main()
