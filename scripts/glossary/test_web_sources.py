# Provenance: checks the web-source pass (<lang>-web.tsv and its source lists, CamCraftLabs#1223, #1244); our own code.
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import termbase as tb  # noqa: E402
from camcraft_terms import tsv  # noqa: E402

ROOT = tb.GLOSSARY
WEB_FILE = re.compile(r'^([a-z]{2}(?:-CN)?)-web\.tsv$')
COLUMNS = 'rank term meaning language native_term source confidence note'.split()
SOURCE_COLUMNS = 'id kind language citation url licence read'.split()
REJECTED_COLUMNS = 'rank term language rejected_word source actual_sense'.split()
KINDS = {'termbase', 'dictionary', 'book', 'course', 'thesis', 'curriculum', 'manual', 'regulation', 'article', 'web'}
CITE = re.compile(r'^([A-Z]{2}-[A-Z0-9-]+) (p\. \d+|pp\. \d+-\d+|PDF p\. \d+|p\. L 165/\d+|entry [^,;]+|section \S.*)$')


def web_langs():
    return sorted(m.group(1) for m in map(WEB_FILE.match, os.listdir(ROOT)) if m)


def path(lang, part=''):
    return os.path.join(ROOT, '%s-web%s.tsv' % (lang, part))


class WebSources(unittest.TestCase):
    def terms(self):
        return {t['term']: t for name in ('terms.tsv', 'terms-more.tsv', 'terms-products.tsv')
                for t in tsv(os.path.join(ROOT, name))}

    def test_a_web_row_is_read_before_the_app_string(self):
        with tempfile.TemporaryDirectory() as d:
            for name, word, source, conf in (('ca-web', 'fons', 'CA-X p. 2', 'medium'),
                                             ('ca-solidcraft', 'terra', 'SolidCraft x', 'app UI string')):
                with open(os.path.join(d, name + '.tsv'), 'w', encoding='utf-8') as fh:
                    fh.write('\t'.join(COLUMNS) + '\n' + '\t'.join(['24', 'floor', 'm', 'ca', word, source, conf, '']) + '\n')
            with open(os.path.join(d, 'ca-web-sources.tsv'), 'w', encoding='utf-8') as fh:
                fh.write('no term file\n')
            self.assertEqual(tb.languages(d), ['ca'])
            self.assertEqual([(r['native_term'], r['origin']) for r in tb.language_rows(d, 'ca')],
                             [('fons', 'books'), ('terra', 'solidcraft')])

    def test_each_source_is_open_and_names_its_licence(self):
        self.assertTrue(web_langs())
        for lang in web_langs():
            sources = tsv(path(lang, '-sources'))
            self.assertEqual(len({s['id'] for s in sources}), len(sources), lang)
            cited = {CITE.match(r['source']).group(1) for r in tsv(path(lang))}
            self.assertEqual(cited - {s['id'] for s in sources}, set(), lang)
            for s in sources:
                self.assertEqual(list(s), SOURCE_COLUMNS, s['id'])
                self.assertIn(s['kind'], KINDS, s['id'])
                self.assertEqual(s['language'], lang, s['id'])
                self.assertRegex(s['url'], r'^https?://\S+$', s['id'])
                self.assertTrue(s['citation'] and s['licence'], s['id'] + ': "not stated" is an answer, a blank is not')
                self.assertRegex(s['read'], r'^\d{4}-\d{2}-\d{2}$', s['id'])

    def test_each_row_cites_a_place_and_says_what_two_readers_found(self):
        terms = self.terms()
        for lang in web_langs():
            cells = tsv(path(lang))
            self.assertEqual([int(c['rank']) for c in cells], sorted(int(c['rank']) for c in cells), lang)
            for c in cells:
                where = '%s %s %s' % (lang, c['term'], c['native_term'])
                self.assertEqual(list(c), COLUMNS, where)
                want = terms[c['term']]
                self.assertEqual((c['rank'], c['meaning'], c['language']), (want['rank'], want['meaning'], lang), where)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, where + ': a term, not a text')
                self.assertNotIn('-/', c['native_term'], where + ': docs-i18n splits at "/" and would accept each half')
                self.assertRegex(c['source'], CITE, where)
                self.assertIn(c['confidence'], tb.CONFIDENCE, where)
                if c['confidence'] == 'high':
                    self.assertIn('agrees with ', c['note'], where + ': high needs a second, independent source')
                if c['confidence'] == 'low':
                    self.assertTrue(c['note'], where + ': a low row says why')

    def test_a_rejected_word_is_not_offered_from_the_same_place(self):
        terms = self.terms()
        for lang in web_langs():
            ids = {s['id'] for s in tsv(path(lang, '-sources'))}
            offered = {(r['term'], r['native_term'].lower(), r['source']) for r in tsv(path(lang))}
            for c in tsv(path(lang, '-rejected')):
                where = '%s %s %s' % (lang, c['term'], c['rejected_word'])
                self.assertEqual(list(c), REJECTED_COLUMNS, where)
                self.assertEqual((c['rank'], c['language']), (terms[c['term']]['rank'], lang), where)
                m = CITE.match(c['source'])
                self.assertTrue(m and m.group(1) in ids, where)
                self.assertTrue(c['rejected_word'] and c['actual_sense'], where)
                self.assertNotIn((c['term'], c['rejected_word'].lower(), c['source']), offered, where)


if __name__ == '__main__':
    unittest.main()
