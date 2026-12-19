# Provenance: tests that a translation cannot switch code, links or images off with a backslash, cross HTML tags, or break a second place of its text, with seeded faults; our own text (CamCraftLabs#768).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import jobs  # noqa: E402
from memory import Memory, key  # noqa: E402


class Case(unittest.TestCase):
    def found(self, source, target):
        self.assertTrue(checks.text_errors(source, target, 'paragraph'), target)
        self.assertTrue(checks.page_errors(source + '\n', target + '\n'), target)

    def passes(self, source, target):
        self.assertEqual(checks.text_errors(source, target, 'paragraph'), [], target)
        self.assertEqual(checks.page_errors(source + '\n', target + '\n'), [], target)


class Escapes(Case):
    def test_an_added_backslash_is_found(self):
        source = 'See [it](b.md) and `G0` now.'
        self.passes(source, 'Siehe [dort](b.md) und `G0` jetzt.')
        for target in (r'Siehe \[dort](b.md) und `G0` jetzt.', r'Siehe [dort\](b.md) und `G0` jetzt.',
                       r'Siehe [dort](b.md) und \`G0` jetzt.', r'Siehe [dort](b.md) und \\`G0` jetzt.'):
            self.found(source, target)
        self.found('Press **Start `G0`** now.', r'Jetzt **Start \`G0`** drücken.')
        self.found('Press **Start** now.', r'Jetzt \**Start** drücken.')
        self.found('Press <kbd>Esc</kbd>.', r'\<kbd>Esc</kbd> drücken.')

    def test_a_backslash_of_the_source_stays_at_its_sign(self):
        source = r'Type \* or `G0`.'
        self.passes(source, r'`G0` oder \* eingeben.')
        self.found(source, '`G0` oder * eingeben.')
        self.found(source, r'\`G0` oder * eingeben.')

    def test_a_backslash_before_a_letter_may_get_another_letter(self):
        self.passes(r'The \part is here.', r'Hier ist das \Teil.')

    def test_a_link_stays_a_link_and_an_image_an_image(self):
        self.found('See [it](b.md).', 'Siehe ![dort](b.md).')
        self.found('![The part](b.svg)', '[Das Teil](b.svg)')
        self.passes('![The part](b.svg)', '![Das Teil](b.svg)')


class CrossedTags(Case):
    def test_they_are_found(self):
        self.found('Use <kbd>Esc</kbd> to stop.', 'Mit </kbd>Esc<kbd> stoppen.')
        self.found('Stop <b><i>now</i></b>.', 'Stopp <b><i>jetzt</b></i>.')

    def test_whole_pairs_may_move(self):
        self.passes('Press <kbd>Esc</kbd> or<br><b>stop</b>.', 'Mit <b>Stopp</b> oder<br><kbd>Esc</kbd> beenden.')

    def test_a_source_without_pairs_can_still_be_translated(self):
        self.passes('A <b> tag.', 'Ein <b> Tag.')


class TwoKinds(unittest.TestCase):
    PAGES = {'a.md': 'Open the part\n', 'b.md': '+++\ntitle = "Open the part"\n+++\n\nOpen the part\n'}

    def open_texts(self, memory):
        return {s['text']: s['kinds'] for s in jobs.pending(self.PAGES, memory, {})}

    def memory(self, text, reviewed='no'):
        m = Memory('no-such-folder', 'de')
        m.put('a', 'Open the part', text, 'test', '2026-12-19', [])
        m.records[key('Open the part')]['reviewed'] = reviewed
        return m

    def test_an_answer_must_fit_each_place(self):
        self.assertEqual(self.open_texts(Memory('no-such-folder', 'de'))['Open the part'], ['paragraph', 'front'])
        self.assertTrue(checks.text_errors('Open the part', 'Das "Teil" öffnen', 'paragraph', 'front'))
        self.assertEqual(checks.text_errors('Open the part', 'Das "Teil" öffnen', 'paragraph'), [])

    def test_a_record_that_does_not_fit_a_new_place_is_open_again(self):
        self.assertIn('Open the part', self.open_texts(self.memory('Das "Teil" öffnen')))
        self.assertNotIn('Open the part', self.open_texts(self.memory('Das Teil öffnen')))
        self.assertNotIn('Open the part', self.open_texts(self.memory('Das "Teil" öffnen', 'yes')))


if __name__ == '__main__':
    unittest.main()
