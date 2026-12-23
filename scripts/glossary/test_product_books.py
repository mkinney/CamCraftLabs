# Provenance: checks the book pass for the product terms (<lang>-books-products.tsv, CamCraftLabs#756); our own code.
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402
from camcraft_terms import tsv  # noqa: E402

ROOT = tb.GLOSSARY
PRODUCT_BOOK_FILE = re.compile(r'^([a-z]{2}(?:-CN)?)-books-products\.tsv$')
BOOK_LANGS = 'de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg el fa he id th vi'.split()
BOOK_SOURCE = re.compile(r'^([A-Z0-9][A-Z0-9-]*) (p\. \d+|pp\. \d+-\d+|PDF p\. \d+)$')
PASS_NOTE = 'book pass 2026-12-23'
COLUMNS = 'rank term meaning language native_term source confidence note'.split()


def product_ranks():
    return {r['term']: r['rank'] for r in tsv(os.path.join(ROOT, 'terms-products.tsv'))}


def source_ids():
    return {s['id']: s for name in ('book-sources.tsv', 'book-sources-products.tsv')
            for s in tsv(os.path.join(ROOT, name))}


def write(path, head, rows):
    with open(path, 'w', encoding='utf-8') as fh:
        fh.write('# provenance: test\n' + '\t'.join(head) + '\n')
        fh.writelines('\t'.join(r) + '\n' for r in rows)


class ProductBooks(unittest.TestCase):
    def test_a_product_book_row_is_read_before_the_agent_word(self):
        """A sourced word for a product term replaces the agent translation as the best row."""
        with tempfile.TemporaryDirectory() as d:
            write(os.path.join(d, 'de-books-products.tsv'), COLUMNS,
                  [['427', 'sprue', 'main channel', 'de', 'Angusskanal', 'BOOK p. 7', 'medium', PASS_NOTE]])
            write(os.path.join(d, 'de-products-agent.tsv'), COLUMNS,
                  [['427', 'sprue', 'main channel', 'de', 'Anguss', 'model 2026-12-19', 'agent', '']])
            rows = tb.language_rows(d, 'de')
            self.assertEqual([(r['native_term'], r['origin']) for r in rows],
                             [('Angusskanal', 'books'), ('Anguss', 'agent')])
            self.assertEqual(tb.best_rows(rows)[0]['native_term'], 'Angusskanal')
            self.assertEqual(tb.languages(d), ['de'])

    def test_product_book_files_cite_a_listed_source_and_page(self):
        ranks, ids = product_ranks(), source_ids()
        for s in tsv(os.path.join(ROOT, 'book-sources-products.tsv')):
            self.assertIn(s['kind'], {'dictionary', 'book', 'manual', 'regulation'}, s['id'])
            self.assertRegex(s['sha8'], r'^([0-9a-f]{8}|-)$', s['id'])
            self.assertTrue(s['citation'] and '/Users/' not in s['citation'], s['id'])
        names = sorted(n for n in os.listdir(ROOT) if PRODUCT_BOOK_FILE.match(n))
        self.assertTrue(names)
        for name in names:
            lg = PRODUCT_BOOK_FILE.match(name).group(1)
            self.assertIn(lg, BOOK_LANGS, name)
            cells = tsv(os.path.join(ROOT, name))
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), name)
            for c in cells:
                where = '%s %s %s' % (name, c['term'], c['native_term'])
                self.assertEqual((c['language'], c['rank']), (lg, ranks.get(c['term'])), where)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, where + ': a term, not a text')
                m = BOOK_SOURCE.match(c['source'])
                self.assertTrue(m and m.group(1) in ids, where + ': ' + c['source'])
                self.assertIn(c['confidence'], {'high', 'medium'}, where + ': a low row would outrank the agent word')
                self.assertTrue(c['note'].startswith(PASS_NOTE), where)
                why = c['note'][len(PASS_NOTE):].strip('; ')
                if c['confidence'] == 'high':
                    self.assertIn('agrees with ', why, where + ': high needs a second source')

    def test_an_english_word_does_not_displace_the_agent_word(self):
        """A book that keeps the English term is no decision: the best row stays a native word (product-books.md)."""
        for name in [n for n in os.listdir(ROOT) if PRODUCT_BOOK_FILE.match(n)]:
            rows = tb.language_rows(ROOT, PRODUCT_BOOK_FILE.match(name).group(1))
            agent = {r['term'] for r in rows if r['origin'] == 'agent'}
            for r in tb.best_rows(rows):
                if r['term'] in agent and r['note'].startswith(PASS_NOTE):
                    self.assertNotIn('keeps the English term', r['note'],
                                     '%s %s: move the row to rejected-senses-products.tsv' % (name, r['term']))

    def test_every_product_book_row_reaches_the_termbase(self):
        for name in [n for n in os.listdir(ROOT) if PRODUCT_BOOK_FILE.match(n)]:
            lg = PRODUCT_BOOK_FILE.match(name).group(1)
            joined = {(r['term'], r['native_term'], r['source'], r['origin']) for r in tb.language_rows(ROOT, lg)}
            for c in tsv(os.path.join(ROOT, name)):
                self.assertIn((c['term'], c['native_term'], c['source'], 'books'), joined, name)

    def test_the_record_of_other_senses_is_cited_and_names_the_sense(self):
        ranks, ids = product_ranks(), source_ids()
        cells = tsv(os.path.join(ROOT, 'rejected-senses-products.tsv'))
        self.assertTrue(cells)
        for c in cells:
            where = '%s %s %s' % (c['language'], c['term'], c['rejected_word'])
            self.assertIn(c['language'], BOOK_LANGS, where)
            self.assertEqual(c['rank'], ranks.get(c['term']), where)
            m = BOOK_SOURCE.match(c['source'])
            self.assertTrue(m and m.group(1) in ids, where)
            self.assertTrue(c['rejected_word'] and c['actual_sense'], where)
            offered = {(r['term'], r['native_term']) for r in tb.language_rows(ROOT, c['language'])
                       if r['origin'] == 'books'}
            self.assertNotIn((c['term'], c['rejected_word']), offered, where + ': a book row offers it')


if __name__ == '__main__':
    unittest.main()
