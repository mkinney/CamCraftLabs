# Provenance: checks the CamCraft catalogue patches in data/camcraft-i18n and the term logic of camcraft_terms.py / camcraft_i18n.py (CamCraftLabs#662 piece 5); our own code.
# Run: python3 -I -m unittest discover -s scripts/glossary -p 'test_*.py'
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import camcraft_i18n as ci  # noqa: E402
import camcraft_terms as ct  # noqa: E402

OUT = os.path.join(HERE, '..', '..', 'data', 'camcraft-i18n')
PAIR = re.compile(r'^"((?:[^"\\]|\\.)*)"\s*=\s*"((?:[^"\\]|\\.)*)"\s*(#.*)?$')


def lang_dirs():
    return sorted(d for d in os.listdir(OUT) if os.path.isdir(os.path.join(OUT, d)))


class TermLogic(unittest.TestCase):
    def setUp(self):
        self.terms = [(t, ct.term_regex(t)) for t in sorted(['stock', 'stock to leave', 'tool', 'WCS', 'ID'],
                                                             key=lambda t: -len(t))]

    def test_longest_term_wins_and_plurals_match(self):
        found = ct.find_terms('Stock to leave on tools', self.terms)
        self.assertEqual([f[0] for f in found], ['stock to leave', 'tool'])

    def test_acronyms_match_capitals_only(self):
        self.assertEqual(ct.find_terms('condition id', self.terms), [])
        self.assertEqual([f[0] for f in ct.find_terms('Pick the WCS', self.terms)], ['WCS'])

    def test_a_term_inside_a_longer_word_is_not_found(self):
        self.assertEqual(ct.find_terms('Toolbar stockpile', self.terms), [])

    def test_one_term_refuses_a_cell_with_two(self):
        self.assertIsNone(ct.one_term('bac (chuck jaw); falcă (vise jaw)'))
        self.assertEqual(ct.one_term('alezare (operation)'), 'alezare')

    def test_case_follows_the_key(self):
        self.assertEqual(ci.cased('SETUP', 'uppställning', 'sv'), 'UPPSTÄLLNING')
        self.assertEqual(ci.cased('Tool', 'sculă', 'ro'), 'Sculă')
        self.assertEqual(ci.cased('tool', 'Werkzeug', 'de'), 'Werkzeug')
        self.assertEqual(ci.cased('tool', 'Outil', 'fr'), 'outil')

    def test_escape_round_trips(self):
        s = 'a "b"\\c\nd'
        self.assertEqual(ct.unescape(ct.escape(s)), s)

    def test_composed_line_keeps_placeholders_and_terms(self):
        row = {'words': [('tool', 'tool', ct.B, 'Werkzeug', '', '', 'shop', False)]}
        self.assertEqual(ci.check_composed('{n} tools', '{n} Werkzeuge', row, 'de'), '')
        self.assertIn('placeholders', ci.check_composed('{n} tools', 'Werkzeuge', row, 'de'))
        self.assertIn('does not use', ci.check_composed('{n} tools', '{n} Fräser', row, 'de'))
        self.assertIn('translator', ci.check_composed('{n} tools', 'SKIP: wrong sense', row, 'de'))

    def test_an_inflected_term_is_found(self):
        self.assertTrue(ci.stems_ok('Alege axa', 'axă', 'ro'))
        self.assertTrue(ci.stems_ok('Werkzeuge wechseln', 'Werkzeug', 'de'))
        self.assertFalse(ci.stems_ok('Plaquette de filetage', 'plaquette de coupe', 'fr'))

    def test_keep_english_term_must_stay_english(self):
        row = {'words': [('post', 'post', ct.K, 'post', '', '', 'shop', False)]}
        self.assertEqual(ci.check_composed('Post {x}', 'Post {x}-ul', row, 'ro'), '')
        self.assertIn('does not use', ci.check_composed('Post {x}', 'Procesor final {x}', row, 'ro'))


class PatchFiles(unittest.TestCase):
    def test_every_language_has_its_files(self):
        for lang in ci.LANGS:
            names = os.listdir(os.path.join(OUT, lang))
            self.assertIn(lang + '.toml', names, lang)
            self.assertTrue(any(n.startswith('native-check') for n in names), lang)
            self.assertTrue(any(n.startswith('left') for n in names), lang)

    def test_catalogues_read_as_camcraft_catalogues(self):
        """The rules of CamCraft's reader (crates/i18n/src/parse.rs) and checker (scripts/i18n/check.py)."""
        for lang in ci.LANGS:
            path = os.path.join(OUT, lang, lang + '.toml')
            seen = set()
            with open(path, encoding='utf-8') as fh:
                text = fh.read()
            for number, line in enumerate(text.splitlines(), 1):
                t = line.strip()
                if not t or t.startswith('#'):
                    continue
                m = PAIR.match(t)
                self.assertTrue(m, '%s line %d is not a pair' % (lang, number))
                key, value = ct.unescape(m.group(1)), ct.unescape(m.group(2))
                self.assertTrue(key and value.strip(), '%s line %d' % (lang, number))
                self.assertNotEqual(key, value, '%s line %d is its own translation' % (lang, number))
                tail = key[len(key.rstrip()):]  # a key that ends in a line break keeps it in the translation
                self.assertEqual(value[len(value.rstrip()):], tail, '%s line %d: trailing space' % (lang, number))
                self.assertNotIn(key, seen, '%s line %d: duplicate key' % (lang, number))
                seen.add(key)
                self.assertEqual(sorted(ci.PH.findall(key)), sorted(ci.PH.findall(value)), '%s line %d' % (lang, number))
                self.assertEqual(key.count('\n'), value.count('\n'), '%s line %d' % (lang, number))

    def test_data_files_have_provenance_and_stay_under_400_lines(self):
        for lang in lang_dirs():
            for name in os.listdir(os.path.join(OUT, lang)):
                with open(os.path.join(OUT, lang, name), encoding='utf-8') as fh:
                    lines = fh.read().splitlines()
                if name.endswith('.tsv'):
                    self.assertTrue(lines[0].startswith('# provenance:'), name)
                    self.assertLess(len(lines), 400, '%s/%s' % (lang, name))

    def test_no_translation_names_a_private_path_or_mail(self):
        bad = re.compile(r'/Users/|/home/|@[a-z0-9-]+\.[a-z]{2,}')
        for lang in lang_dirs():
            for name in os.listdir(os.path.join(OUT, lang)):
                with open(os.path.join(OUT, lang, name), encoding='utf-8') as fh:
                    text = fh.read()
                self.assertIsNone(bad.search(text), '%s/%s' % (lang, name))


if __name__ == '__main__':
    unittest.main()
