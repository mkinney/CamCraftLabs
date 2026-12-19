# Provenance: tests of what a translated sentence keeps of an axis move (letter, sign, decimal point), on sentences of our own; our own code (CamCraftLabs#768).
# python3 -I -m unittest discover -s scripts/docs-i18n -p 'test_*.py'
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import keep  # noqa: E402


class SignedValues(unittest.TestCase):
    def wrong(self, source, text):
        return keep.problems(source, text, 'paragraph')

    def test_a_signed_value_keeps_its_sign_and_its_axis(self):
        for source, good, bad in (
                ('Move to X-5 mm.', 'Gehe zu X-5\u00a0mm.', ('X+5 mm', 'Y-5 mm', 'X5 mm', 'X–5 mm', '-5 mm', 'X±5 mm')),
                ('Move to X−5 mm.', 'Gehe zu X-5 mm.', ('X+5 mm', 'X 5 mm')),
                ('Move to X -5 mm.', 'Gehe zu X-5 mm.', ('X +5 mm', 'Y -5 mm', 'X 5 mm')),
                ('Move to X = -5 mm.', 'Gehe zu X = -5 mm.', ('X = +5 mm', 'Z = -5 mm', 'X = 5 mm')),
                ('Move to X - 5 mm.', 'Gehe zu X - 5 mm.', ('X + 5 mm', 'Y - 5 mm')),
                ('Move to X-.5 Y+2.', 'Gehe zu Y+2 X-.5.', ('X+.5 Y+2', 'X-5 Y+2', 'X+2 Y-.5')),
                ('Cut -.5 mm.', 'Schneide -.5 mm.', ('+.5 mm', '.5 mm', '-5 mm')),
                ('Cut .5 mm.', 'Schneide .5 mm.', ('5 mm', '-.5 mm'))):
            self.assertEqual(self.wrong(source, good), [], source)
            for text in bad:
                self.assertTrue(self.wrong(source, 'Gehe zu %s.' % text), '%s %s' % (source, text))
        self.assertEqual(self.wrong('A -5 mm offset, see Fig.5', 'Ein Versatz von -5 mm, siehe Bild 5'), [])
        self.assertEqual(self.wrong('A format-10 file', 'Soubor formát-10'), [])
        self.assertTrue(self.wrong('Set ΔX-5 mm', 'ΔX+5 mm setzen'))

    def test_a_text_may_start_with_an_inline_tag(self):
        self.assertEqual(self.wrong('Press <kbd>Esc</kbd>.', '<kbd>Esc</kbd> drücken.'), [])
        self.assertTrue(self.wrong('The tag <div> is', '<div> ist'))


if __name__ == '__main__':
    unittest.main()
