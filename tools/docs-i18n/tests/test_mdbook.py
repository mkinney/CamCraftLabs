# Provenance: tests of the mdBook support: includes put in place, the menu SUMMARY.md; our own text (CamCraftLabs#768).
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import mdbook  # noqa: E402
import segment  # noqa: E402
import test_projects  # noqa: E402

MENU = ('# Summary\n\n[Start here](start.md)\n\n# User guide\n\n- [Draw a sketch](guide/a.md)\n'
        '  - [Agents [MCP]](guide/mcp.md)\n- [Later]()\n\n---\n\n[End](end.md)\n')
FILE = 'one\n<!-- ANCHOR: part -->\ntwo\n<!-- ANCHOR: in -->\nthree\n<!-- ANCHOR_END: in -->\n<!-- ANCHOR_END: part -->\nsix\n'


def expand(text, files, name='book/src/guide/a.md'):
    return mdbook.expand(text, name, files.__getitem__)


class Includes(unittest.TestCase):
    def test_each_form(self):
        for spec, want in (('', FILE.rstrip('\n')), (':1', 'one'), (':7:', '<!-- ANCHOR_END: part -->\nsix'), ('::1', 'one'),
                           (':1:2', 'one\n<!-- ANCHOR: part -->'), (':part', 'two\nthree'), (':in', 'three')):
            self.assertEqual(expand('a\n\n{{#include ../../../x.md%s}}\n\nb\n' % spec, {'x.md': FILE}),
                             'a\n\n%s\n\nb\n' % want, spec)

    def test_inside_code_and_inside_an_included_file(self):
        files = {'docs/x.md': 'See {{ #include sub/y.md }}.\n', 'docs/sub/y.md': 'this\n'}
        self.assertEqual(expand('````markdown\n{{#include ../../../docs/x.md}}\n````\n', files), '````markdown\nSee this.\n````\n')

    def test_what_is_left_alone(self):
        for text in ('\\{{#include x.md}}\n', '{{#command solid.hole}}\n', '{{ value }}\n', '{{< include x.md >}}\n'):
            self.assertEqual(expand(text, {}), text)

    def test_faults_are_errors_that_name_the_page(self):
        for spec, words in ((':9', 'has 8 lines'), (':5:2', 'has 8 lines'), (':nothing', 'no anchor nothing'),
                            (':1:2:3', 'the lines are not'), (':', 'the lines are not'), (':0', 'has 8 lines')):
            with self.assertRaisesRegex(ValueError, 'guide/a.md.*' + words):
                expand('{{#include ../../../x.md%s}}\n' % spec, {'x.md': FILE})
        for text, words in (('{{#include ../../../../x.md}}', 'outside the repository'), ('{{#include /etc/x}}', 'outside'),
                            ('{{#playground x.rs}}', 'not supported'), ('{{#title A page}}', 'not supported')):
            with self.assertRaisesRegex(ValueError, words):
                expand(text, {})

    def test_malformed_anchor_pairs_name_the_page(self):
        for text, words in (
                ('<!-- ANCHOR_END: part -->', 'unmatched end'),
                ('<!-- ANCHOR: part -->\ntext', 'has no end'),
                ('<!-- ANCHOR: part -->\n<!-- ANCHOR: part -->', 'unmatched start')):
            with self.subTest(text=text), self.assertRaisesRegex(ValueError, 'guide/a.md.*part.*' + words):
                expand('{{#include ../../../x.md:part}}', {'x.md': text})

    def test_repeated_complete_anchor_pairs_keep_their_text(self):
        text = ('<!-- ANCHOR: part -->\none\n<!-- ANCHOR_END: part -->\noutside\n'
                '<!-- ANCHOR: part -->\ntwo\n<!-- ANCHOR_END: part -->\n')
        self.assertEqual(expand('{{#include ../../../x.md:part}}', {'x.md': text}), 'one\ntwo')

    def test_a_file_that_includes_itself_ends(self):
        with self.assertRaisesRegex(ValueError, 'more than 10 includes'):
            expand('{{#include a.md}}', {'book/src/guide/a.md': '{{#include a.md}}'})


