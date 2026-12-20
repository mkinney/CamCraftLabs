# Provenance: checks the agent translations of older glossary terms, data/glossary/<lang>-gaps-agent.tsv (CamCraftLabs#756); our own code.
import os
import re
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import camcraft_terms  # noqa: E402
import termbase as tb  # noqa: E402
from test_product_agent_terms import SOURCE  # noqa: E402

GAP_FILE = re.compile(r'^([a-z]{2}(?:-CN)?)-gaps-agent\.tsv$')
# Older terms that the molding checks need in a sense that a turning source does not give.
TURNED_GROOVE = {'cs': 'podkos', 'hu': 'alámetszés', 'ro': 'contraînclinare', 'ru': 'поднутрение', 'tr': 'ters açı'}


def read(name):
    return tb.tsv(os.path.join(tb.GLOSSARY, name))


class GapAgentTerms(unittest.TestCase):
    def setUp(self):
        self.terms = {t['term']: t for name in ('terms.tsv', 'terms-more.tsv') for t in read(name)}
        self.files = {m.group(1): read(m.group(0)) for m in map(GAP_FILE.match, sorted(os.listdir(tb.GLOSSARY))) if m}

    def test_each_target_language_has_a_file(self):
        products = {name[:-len('-products-agent.tsv')] for name in os.listdir(tb.GLOSSARY)
                    if name.endswith('-products-agent.tsv')}
        self.assertEqual(set(self.files), products)

    def test_a_row_is_an_older_term_once_in_rank_order(self):
        for lang, cells in self.files.items():
            self.assertEqual({c['language'] for c in cells}, {lang})
            ranks = [int(c['rank']) for c in cells]
            self.assertEqual(ranks, sorted(set(ranks)), lang)
            for c in cells:
                term = self.terms[c['term']]
                self.assertEqual((c['rank'], c['meaning']), (term['rank'], term['meaning']), (lang, c['term']))

    def test_a_row_names_the_model_and_claims_no_source(self):
        for lang, cells in self.files.items():
            for c in cells:
                name = lang + ' ' + c['term']
                self.assertRegex(c['source'], SOURCE, name)
                self.assertIn(c['confidence'], {'agent', 'agent-doubt'}, name)
                self.assertTrue(c['native_term'] and len(c['native_term']) <= 60, name + ': a term, not a text')
                self.assertNotRegex(c['native_term'], r'[?|;*~#]|^\s|\s$', name)

    def test_one_word_for_two_terms_is_said_in_a_note(self):
        """Also against the product terms: German `Grat` is both the burr of a cut and the flash of a mold."""
        for lang, cells in self.files.items():
            words = {}
            for c in cells + read(lang + '-products-agent.tsv'):
                words.setdefault(c['native_term'].lower(), []).append(c)
            for c in cells:
                if len(words[c['native_term'].lower()]) > 1:
                    self.assertIn('the same word as', c['note'], (lang, c['term']))

    def test_a_gap_row_fills_the_termbase_and_never_hides_a_sourced_row(self):
        for lang, cells in self.files.items():
            rows = tb.language_rows(tb.GLOSSARY, lang)
            best = {r['term']: r for r in tb.best_rows(rows)}
            sourced = {r['term'] for r in rows if r['native_term'] and r['origin'] != 'agent'}
            for c in cells:
                self.assertTrue(best[c['term']]['native_term'], (lang, c['term']))
                self.assertEqual(best[c['term']]['origin'] == 'agent', c['term'] not in sourced, (lang, c['term']))

    def test_the_molding_undercut_is_not_the_turned_groove(self):
        for lang, word in TURNED_GROOVE.items():
            row = [c for c in self.files[lang] if c['term'] == 'undercut'][0]
            self.assertEqual(row['native_term'], word)
            self.assertIn('molding sense', row['note'])
            self.assertIn('relief groove', row['note'])

    def test_no_agent_word_reaches_a_camcraft_proposal(self):
        for lang in self.files:
            for term, row in camcraft_terms.resolve(tb.GLOSSARY, lang).items():
                self.assertNotIn('agent claude', str(row), (lang, term))


if __name__ == '__main__':
    unittest.main()
