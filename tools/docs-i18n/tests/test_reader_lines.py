# Provenance: tests of a paragraph that a reader broke into lines (CamCraftLabs#1721); our own text.
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_feedback  # noqa: E402
import checks  # noqa: E402
import report  # noqa: E402
import segment  # noqa: E402

SOURCE = 'Read [one](b.md), then cut 4 mm as in [two](b.md#x).'
NOW = 'Lies [eins](b.md), dann 4 mm wie in [zwei](b.md#x).'
LINES = 'Lies [eins](b.md)\\\nDann:\\\n4 mm wie in [zwei](b.md#x).'
QUOTED, SECOND, CODE = 'Read this first.', 'Then read that.', 'Set `G54 P1` now.'


class ReaderLines(test_feedback.Feedback):
    def setUp(self):
        super().setUp()
        self.put('docs/a.md', '# Open it.\n\n%s\n\n- Leave 0.4 mm of stock.\n\n  %s\n\n> %s\n\n%s\n' % (
            SOURCE, SECOND, QUOTED, CODE))
        self.put('docs/b.md', '# Open this.\n\n<a id="x"></a>\n')
        self.commit()
        m = test_feedback.Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        for source, text in ((SOURCE, NOW), (QUOTED, 'Lies dies zuerst.'), (SECOND, 'Lies dann das.'),
                             (CODE, 'Jetzt `G54 P1` setzen.')):
            m.put('a', source, text, 'machine', '2026-12-19', [])
        m.save([])

    def give(self, text, paragraph=NOW):
        name = os.path.join(self.tmp.name, 'new.md')
        with open(name, 'w', encoding='utf-8') as fh:
            fh.write(text + '\n')
        return self.issue(paragraph, 'x', '--text', name, '--accept')

    def test_the_lines_are_stored_and_nothing_gets_lost(self):
        for bad, why in ((LINES.replace('[zwei](b.md#x)', 'zwei'), 'code or links'), (LINES.replace('4 mm', ''), 'numbers'),
                         (LINES.replace('\\\n', '\n'), 'line break'), (LINES.replace('Dann', '- Dann'), 'line break'),
                         (LINES.replace('\\\n', '\n\n', 1), 'other blocks')):
            with self.subTest(bad=bad):
                code, out = self.give(bad)
                self.assertEqual(code, 1, out)
                self.assertIn(why, out)
        code, out = self.give(LINES)
        self.assertEqual(code, 0, out)
        self.assertEqual((self.record(SOURCE)['text'], self.record(SOURCE)['reviewed']), (LINES, 'yes'))
        code, out = self.issue('Lies eins\nDann:\n4 mm wie in zwei.', NOW)  # copied from the page
        self.assertEqual(code, 0, out)

    def refused(self, source, text, why):
        now = self.record(source)
        code, out = self.give(text, now['text'])
        self.assertEqual(code, 1, out)
        self.assertIn(why, out)
        self.assertEqual(self.record(source), now)  # nothing is saved: the correction stays open

    def test_an_empty_line_in_the_label_of_a_link_is_refused(self):
        self.refused(SOURCE, NOW.replace('[eins]', '[das\n\neine]'), 'a.md would have other blocks')

    def test_lines_in_a_quoted_paragraph_are_refused(self):
        for end in ('\\\n', '\n\n'):
            with self.subTest(end=end):
                self.refused(QUOTED, 'Lies dies%szuerst.' % end, 'a.md would have other blocks')

    def test_lines_in_the_second_paragraph_of_a_list_item_are_refused(self):
        self.refused(SECOND, 'Lies dann\n\ndas.', 'a.md would have other blocks')
        self.refused(SECOND, 'Lies dann\\\ndas.', 'a.md would not pass its check')

    def test_a_line_end_in_code_is_refused(self):
        self.refused(CODE, 'Jetzt `G54\\\nP1` setzen.', 'a.md would have other code pieces')

    def test_lines_that_are_accepted_pass_the_check_of_the_built_page(self):
        self.assertEqual(self.give(LINES)[0], 0)
        self.run_tool('build')
        self.assertIn(' 0 page errors', self.run_tool('check')[1])

    def test_an_item_of_a_list_has_one_line(self):
        code, out = self.give('0.4 mm Rohteil\\\nlassen.', test_feedback.LEAVE)
        self.assertEqual(code, 1, out)
        self.assertIn('line break', out)

    def test_a_built_page_with_the_lines_is_compared_as_one_paragraph(self):
        records = [{'text': LINES}]
        english, built = '# A\n\n%s\n\nEnd.\n' % SOURCE, '# A\n\n%s\n\nEnde.\n' % LINES

        def errors(page):
            parts = report.joined(segment.parse(page), records)
            return checks.page_errors(english, segment.render(parts, lambda s: checks.one_line(s.text)))

        self.assertEqual(errors(built), [])
        self.assertTrue(errors(built.replace('[eins](b.md)', 'eins')))
        self.assertTrue(errors(built.replace('Ende.', 'Ende.\n\nNoch ein Absatz.')))


def load_tests(loader, _tests, _pattern):
    return unittest.TestSuite(ReaderLines(n) for n in loader.getTestCaseNames(ReaderLines)
                              if n in ReaderLines.__dict__)