class Menu(unittest.TestCase):
    def titles(self, text):
        return [(s.kind, s.text) for s in segment.segments(segment.Summary(text))]

    def test_only_the_titles_are_text(self):
        self.assertEqual(self.titles(MENU), [
            ('entry', 'Start here'), ('heading', 'User guide'), ('entry', 'Draw a sketch'), ('entry', 'Agents [MCP]'),
            ('entry', 'Later'), ('entry', 'End')])
        self.assertEqual(segment.render(segment.parse(segment.Summary(MENU)), lambda s: s.text), MENU)
        self.assertEqual(mdbook.chapters(MENU), ['start.md', 'guide/a.md', 'guide/mcp.md', 'end.md'])

    def test_a_changed_menu_is_found(self):
        self.assertEqual(mdbook.summary_errors(MENU, MENU.replace('Later', 'Später'), {}), [])
        for old, new, words in (('guide/a.md', 'guide/b.md', 'from line 7'), ('  - [Agents', '- [Agents', 'from line 8'),
                                ('[End](end.md)\n', '', 'from line 13'), ('- [Later]()\n', '', 'from line 9'),
                                ('Later', 'Later 2', 'numbers: new 2'), ('Later', 'Lat]er', 'no partner'),
                                ('# Summary\n', '> A banner\n\n# Summary\n', 'from line 1')):
            found = mdbook.summary_errors(MENU, MENU.replace(old, new), {})
            self.assertTrue(found and words in found[0], (new, found))

    def test_a_bracket_with_no_partner_cannot_stand_in_the_menu(self):
        for text, bad in (('a ] b', True), (']a[', True), ('a [b', True), ('a [b] c', False), ('a \\] b', False), ('`]`', False)):
            self.assertEqual(bool(checks.kind_errors(text, ['entry'])), bad, text)
            self.assertEqual(checks.kind_errors(text, ['heading']), [])


class Cells(unittest.TestCase):
    def test_signs_in_two_cells_are_no_tag(self):
        row = '| %s | %s |\n| --- | --- |\n| <all | done> |\n'
        self.assertEqual(checks.page_errors(row % ('Name', 'State'), (row % ('Name', 'Zustand')).replace('<all', '<alle')), [])
        self.assertTrue(checks.page_errors(row % ('a', 'b'), (row % ('a', 'b')).replace('<all', 'all')))


