# Provenance: checks the question cards for native readers (data/glossary/questions, CamCraftLabs#1244); our own code.
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import questions as q  # noqa: E402
import termbase  # noqa: E402

TERMS = {'peck': {'term': 'peck', 'rank': '217', 'meaning': 'drill in steps'}}
CARD = """# Questions

## sv-217

- **Term:** peck
- **Meaning:** drill in steps
- **Our word:** stick
- **Other word:** stegborrning
- **Sentence:** Djupa hål görs med ___.
- **Why we ask:** One maker has the other word.
"""


class Questions(unittest.TestCase):
    def read(self, text):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, 'sv.md')
            with open(path, 'w', encoding='utf-8') as fh:
                fh.write(text)
            return q.cards(path, 'sv', TERMS)

    def test_a_card_gives_every_column(self):
        card, = self.read(CARD)
        self.assertEqual((card['id'], card['our_word'], card['other_word']), ('sv-217', 'stick', 'stegborrning'))
        self.assertEqual(set(q.COLUMNS) - set(card), {'answer', 'reader_note'})

    def test_a_broken_card_is_refused(self):
        for old, new in (('- **Our word:** stick\n', ''), ('drill in steps', 'another sense'), ('___', 'stick'),
                         ('## sv-217', '## sv-218'), ('## sv-217', '## peck'), ('## sv-217', '## nl-217')):
            with self.subTest(new=new), self.assertRaises(ValueError):
                self.read(CARD.replace(old, new))
        with self.assertRaises(ValueError):
            self.read(CARD + CARD)

    def test_every_committed_file_can_be_read(self):
        folder = os.path.join(q.GLOSSARY, 'questions')
        languages = [n[:-3] for n in sorted(os.listdir(folder)) if n.endswith('.md') and n != 'README.md']
        self.assertTrue(languages)
        for language in languages:
            solid = {r['term'] for r in termbase.language_rows(q.GLOSSARY, language)
                     if r['confidence'] in ('high', 'medium', 'reviewer-term', 'confirmed', 'keep-english')}
            cards = q.load(q.GLOSSARY, language)
            self.assertTrue(cards, language)
            for card in cards:
                if card['our_word'] == '(none yet)':
                    self.assertNotIn(card['term'], solid, card['id'] + ': the glossary has a word now')


if __name__ == '__main__':
    unittest.main()
