# Provenance: tests that a term keeps the general word of its sense beside a narrow one, and that two terms of one
# sense share the word; our own text (CamCraftLabs#1244).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from glossary import Glossary  # noqa: E402

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'data', 'glossary')


class WebSharedWords(unittest.TestCase):
    def test_bar_keeps_its_general_word_beside_the_stock_name(self):
        g = Glossary(FOLDER, 'ja')
        self.assertIn('棒', g.entries['bar'].words)
        self.assertIn('棒材', g.entries['bar'].words)
        self.assertNotIn('bar', g.violations('Clamp the round bar', '丸棒をつかむ', []))

    def test_controller_shares_the_word_of_control(self):
        g = Glossary(FOLDER, 'ja')
        self.assertIn('制御装置', g.entries['controller'].words)
        self.assertNotIn('controller', g.violations('The controller shows an alarm.', '制御装置にアラームが表示されます。', []))


if __name__ == '__main__':
    unittest.main()
