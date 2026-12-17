# Provenance: checks the shape of the shop-term glossary files in data/glossary (CamCraftLabs#593); our own code.
import os
import re
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
LANGS = 'de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg'.split()
CONF = {'high', 'medium', 'low', 'needs book source', 'no source found'}
SOURCE = re.compile(r'^(IATE \d+|TERMIUM [A-Z]{1,2}-\d+)$')
# catalog files: <lang>-<project>.tsv, one row per term the catalog uses in the shop sense
CATALOG_FILE = re.compile(r'^([a-zA-Z-]+)-(solidcraft|camcraft)\.tsv$')
CATALOG_FILES = ['ja-solidcraft.tsv', 'zh-CN-solidcraft.tsv', 'ar-solidcraft.tsv', 'de-solidcraft.tsv',
                 'ko-solidcraft.tsv', 'zh-CN-camcraft.tsv']
CATALOG_SOURCE = {'solidcraft': re.compile(r'^SolidCraft assets/locales/[a-z]+\.json@[0-9a-f]{7,12} \S.*$'),
                  'camcraft': re.compile(r'^CamCraft assets/i18n/zh-CN\.toml@[0-9a-f]{7,12} '
                                         r'(line \d+|term list \(lines \d+-\d+\))$')}
BOOK_FILE = re.compile(r'^([a-zA-Z]+(?:-CN)?)-books(?:-2)?\.tsv$')
BOOK_SOURCE = re.compile(r'^([A-Z0-9][A-Z0-9-]*) (p\. \d+|pp\. \d+-\d+|PDF p\. \d+|p\. L 165/\d+)$')
PARTIAL = {'solidcraft': {'de', 'ko'}, 'camcraft': set()}  # partial catalogs: at most medium


def rows(name):
    with open(os.path.join(ROOT, name), encoding='utf-8') as fh:
        lines = fh.read().splitlines()
    assert lines[0].startswith('# provenance:'), name + ': first line is the provenance comment'
    body = [l for l in lines if not l.startswith('#')]
    head = body[0].split('\t')
    return lines, [dict(zip(head, l.split('\t'))) for l in body[1:]]


class GlossaryFiles(unittest.TestCase):
    def test_files_stay_under_400_lines(self):
        for name in os.listdir(ROOT):
            with open(os.path.join(ROOT, name), encoding='utf-8') as fh:
                self.assertLess(len(fh.read().splitlines()), 400, name)

    def test_terms_are_ranked_and_unique(self):
        _, terms = rows('terms.tsv')
        self.assertEqual(len(terms), 300)
        self.assertEqual([int(t['rank']) for t in terms], list(range(1, 301)))
        self.assertEqual(len({t['term'].lower() for t in terms}), 300)
        for t in terms:
            self.assertIn(t['risk'], {'high', 'medium', 'low'})
            self.assertTrue(t['meaning'])
            self.assertEqual(int(t['total_strings']), int(t['camcraft_strings']) + int(t['solidcraft_strings']))

    def test_each_language_has_every_term_with_a_source_or_a_reason(self):
        _, terms = rows('terms.tsv')
        order = [t['term'] for t in terms]
        for lg in LANGS:
            _, cells = rows(lg + '.tsv')
            self.assertEqual([c['term'] for c in cells], order, lg)
            for c in cells:
                self.assertEqual(c['language'], lg)
                self.assertIn(c['confidence'], CONF, lg)
                if c['native_term']:
                    self.assertRegex(c['source'], SOURCE, lg)
                    self.assertIn(c['confidence'], {'high', 'medium', 'low'}, lg)
                else:
                    self.assertEqual(c['source'], '', lg)
                    self.assertIn(c['confidence'], {'needs book source', 'no source found'}, lg)
                    self.assertTrue(c['note'], lg + ': an empty cell says why')

    def test_catalog_files_cite_one_message_per_native_term(self):
        _, terms = rows('terms.tsv')
        rank = {t['term']: t['rank'] for t in terms}
        names = [n for n in os.listdir(ROOT) if CATALOG_FILE.match(n)]
        self.assertEqual(sorted(names), sorted(CATALOG_FILES))
        for name in names:
            lg, proj = CATALOG_FILE.match(name).groups()
            _, cells = rows(name)
            self.assertTrue(cells, name)
            self.assertEqual([c['term'] for c in cells], [t['term'] for t in terms if t['term'] in
                                                          {c['term'] for c in cells}], name + ': rank order')
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 40, name + ': a term, not a message')
                self.assertRegex(c['source'], CATALOG_SOURCE[proj], name)
                allowed = {'medium'} if lg in PARTIAL[proj] else {'high', 'medium'}
                self.assertIn(c['confidence'], allowed, name + ' ' + c['term'])

    def test_book_files_cite_a_listed_source_and_page(self):
        _, terms = rows('terms.tsv')
        rank = {t['term']: t['rank'] for t in terms}
        _, sources = rows('book-sources.tsv')
        ids = {s['id'] for s in sources}
        for s in sources:
            self.assertIn(s['kind'], {'dictionary', 'book', 'manual', 'regulation'}, s['id'])
            self.assertTrue(s['citation'] and '/Users/' not in s['citation'], s['id'])
        names = [n for n in os.listdir(ROOT) if BOOK_FILE.match(n)]
        self.assertTrue(names)
        for name in names:
            lg = BOOK_FILE.match(name).group(1)
            self.assertIn(lg, LANGS, name)
            _, cells = rows(name)
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), name)
            for c in cells:
                self.assertEqual((c['language'], c['rank']), (lg, rank[c['term']]), name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, name + ': a term, not a text')
                m = BOOK_SOURCE.match(c['source'])
                self.assertTrue(m, name + ' ' + c['source'])
                self.assertIn(m.group(1), ids, name)
                self.assertIn(c['confidence'], {'high', 'medium', 'low'}, name + ' ' + c['term'])

    def test_reviewed_entries_name_a_term_of_the_list(self):
        terms = set()
        for name in ('terms.tsv', 'terms-more.tsv'):
            terms |= {t['term'].lower() for t in rows(name)[1]}
        with open(os.path.join(ROOT, 'reviewed-entries.tsv'), encoding='utf-8') as fh:
            for line in fh.read().splitlines():
                if line.startswith('#'):
                    continue
                cells = line.split('\t')
                self.assertTrue(cells[0].lower() in terms, 'not a listed term: ' + line)
                self.assertRegex(cells[1], r'^(I\d+|T[A-Z]{1,2}-\d+)$', line)


if __name__ == '__main__':
    unittest.main()
