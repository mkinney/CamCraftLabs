# Provenance: tests of a paragraph that a reader broke into lines (CamCraftLabs#1721); our own text.
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_feedback  # noqa: E402
import build  # noqa: E402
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

    def test_a_text_that_the_page_check_refuses_later_is_not_stored(self):
        """The bold name of a section, and a bold label of the app, each broken into two lines by the reader."""
        label = 'Open **Tool list** now.'
        self.put('docs/a.md', '# Place the stock\n\nSee **Place the stock**.\n\n%s\n' % label)
        self.put('assets/i18n/de.toml', '"Tool list" = "Liste der Werkzeuge"\n')
        self.commit()
        m = test_feedback.Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        m.put('a', label, 'Jetzt **Tool list** öffnen.', 'machine', '2026-12-19', [])
        m.save([])
        for source, text, why in (
                ('See **Place the stock**.', 'Siehe **Rohteil\\\nplatzieren**.',
                 'the reference to the section "Place the stock" does not give its translated heading'),
                (label, 'Jetzt **Liste\\\nder Werkzeuge** öffnen.', 'the app label "Liste der Werkzeuge" is there 0 times, not 1')):
            with self.subTest(source=source):
                now = self.record(source)
                code, out = self.give(text, text.replace('\\\n', ' '))
                self.assertEqual(code, 1, out)
                self.assertIn('a.md would not pass its check (%s)' % why, out)
                self.assertEqual(self.record(source), now)

    def test_saving_and_the_later_check_call_the_same_function(self):
        real = build.check_built

        def with_a_new_rule(pages, folder, *more):
            errors, good, without = real(pages, folder, *more)
            with open(os.path.join(folder, 'de', 'a.md'), encoding='utf-8') as fh:
                return errors + (['de/a.md: a new rule'] if 'Dann:' in fh.read() else []), good, without

        with mock.patch.object(build, 'check_built', with_a_new_rule):
            self.refused(SOURCE, LINES, 'a.md would not pass its check (a new rule)')
        self.assertEqual(self.give(LINES)[0], 0)
        self.run_tool('build')
        with mock.patch.object(build, 'check_built', with_a_new_rule):
            self.assertIn('de/a.md: a new rule', self.run_tool('check')[1])

    def test_a_fault_that_the_page_has_without_the_text_does_not_stop_it(self):
        self.put('docs/a.md', '# Open it.\n\n%s\n\nSee [this](#nowhere).\n' % SOURCE)
        self.commit()
        code, out = self.give(LINES)
        self.assertEqual(code, 0, out)

    def joined(self, page, texts):
        parts = report.joined(segment.parse(page + '\n'), [{'text': t} for t in texts])
        return [p.text for p in parts if isinstance(p, segment.Seg)]

    def test_the_longest_text_wins_in_every_order(self):
        two, three = 'Eins:\\\nzwei.', 'Eins:\\\nzwei.\\\nDrei.'
        wordy, bold = 'Eins:\\\n**%s**.' % ('viele ' * 9 + 'Worte'), 'Eins:\\\n**B**.\\\nDrei.'  # fewer lines, more letters
        for short, long in ((two, three), (wordy, bold)):
            for order in ((short, long), (long, short)):
                with self.subTest(order=order):
                    self.assertEqual(self.joined(long, order), [long])

    def test_texts_of_the_same_length_have_a_fixed_order(self):
        first, second = 'Eins.\\\nZwei.', 'Vier.\\\nEins.'  # both fit in the page, and share a line
        for order in ((first, second), (second, first)):
            with self.subTest(order=order):
                self.assertEqual(self.joined('Vier.\\\nEins.\\\nZwei.', order), ['Vier.', first])


def load_tests(loader, _tests, _pattern):
    return unittest.TestSuite(ReaderLines(n) for n in loader.getTestCaseNames(ReaderLines)
                              if n in ReaderLines.__dict__)
