# Provenance: our own tests of word_case.py and of the capitals in data/glossary (CamCraftLabs#1247).
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import page_feedback as pf  # noqa: E402
import termbase as tb  # noqa: E402
import word_case as wc  # noqa: E402

HEAD = 'rank\tterm\tmeaning\tlanguage\tnative_term\tsource\tconfidence\tnote\n'


class GlossaryTests(unittest.TestCase):
    def test_no_word_has_a_capital_that_no_rule_allows(self):
        found = wc.wrong(tb.GLOSSARY)
        self.assertEqual(found, [], 'run word_case.py fix; for a name or an abbreviation, add it to KEEP '
                                    '(data/glossary/capitals.md)')

    def test_two_words_of_a_term_differ_by_more_than_capitals(self):
        self.assertEqual(wc.twins(tb.GLOSSARY), [])

    def test_the_exceptions_are_short_and_have_a_capital(self):
        self.assertLess(len(wc.KEEP), 50)
        self.assertEqual([k for k in wc.KEEP if k == k.lower()], [])


class RuleTests(unittest.TestCase):
    def test_the_rules_of_the_languages(self):
        for lang, term, word, want in (
                ('es', 'setup', 'CONFIGURACIÓN', 'configuración'), ('gl', 'body', 'Corpo', 'corpo'),
                ('ru', 'coolant', 'СОЖ', 'СОЖ'), ('bg', 'T-slot', 'Т-образен канал', 'Т-образен канал'),
                ('pl', 'Shore hardness', "Twardość Shore'a", "twardość Shore'a"), ('es', 'taper', 'Cono Morse', 'cono Morse'),
                ('fr', 'GD&T', 'GD&T', 'GD&T'), ('vi', 'drawing', 'Bản vẽ 2D', 'bản vẽ 2D'), ('el', 'x', 'ΆΞΟΝΑΣ', 'άξονας'),
                ('tr', 'trim', 'KIRP', 'kırp'), ('tr', 'gear', 'DİŞLİ', 'dişli'), ('tr', 'inch', 'İnç', 'inç'),
                ('sv', 'trim', 'KIRP', 'kirp'), ('ja', 'T-slot', 'T溝', 'T溝'), ('th', 'x', 'Helix', 'helix'),
                ('lo', 'arc', 'ໂຄ້ງ (Arc)', 'ໂຄ້ງ (arc)'), ('nl', 'NC', 'NC', 'NC'),
                ('de', 'tool', 'Werkzeug', 'Werkzeug'), ('de', 'tool', 'WERKZEUG', 'Werkzeug'),
                ('de', 'extrude', 'Extrudieren', 'extrudieren'), ('de', 'roughing', 'schruppen', 'Schruppen'),
                ('de', 'milling', 'Fräsen', 'Fräsen'), ('de', 'mate', 'Passend', 'passend'),
                ('de', 'through', 'Durch alles', 'durch alles'), ('de', 'table', 'Maschinentisch', 'Maschinentisch'),
                ('de', 'uncut stock', 'Restmaterial', 'Restmaterial'), ('de', 'mill', 'Fräsmaschine', 'Fräsmaschine'),
                ('de', 'soft jaws', 'weiche Backen', 'weiche Backen')):
            with self.subTest(lang=lang, word=word):
                self.assertEqual(wc.expected(word, lang, term), want)
                self.assertEqual(wc.expected(want, lang, term), want, 'a second run changes it again')

    def test_a_word_that_the_shops_keep_in_english_has_its_own_spelling(self):
        self.assertEqual(wc.expected('Woodruff key', 'ro', 'Woodruff key'), 'Woodruff key')


class FileTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.gdir = os.path.join(tmp.name, 'g')
        shutil.copytree(tb.GLOSSARY, self.gdir)

    def test_it_names_the_word_and_writes_only_the_word(self):
        file = Path(self.gdir, 'xx-web.tsv')
        row = '1\ttool\tCutting Tool\txx\t%s\tA Book p. 1\tmedium\tthe page has VÆRKTØJ\n'
        file.write_text('# A Comment\n' + HEAD + row % 'VÆRKTØJ', encoding='utf-8')
        self.assertEqual(wc.wrong(self.gdir, write=True), [('xx-web.tsv', 'tool', 'VÆRKTØJ', 'værktøj')])
        self.assertEqual(file.read_text(encoding='utf-8'), '# A Comment\n' + HEAD + row % 'værktøj')
        self.assertEqual(wc.wrong(self.gdir), [])

    def test_two_words_that_differ_by_capitals_are_found(self):
        Path(self.gdir, 'ka-web.tsv').write_text(
            HEAD + '1\ttool\tm\tka\tab\tA\tmedium\t\n1\ttool\tm\tka\tAb\tB\tmedium\t\n', encoding='utf-8')
        self.assertEqual(wc.twins(self.gdir), [('ka', 'tool', ['Ab', 'ab'])])

    def test_a_mark_with_the_old_capitals_gives_the_word_of_the_glossary(self):
        word = next(r for r in tb.language_rows(self.gdir, 'gl') if r['native_term'].isalpha())
        text = 'Native speaker: yes\ngl | %s | %s | right' % (word['term'], word['native_term'].upper())
        files, _ = pf.convert(text, self.gdir, '2026-12-24')
        cols, rows = files['gl-review.tsv']
        self.assertEqual(rows[0][cols.index('shown_term')], word['native_term'])


if __name__ == '__main__':
    unittest.main()
