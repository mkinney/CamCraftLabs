# Provenance: tests that indented code, file names, whole units and link targets survive a translation, with seeded faults; our own text (CamCraftLabs#768).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import protect  # noqa: E402
import segment  # noqa: E402


def texts(page):
    return [s.text for s in segment.segments(page)]


def unchanged(page):
    return segment.render(segment.parse(page), lambda s: s.text)


class IndentedCode(unittest.TestCase):
    PAGE = 'Run this:\n\n    echo hello\n\n      echo two\n\techo three\n\nThen stop.\n'

    def test_it_is_no_segment_and_stays_as_it_is(self):
        self.assertEqual(texts(self.PAGE), ['Run this:', 'Then stop.'])
        self.assertEqual(unchanged(self.PAGE), self.PAGE)
        self.assertEqual(checks.outline(self.PAGE)['code'], ['    echo hello\n\n      echo two\n\techo three\n'])

    def test_a_changed_line_is_found_on_the_built_page(self):
        for old, new in (('echo hello', 'echo hallo'), ('echo two', 'echo zwei'), ('echo three', 'echo drei'),
                         ('hello\n\n', 'hello\n')):
            errors = checks.page_errors(self.PAGE, self.PAGE.replace(old, new, 1))
            self.assertTrue(any(e.startswith('code blocks') for e in errors), (old, errors))

    def test_in_a_list_the_code_starts_four_columns_after_the_text(self):
        page = '1. First\n\n   more text\n\n       G1 X5\n\n    still text\n\n- [ ] task\n\n      G1 X6\n'
        self.assertEqual(texts(page), ['First', 'more text', 'still text', 'task'])
        self.assertEqual(checks.outline(page)['code'], ['       G1 X5\n', '      G1 X6\n'])
        self.assertEqual(unchanged(page), page)

    def test_nested_items_are_text(self):
        page = '- a\n    - b\n        - c\n\n          text of c\n\ntext\n'
        self.assertEqual(texts(page), ['a', 'b', 'c', 'text of c', 'text'])

    def test_an_item_can_start_with_code(self):
        self.assertEqual(texts('-     G1 X5\n- text\n'), ['text'])

    def test_a_deep_line_goes_on_with_its_paragraph(self):
        self.assertEqual(texts('some text\n        and more\n'), ['some text and more'])

    def test_code_in_a_quote(self):
        for page in ('> text\n>\n>     G1 X5\n', '> text\n>\n> ```\n> G1 X5\n> ```\n'):
            self.assertEqual(texts(page), ['text'])
            self.assertEqual(unchanged(page), page)
            self.assertTrue(checks.page_errors(page, page.replace('X5', 'X6')), page)


class FileNames(unittest.TestCase):
    def test_they_are_hidden_from_the_translator(self):
        text = 'Open settings.toml, docs/a.md or *.nc in ~/camcraft and C:\\cam\\out; a .step file.'
        hidden, spans = protect.hide(text, {})
        self.assertEqual(spans, ['settings.toml', 'docs/a.md', '*.nc', '~/camcraft', 'C:\\cam\\out', '.step'])
        self.assertEqual(hidden, 'Open ⟦1⟧, ⟦2⟧ or ⟦3⟧ in ⟦4⟧ and ⟦5⟧; a ⟦6⟧ file.')
        self.assertEqual(protect.restore(hidden, spans), text)

    def test_other_text_with_dots_and_slashes_is_not(self):
        self.assertEqual(protect.files('e.g. Z-depth and/or 0.4.0, i.e. step. Next: NeoTech/Camcraft, a/b.'), [])

    def test_a_translated_name_is_found(self):
        source, target = 'Open settings.toml and run.', 'Öffne einstellungen.toml und starte.'
        self.assertIn('file names: lost settings.toml; new einstellungen.toml',
                      checks.text_errors(source, target, 'paragraph'))
        self.assertTrue(checks.page_errors(source + '\n', target + '\n'))
        self.assertTrue(checks.page_errors('**settings.toml** x\n', '**einstellungen.toml** x\n'))


class Units(unittest.TestCase):
    def test_a_changed_unit_is_found(self):
        for source, target in (
                ('Feed 0.1 mm/rev.', 'Vorschub 0.1 mm/min.'), ('Feed 0.1 mm/rev.', 'Vorschub 0.1 mm.'),
                ('Feed 0.1 mm/tooth.', 'Vorschub 0.1 mm/rev.'), ('At 500 rpm.', 'Bei 500 m/min.'),
                ('At 500 rpm.', 'Bei 500.'), ('20 in/min', '20 mm/min'), ('3 cm³/min', '3 cm²/min'),
                ('40 °C', '40 °F')):
            self.assertTrue(checks.text_errors(source, target, 'paragraph'), (source, target))
            self.assertTrue(checks.page_errors(source + '\n', target + '\n'), (source, target))

    def test_a_kept_unit_passes(self):
        for source, target in (
                ('Feed 0.1 mm/rev at 500 rpm.', 'Bei 500 rpm ist der Vorschub 0.1 mm/rev.'),
                ('a feed of 0.1 mm/rev', '进给为0.1mm/rev。'), ('step 2 in the list', 'Schritt 2 der Liste'),
                ('0.2 mm/side', '0.2 mm/Seite')):
            self.assertEqual(checks.text_errors(source, target, 'paragraph'), [], (source, target))

    def test_a_unit_does_not_come_from_the_next_segment(self):
        self.assertEqual(checks.page_errors('| 5 | ms count |\n|---|---|\n', '| 5 | Anzahl ms |\n|---|---|\n'), [])


class LinkTargets(unittest.TestCase):
    def test_a_target_must_follow_its_text(self):
        hidden, spans = protect.hide('see [the part](#a) here and [b][ref]', {})
        self.assertEqual(protect.link_errors(hidden, spans), [])
        self.assertEqual(protect.link_errors('[![x]⟦1⟧]⟦2⟧', ['(a.png)', '(b)']), [])
        for bad in ('siehe [den Teil] hier ⟦1⟧', 'siehe den Teil]⟦1⟧', '⟦1⟧ siehe [den Teil]'):
            self.assertTrue(protect.link_errors(bad, ['(#a)']), bad)


if __name__ == '__main__':
    unittest.main()