class Book(test_projects.SolidCraftRun):
    """The whole run on a small book, with the set-up of the SolidCraft tests."""

    def setUp(self):
        super().setUp()
        self.write('book/src/SUMMARY.md', '# Summary\n\n- [Draw a sketch](guide/a.md)\n- [Agents](guide/mcp.md)\n- [Made](made.md)\n')
        self.write('book/src/guide/mcp.md', '{{#include ../../../docs/mcp.md}}\n')
        self.write('docs/mcp.md', '# Agents\n\nStart the server.\n')
        self.commit()
        self.round = 0

    def write(self, name, text):
        path = os.path.join(self.repo, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, 'w', encoding='utf-8') as fh:
            fh.write(text)

    def book(self, cmd, *more):
        return self.run_tool(cmd, '--page', 'SUMMARY.md', '--page', 'guide/mcp.md', *more)

    def answer(self):
        """Translates what is open as `<text> (de)`; gives the open texts."""
        self.round += 1
        jobs = os.path.join(self.tmp.name, 'round%d' % self.round)
        code, out = self.book('plan', '--jobs', jobs)
        self.assertEqual(code, 0, out)
        path = os.path.join(jobs, 'de', '01.json')
        with open(path, encoding='utf-8') as fh:
            rows = json.load(fh)['segments']
        with open(path.replace('.json', '.answer.json'), 'w', encoding='utf-8') as fh:
            json.dump([{'id': s['id'], 'text': s['text'] + ' (de)'} for s in rows], fh)
        code, out = self.book('apply', '--jobs', jobs, '--model', 'test')
        self.assertEqual(code, 0, out)
        return [s['text'] for s in rows]

    def read(self, name):
        with open(os.path.join(self.tmp.name, 'out', name), encoding='utf-8') as fh:
            return fh.read()

    def test_the_menu_and_the_included_text_are_translated(self):
        texts = self.answer()
        self.assertEqual(texts.count('Agents'), 1)  # the heading and the title in the menu are one segment
        self.assertEqual(self.book('build')[0], 0)
        code, out = self.book('check')
        self.assertEqual(code, 1, out)
        self.assertIn('the menu names made.md, which is not in the folder', out)
        self.assertNotIn('the menu names guide', out)
        self.assertEqual(self.read('de/SUMMARY.md'), '# Summary\n\n- [Draw a sketch (de)](guide/a.md)\n'
                                                     '- [Agents (de)](guide/mcp.md)\n- [Made (de)](made.md)\n')
        page = self.read('de/guide/mcp.md')
        self.assertIn('# Agents (de)\n\nStart the server. (de)\n', page)
        self.assertNotIn('#include', page)
        self.assertNotIn('SUMMARY', self.read('index.md'))

    def test_supplied_generated_chapter_passes_and_missing_is_in_report(self):
        self.answer()
        self.assertEqual(self.book('build')[0], 0)
        report = os.path.join(self.tmp.name, 'report.json')
        code, out = self.book('check', '--report', report)
        self.assertEqual(code, 1, out)
        with open(report, encoding='utf-8') as fh:
            errors = json.load(fh)['languages']['de']['page_errors']
        self.assertTrue(any('the menu names made.md' in e for e in errors))
        with open(os.path.join(self.tmp.name, 'out', 'de', 'made.md'), 'w', encoding='utf-8') as fh:
            fh.write('# Made\n')
        code, out = self.book('check')
        self.assertEqual(code, 0, out)

    def test_a_generated_chapter_is_left_out_of_the_menu_check(self):
        # CamCraftLabs#1585: SolidCraft generates reference/commands.md at build time and gitignores it. The menu
        # names it and the translated book leaves it out, so check does not ask for the page.
        self.write('book/src/SUMMARY.md',
                   '# Summary\n\n- [Draw a sketch](guide/a.md)\n'
                   '- [Command reference](reference/commands.md)\n- [Made](made.md)\n')
        self.commit()
        self.answer()
        self.assertEqual(self.book('build')[0], 0)
        code, out = self.book('check')
        self.assertEqual(code, 1, out)
        self.assertIn('the menu names made.md, which is not in the folder', out)
        self.assertNotIn('reference/commands', out)

    def test_a_generated_page_that_becomes_a_source_page_is_refused(self):
        # CamCraftLabs#1585: if the book ships the generated page as a source page any more, the list is stale.
        self.write('book/src/SUMMARY.md',
                   '# Summary\n\n- [Draw a sketch](guide/a.md)\n'
                   '- [Command reference](reference/commands.md)\n')
        self.write('book/src/reference/commands.md', '# Command reference\n\nEvery command.\n')
        self.commit()
        self.answer()
        self.assertEqual(self.book('build')[0], 0)
        code, out = self.run_tool('check', '--page', 'reference/commands.md')
        self.assertEqual(code, 1, out)
        self.assertIn('the list is stale', out)

    def test_a_change_in_the_included_file_opens_its_segment(self):
        self.answer()
        self.assertEqual(self.book('build')[0], 0)
        self.write('docs/mcp.md', '# Agents\n\nStop the server.\n')
        self.commit()
        self.assertEqual(self.book('check')[0], 1)
        self.assertEqual(self.answer(), ['Stop the server.'])

    def test_a_lost_include_names_the_page(self):
        self.write('book/src/guide/mcp.md', '{{#include ../../../docs/gone.md}}\n')
        self.commit()
        code, out = self.book('status')
        self.assertEqual(code, 2)
        self.assertRegex(out, r'error: book/src/guide/mcp\.md: .*docs/gone\.md')

    def test_a_malformed_include_stops_the_cli(self):
        self.write('book/src/guide/mcp.md', '{{#include ../../../docs/mcp.md:part}}\n')
        self.write('docs/mcp.md', '<!-- ANCHOR_END: part -->\n')
        self.commit()
        code, out = self.book('status')
        self.assertEqual(code, 2, out)
        self.assertRegex(out, r'error: book/src/guide/mcp\.md: .*part.*unmatched end')

    def test_the_suffix_layout_is_refused(self):
        code, out = self.book('build', '--layout', 'suffix')
        self.assertEqual(code, 2)
        self.assertIn('--layout folder', out)


def load_tests(loader, _tests, _pattern):
    """Only the tests of this file, not those of `SolidCraftRun` again."""
    return unittest.TestSuite(c(n) for c in (Includes, Menu, Cells, Book) for n in vars(c) if n.startswith('test_'))


if __name__ == '__main__':
    unittest.main()
