# Provenance: checks the shape of the shop-term glossary files in data/glossary (CamCraftLabs#593); our own code.
import os
import re
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'data', 'glossary')
LANGS = 'de fr es ro sv da no nl hi ja zh-CN tr ar it pt pl cs ru uk ko fi hu bg'.split()
CONF = {'high', 'medium', 'low', 'needs book source'}
SOURCE = re.compile(r'^(IATE \d+|TERMIUM [A-Z]{1,2}-\d+)$')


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
                    self.assertNotEqual(c['confidence'], 'needs book source', lg)
                else:
                    self.assertEqual((c['source'], c['confidence']), ('', 'needs book source'), lg)
                    self.assertTrue(c['note'], lg + ': an empty cell says why')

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
