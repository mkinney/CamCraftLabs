# Provenance: tests that a word for one part or kind of a thing, or one spelling of it, is not the only word that the check accepts; our own text (CamCraftLabs#1244).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from glossary import Glossary  # noqa: E402

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', 'data', 'glossary')

# language, term, the narrow word (a hint, not enforced), English text, a right translation without the narrow word.
# No text: a product term, which the check does not look for in a text; its card still told the translator to use the word.
NARROW = [
    ('it', 'orbit', 'orbitazione', 'Orbit', 'Orbita'),
    ('it', 'square', 'squadratura', 'Post a 20 x 20 mm square punch', 'Elaborare un punzone quadrato di 20 x 20 mm'),
    ('it', 'reach', 'lunghezza utile', 'The axis cannot reach the hole', "L'asse non può raggiungere il foro"),
    ('it', 'true', 'centraggio', 'The bar runs true', 'La barra gira senza oscillare'),
    ('it', 'true', 'centrato', 'The bar runs true', 'La barra gira senza oscillare'),
    ('it', 'bore', 'alesatura', 'Two bores line up', 'Due fori sono allineati'),
    ('es', 'condition', 'régimen', 'Load the condition for the finish cut.', 'Cargue la condición para el corte de acabado.'),
    ('es', 'vent land', 'longitud de la salida de gases', None, None),
    ('es', 'vent land', 'longitud del canal de ventilación', None, None),
    ('es', 'core pin', 'macho', None, None),
    ('es', 'tab', 'pestaña de sujeción', 'Cut the tab', 'Corte la pestaña'),
    ('es', 'tabs', 'pestañas de sujeción', 'Cut the tabs', 'Corte las pestañas'),
    ('ja', 'tab', '固定用タブ', 'Cut the tab', 'タブを切断します'),
    ('ko', 'nose', '노오즈', 'The nose of the insert', '인서트의 노즈'),
    ('ko', 'spark gap', '방전갭', 'Set the spark gap', '방전 갭을 설정하십시오'),
    ('ja', 'cusp', 'カスプハイト', 'The cusp is too high.', 'カスプが高すぎます。'),
    ('ja', 'skim', 'セカンドカット', 'The third skim', 'サードカット'),
    ('ko', 'skim', '2차 가공', 'The third skim', '3차 가공'),
]


class WebNearSenses(unittest.TestCase):
    def test_a_narrow_word_does_not_make_the_right_one_an_error(self):
        made = {}
        for lang, term, narrow, english, native in NARROW:
            g = made.setdefault(lang, Glossary(FOLDER, lang))
            with self.subTest(lang=lang, term=term, word=narrow):
                self.assertNotIn(narrow, g.card(term).get('use', []))
                self.assertIn(narrow, g.entries[term].hints, 'the record stays, as a hint')
                if english:
                    self.assertIn(term, g.find(english), 'the sentence has to use the term')
                    self.assertNotIn(term, g.violations(english, native, []))


if __name__ == '__main__':
    unittest.main()
