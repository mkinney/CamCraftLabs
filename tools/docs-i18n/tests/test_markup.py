# Provenance: tests that HTML, comments and template calls are copied, that a translation cannot add one, and that copied lines are compared, with seeded faults; our own text (CamCraftLabs#768).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import segment  # noqa: E402


def texts(page):
    return [s.text for s in segment.segments(page)]


def unchanged(page):
    return segment.render(segment.parse(page), lambda s: s.text)


class AddedMarkup(unittest.TestCase):
    def test_a_translation_cannot_add_markup_code_or_links(self):
        source = 'Stop the spindle first.'
        for target in ('Zuerst <!-- die Spindel stoppen.', 'Zuerst --> die Spindel stoppen.',
                       'Zuerst <!-- x --> die Spindel stoppen.', 'Zuerst {{ foo() }} die Spindel stoppen.',
                       'Zuerst {% foo() %} die Spindel stoppen.', 'Zuerst {{ die Spindel stoppen.',
                       'Zuerst {# die Spindel stoppen.', 'Stopp <script>alert()</script>.', 'Zuerst <b die Spindel stoppen.',
                       'Zuerst **<i>die</i>** Spindel stoppen.', 'Zuerst `die` Spindel stoppen.',
                       'Zuerst [die](x.md) Spindel stoppen.', '<div> Zuerst die Spindel stoppen.',
                       '[a]: Zuerst die Spindel stoppen.'):
            self.assertTrue(checks.text_errors(source, target, 'paragraph'), target)
            try:
                errors = checks.page_errors(source + '\n', target + '\n')
            except segment.SegmentError as e:  # a comment without an end: check_pages reports it
                errors = [str(e)]
            self.assertTrue(errors, target)

    def test_markup_of_the_source_stays_allowed(self):
        for source, target in (
                ('Press <kbd>Esc</kbd> to stop.', 'Zum Stoppen <kbd>Esc</kbd> drücken.'),
                ('Use `<!--` and `a` --> b, x < 5.', 'Nutze `a` --> b und `<!--`, x < 5.')):
            self.assertEqual(checks.text_errors(source, target, 'paragraph'), [], target)
            self.assertEqual(checks.page_errors(source + '\n', target + '\n'), [], target)


class HtmlBlocks(unittest.TestCase):
    def test_they_are_copied_up_to_their_end(self):
        for block in ('<!--\nnote for editors\n-->\n', '<!-- one\n\ntwo\n\n- three -->\n',
                      '<script>\nlet a = 1;\n\nlet b = 2;\n</script>\n', '<pre>\nG1 X5\n\nG1 X6\n</pre>\n',
                      '<div>\ntext in the block\n</div>\n', '<my-tag a="b">\ntext\n'):
            page = 'Before.\n\n' + block + '\nAfter.\n'
            self.assertEqual(texts(page), ['Before.', 'After.'], block)
            self.assertEqual(unchanged(page), page)
            self.assertTrue(checks.page_errors(page, page.replace(block, block.replace('\n', ' x\n', 1))), block)

    def test_a_comment_in_a_quote_and_directly_after_text(self):
        self.assertEqual(texts('> a\n>\n> <!--\n> note\n> -->\n>\n> b\n'), ['a', 'b'])
        self.assertEqual(texts('a\n<!--\nnote\n-->\nb\n'), ['a', 'b'])

    def test_a_comment_without_an_end_is_refused(self):
        for page in ('<!-- note\n\ntext\n', '- <!-- note\n\n  text -->\n'):
            with self.assertRaises(segment.SegmentError):
                segment.parse(page)

    def test_a_placeholder_at_a_line_start_is_text(self):
        self.assertEqual(texts('It says `move <i>\n<limit> rpm` here.\n'), ['It says `move <i> <limit> rpm` here.'])
        self.assertEqual(texts('<kbd>Esc</kbd> stops.\n'), ['<kbd>Esc</kbd> stops.'])


class CopiedLines(unittest.TestCase):
    PAGE = ('+++\ntitle = "T"\nweight = 3\n+++\n\n# Head {#own}\n\n> [!WARNING]\n> Text.\n\n{% note() %}\n\n'
            '<img src="a.png">\n\n---\n\n| a |\n|---:|\n| b |\n\n- [ ] task\n\n[r]: https://example.org/a\n')

    def test_a_changed_line_is_found(self):
        self.assertEqual(checks.page_errors(self.PAGE, unchanged(self.PAGE)), [])
        for old, new in (('weight = 3', 'weight = 4'), ('{#own}', '{#eigen}'), ('[!WARNING]', '[!NOTE]'),
                         ('note()', 'tip()'), ('a.png', 'b.png'), ('---\n\n|', '|'), ('|---:|', '|:---|'),
                         ('[ ]', '[x]'), ('example.org/a', 'example.org/b')):
            self.assertIn(old, self.PAGE)
            self.assertTrue(checks.page_errors(self.PAGE, self.PAGE.replace(old, new, 1)), old)


class MoreUnits(unittest.TestCase):
    def test_a_changed_unit_is_found(self):
        for old, new in (('5 min', '5 s'), ('70 bar', '70 psi'), ('20 kN', '20 N'), ('5 kg', '5 lb'), ('2 W', '2 kW'),
                         ('3 MPa', '3 kPa')):
            self.assertTrue(checks.text_errors('Use %s.' % old, '%s.' % new, 'paragraph'), old)
            self.assertTrue(checks.page_errors('Use %s.\n' % old, '%s.\n' % new), old)

    def test_a_word_is_no_unit(self):
        self.assertEqual(checks.numbers('5 minutes, G54 N10, 3 bars'), checks.numbers('5 Minuten, G54 N10, 3 x'))


if __name__ == '__main__':
    unittest.main()
