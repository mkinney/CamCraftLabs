# Provenance: tests of the docs translation pipeline on pages of our own; our own code (CamCraftLabs#768).
# python3 -I -m unittest discover -s scripts/docs-i18n -p 'test_*.py'
import contextlib
import io
import json
import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import docs_i18n  # noqa: E402
import keep  # noqa: E402
import mdpage  # noqa: E402
import render  # noqa: E402
import shopterms  # noqa: E402

PAGE = '''+++
title = "The \\"first\\" cut"
weight = 3
aliases = ["guide/cut/"]
+++

Set the stock
to `G54` and cut 5 mm deep. See [Tools](@/guide/tools.md#holders).

## Cut order

1. Rough the part at -2.5 mm.
   Then finish it.
2. Post:

   ```gcode
   G1 Z-5 F100
   ```

> **Warning.** Check it.
>
> Again.

| Code | What it does |
|---|---|
| `G0 \\| G1` | Moves |
| 5 | |

    indented code

## Cut order
'''
TOOLS = '+++\ntitle = "Tools"\n+++\n\n## Holders\n'


def texts(page):
    return [(p.kind, p.text) for p in mdpage.parse(page) if p.text is not None]


class Split(unittest.TestCase):
    def test_the_pieces_are_the_page(self):
        for page in (PAGE, '', 'a', 'a\r\nb\r\n', '- a\n- b\n\n  c\n', '> a\nb\n', 'Title\n===\n\ntext\n***\n'):
            self.assertEqual(''.join(p.raw for p in mdpage.parse(page)), page)

    def test_segments(self):
        self.assertEqual(texts(PAGE), [
            ('meta', 'The "first" cut'),
            ('paragraph', 'Set the stock to `G54` and cut 5 mm deep. See [Tools](@/guide/tools.md#holders).'),
            ('heading', 'Cut order'),
            ('item', 'Rough the part at -2.5 mm. Then finish it.'), ('item', 'Post:'),
            ('paragraph', '**Warning.** Check it.'), ('paragraph', 'Again.'),
            ('cell', 'Code'), ('cell', 'What it does'), ('cell', '`G0 \\| G1`'), ('cell', 'Moves'), ('cell', '5'),
            ('heading', 'Cut order')])

    def test_a_new_line_wrap_keeps_the_hash(self):
        one, two = mdpage.parse('one two\nthree\n')[0], mdpage.parse('one\ntwo three\n')[0]
        self.assertEqual(one.hash, two.hash)

    def test_a_number_at_a_line_start_is_not_a_list(self):
        self.assertEqual(texts('The limit is\n12. Then stop.\n'), [('paragraph', 'The limit is 12. Then stop.')])

    def test_what_it_cannot_split_is_refused(self):
        for page in ('```\nno end\n', '---\ntitle: x\n---\n', '+++\ntitle = """\nx"""\n+++\n', '+++\ntitle = "x"\n',
                     'Depth\n|---|\n| 5 mm |\n', 'a | b\n- | -\nc | d\n', '> <div>\n> text\n', '- > a quote\n', 'Two\nlines\n---\n',
                     '<pre>\na\n\nb\n</pre>\n', 'Text\n<PRE>a\n'):
            with self.assertRaises(ValueError, msg=page):
                mdpage.parse(page)


class NoBlankLine(unittest.TestCase):
    """Blocks directly after a line of text. `verify` reads both pages with this parser, so the pieces are written out here."""

    def pieces(self, page, *want):
        self.assertEqual([(p.kind, p.lead, p.text) if p.text is not None else p.raw for p in mdpage.parse(page)], list(want))

    def test_the_next_step_after_an_indented_paragraph(self):
        self.pieces('3. Build\n\n   The build takes\n   a while.\n4. Find an issue\n5. Ask the agent\n',
                    ('item', '3. ', 'Build'), '\n', ('paragraph', '   ', 'The build takes a while.'),
                    ('item', '4. ', 'Find an issue'), ('item', '5. ', 'Ask the agent'))
        self.pieces('> Quoted.\n4. Next\n', ('paragraph', '> ', 'Quoted.'), ('item', '4. ', 'Next'))
        self.pieces('1. One\n2.\n3. Three\n', ('item', '1. ', 'One'), '2.\n', ('item', '3. ', 'Three'))

    def test_a_number_inside_the_open_item_is_still_text(self):
        self.pieces('1. One\n\n   The limit is\n   12. Then stop.\n',
                    ('item', '1. ', 'One'), '\n', ('paragraph', '   ', 'The limit is 12. Then stop.'))

    def test_a_table(self):
        for before, text, first, other in (('Feeds:\n', ('paragraph', '', 'Feeds:'), '', ''),
                                           ('- Feeds:\n', ('item', '- ', 'Feeds:'), '', ''),
                                           ('1. Feeds:\n', ('item', '1. ', 'Feeds:'), '    ', '    '),
                                           ('> Feeds:\n', ('paragraph', '> ', 'Feeds:'), '> ', '> '),
                                           ('Feeds:\n', ('paragraph', '', 'Feeds:'), '- ', '  ')):
            with self.subTest(before + first):
                self.pieces(before + first + '| Tool | Depth |\n' + other + '|---|---|\n' + other + '| End mill | 5 mm |\n',
                            text, *self.row(first, 'Tool', 'Depth'), other + '|---|---|\n', *self.row(other, 'End mill', '5 mm'))

    def row(self, lead, one, two):
        return [lead + '|', ('cell', ' ', one), ('cell', ' ', two), '\n']

    def test_a_comment_or_block_html(self):
        self.pieces('- One\n<!-- examples:end -->\nText\n<!-- end -->\n',
                    ('item', '- ', 'One'), '<!-- examples:end -->\n', ('paragraph', '', 'Text'), '<!-- end -->\n')
        self.pieces('Text\n</details>\n', ('paragraph', '', 'Text'), '</details>\n')
        self.pieces('Press\n<kbd>Esc</kbd> now\n', ('paragraph', '', 'Press <kbd>Esc</kbd> now'))
        self.pieces('> a\n> > b\n', ('paragraph', '> ', 'a'), ('paragraph', '> > ', 'b'))

    def test_a_line_that_starts_with_a_tag(self):
        for line in ('<kbd>Esc</kbd> closes the panel.', '<b class="x">Stop</b>', '<https://a.b> is the site.'):
            self.pieces(line + '\n', ('paragraph', '', line))
        for block in ('<kbd>\nEsc\n', '<img src="a.png" alt="A part">\n', '</span>\n', '<pre>a b\nc</pre>\n', '<details><summary>More</summary>\n'):
            self.pieces(block + '\nText\n', block, '\n', ('paragraph', '', 'Text'))

    def test_an_underlined_heading(self):
        self.pieces('Work origin\n===\nText\n', ('heading', '', 'Work origin'), '===\n', ('paragraph', '', 'Text'))
        self.pieces('> One\n> ---\n', ('heading', '> ', 'One'), '> ---\n')
        self.pieces('- One\n  --\n- Two\n---\n', ('heading', '- ', 'One'), '  --\n',
                    ('item', '- ', 'Two'), '---\n')  # the last line is left of the item: a rule
        self.pieces('> One\n---\n', ('paragraph', '> ', 'One'), '---\n')
        self.pieces('- One\n-\n- Two\n', ('item', '- ', 'One'), '-\n', ('item', '- ', 'Two'))
        self.assertEqual(mdpage.parse('One {#own}\n===\n')[0].anchor, 'own')


class Keep(unittest.TestCase):
    def wrong(self, source, text, kind='paragraph'):
        return keep.problems(source, text, kind)

    def test_word_order_and_unit_spacing_may_change(self):
        self.assertEqual(self.wrong('Cut 5 mm deep with `G1` at 1200 RPM.', 'Mit `G1` bei 1200 RPM 5\u00a0mm tief schneiden.'), [])
        self.assertEqual(self.wrong('a 3-axis mill, the 2nd time', '3 轴铣床，第 2 次'), [])
        self.assertEqual(self.wrong('pre-1.0 software', 'Prä-1.0-Software'), [])

    def test_a_changed_number_code_or_link_is_found(self):
        source = 'Cut to -5 mm with `G1`, see [T](@/t.md) and post.nc.'
        self.assertEqual(self.wrong(source, 'Mit `G1` auf -5 mm, siehe [T](@/t.md) und post.nc.'), [])
        for text in ('Mit `G1` auf 5 mm, siehe [T](@/t.md) und post.nc.',
                     'Mit `G1` auf -5 in, siehe [T](@/t.md) und post.nc.',
                     'Mit `G1` auf -5,0 mm, siehe [T](@/t.md) und post.nc.',
                     'Mit `G2` auf -5 mm, siehe [T](@/t.md) und post.nc.',
                     'Mit `G1` auf -5 mm, siehe [T](@/u.md) und post.nc.',
                     'Mit `G1` auf -5 mm, siehe T und post.nc.',
                     'Mit `G1` auf -5 mm, siehe [T](@/t.md) und Datei.nc.'):
            self.assertTrue(self.wrong(source, text), text)

    def test_a_text_that_breaks_the_page_is_found(self):
        for kind, text in (('cell', 'a | b'), ('paragraph', '- eins'), ('paragraph', 'a\nb'), ('paragraph', ' '),
                           ('paragraph', '**eins'), ('paragraph', '这是**通道（名称）**的')):
            self.assertTrue(self.wrong('a word', text, kind), text)
        self.assertEqual(self.wrong('**Pass** is', '这是**通道**的'), [])

    def test_english_left_in_place_is_found(self):
        self.assertTrue(self.wrong('Check it before the first cut.', 'Check it before the first cut.'))
        self.assertEqual(self.wrong('CamCraft', 'CamCraft'), [])

    def test_a_cell_without_words_needs_no_translation(self):
        for text in ('`G0`', '5', 'X', '0.5 mm', '--gpu', '-'):
            self.assertFalse(keep.needs_translation(text), text)
        for text in ('none', '无', 'G54 is set'):
            self.assertTrue(keep.needs_translation(text), text)


class Terms(unittest.TestCase):
    def setUp(self):
        self.g = shopterms.Glossary.__new__(shopterms.Glossary)
        found = {'stock': ['Rohteil'], 'finish': ['Schlichten'], 'finishing': ['Schlichtbearbeitung'], 'WCS': ['Koordinatensystem'],
                 'tab': ['Steg']}
        self.g.words = found
        self.g.patterns = [(t, shopterms.camcraft_terms.term_regex(t)) for t in sorted(found, key=len, reverse=True)]

    def test_the_glossary_word_is_needed(self):
        self.assertEqual(self.g.violations('Set the stock.', 'Das Lager setzen.'), ['stock: the glossary has Rohteil'])
        self.assertEqual(self.g.violations('Set the stock.', 'Den Rohteilquader setzen.'), [])
        self.assertEqual(self.g.violations('a finishing pass', 'ein letzter Durchgang'), ['finishing: the glossary has Schlichtbearbeitung'])
        self.assertEqual(self.g.violations('a finishing pass', 'ein Schlichtdurchgang'), [])  # the word of "finish"

    def test_what_is_not_a_violation(self):
        self.assertEqual(self.g.violations('the Passes tab', 'die Registerkarte', {'tab': 'a tab of the window'}), [])
        self.assertEqual(self.g.violations('Run `stock`.', '`stock` starten.'), [])
        self.assertEqual(self.g.violations('the WCS', 'das WCS'), [])
        self.assertEqual(self.g.violations('Click **Set stock**.', 'Klicken Sie auf **Set stock**.'), [])

    def test_a_native_review_settles_the_term(self):
        def row(word, confidence, origin):
            return {'native_term': word, 'confidence': confidence, 'origin': origin}
        books = row('montaj; prindere (veche)', 'high', 'books')
        self.assertEqual(shopterms.accepted([books, row('reglare', 'low', 'books')]), ['montaj', 'prindere'])
        self.assertEqual(shopterms.accepted([row('amplasare', 'reviewer-term', 'native-review'), books]), ['amplasare'])
        self.assertEqual(shopterms.accepted([row('', 'unsure', 'native-review'), books]), [])


class Anchors(unittest.TestCase):
    def test_slugs(self):
        self.assertEqual(render.zola_slug('Check `G54`: the part\'s [zero](x.md) (2D)'), 'check-g54-the-part-s-zero-2d')
        self.assertEqual(render.github_slug("QN2: the part's `offset`"), 'qn2-the-parts-offset')
        self.assertEqual(list(render.anchors(mdpage.parse(PAGE), render.zola_slug).values()), ['cut-order', 'cut-order-1'])


class Pipeline(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = tmp.name
        self.page('cut.md', PAGE)
        self.page('tools.md', TOOLS)

    def page(self, name, text, folder='site/content/guide'):
        path = os.path.join(self.root, 'docs', *folder.split('/'), name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, 'w', encoding='utf-8') as fh:
            fh.write(text)

    def run_cmd(self, cmd, *more):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = docs_i18n.main([cmd, '--docs', os.path.join(self.root, 'docs'), '--lang', 'de',
                                   '--memory', os.path.join(self.root, 'memory'), *more])
        return code, out.getvalue()

    def todo(self, *more):
        path = os.path.join(self.root, 'todo.jsonl')
        self.assertEqual(self.run_cmd('export', '--out', path, *more)[0], 0)
        with open(path, encoding='utf-8') as fh:
            return [json.loads(line) for line in fh]

    def give(self, rows, change=lambda row: None, *more):
        path = os.path.join(self.root, 'done.jsonl')
        with open(path, 'w', encoding='utf-8') as fh:
            for row in rows:
                row['text'] = row['source'].replace('e', 'é')
                for kind, value, _, _ in keep.parts(row['source']):
                    if kind in ('link', 'code'):
                        row['text'] = row['text'].replace(value.replace('e', 'é'), value)
                row['other_sense'] = {g['term']: 'a test' for g in row['glossary']}
                change(row)
                fh.write(json.dumps(row) + '\n')
        return self.run_cmd('import', '--model', 'test', '--date', '2026-12-19', *more, path)

    def render(self, *more):
        out = os.path.join(self.root, 'out')
        result = self.run_cmd('render', '--out', out, *more)
        path = os.path.join(out, 'site', 'content', 'guide', 'cut.de.md')
        if not os.path.exists(path):
            return result, None
        with open(path, encoding='utf-8') as fh:
            return result, fh.read()

    def test_from_english_to_the_page(self):
        rows = self.todo()
        self.assertEqual(len(rows), 12)  # 11 in the page ("Cut order" once), 1 in tools.md with "Tools" and "Holders"
        self.assertEqual(self.give(rows)[0], 0)
        self.assertEqual(self.todo(), [])
        self.assertEqual(self.run_cmd('check')[0], 0)
        (code, _), page = self.render()
        self.assertEqual(code, 0)
        self.assertIn('title = "Thé \\"first\\" cut"\nweight = 3\n\n[extra]\nmachine_translated = true\ntranslation_reviewed = false\n+++', page)
        self.assertNotIn('aliases', page)
        self.assertIn('[Tools](@/guide/tools.de.md#holders)', page)
        self.assertIn('## Cut ordér {#cut-order}\n', page)
        self.assertIn('## Cut ordér {#cut-order-1}\n', page)
        self.assertIn('   ```gcode\n   G1 Z-5 F100\n   ```\n', page)
        self.assertIn('| `G0 \\| G1` | Movés |\n| 5 | |\n', page)
        self.assertIn('    indented code\n', page)

    def test_a_link_from_another_page_finds_a_translated_heading(self):
        guide = 'docs/user-guide'
        self.page('start.md', 'See [the origin](origin.md#work-origin-1).\n', guide)
        self.page('origin.md', '# The zero\n\n## Work origin\n\n> Some text.\n> ## Work origin\n', guide)  # no link of its own
        self.assertEqual(self.give(self.todo())[0], 0)
        self.assertEqual(self.render()[0][0], 0)
        pages = {}
        for name in ('start', 'origin'):
            with open(os.path.join(self.root, 'out', *guide.split('/'), name + '.de.md'), encoding='utf-8') as fh:
                pages[name] = fh.read()
        self.assertIn('](origin.de.md#work-origin-1)', pages['start'])
        self.assertTrue(pages['origin'].endswith(
            '# <a id="the-zero"></a>Thé zéro\n\n## <a id="work-origin"></a>Work origin\n\n'
            '> Somé téxt.\n> ## <a id="work-origin-1"></a>Work origin\n'), pages['origin'])

    def test_a_link_finds_an_underlined_heading(self):
        text = 'Work origin\n===========\n\nSee [it](#work-origin).\n\n## Work origin\n\n> Work origin\n> ---\n'
        self.page('zero.md', text, 'docs/user-guide')
        self.page('zero.md', '+++\ntitle = "Zero"\n+++\n' + text)
        self.assertEqual(self.give(self.todo())[0], 0)
        self.assertEqual(self.render()[0][0], 0)
        for folder, one, two, three in (
                ('docs/user-guide', 'Work origin<a id="work-origin"></a>', '<a id="work-origin-1"></a>Work origin',
                 'Work origin<a id="work-origin-2"></a>'),
                ('site/content/guide', 'Work origin {#work-origin}', 'Work origin {#work-origin-1}',
                 'Work origin {#work-origin-2}')):
            with open(os.path.join(self.root, 'out', *folder.split('/'), 'zero.de.md'), encoding='utf-8') as fh:
                self.assertTrue(fh.read().endswith(
                    '%s\n===========\n\nSéé [it](#work-origin).\n\n## %s\n\n> %s\n> ---\n' % (one, two, three)), folder)

    def test_a_changed_sign_at_an_axis_is_refused_at_import(self):
        self.page('cut.md', '# Move\n\nMove to X-5 mm.\n')
        for wrong in ('X+5', 'Y-5'):
            code, out = self.give(self.todo(), lambda row: row.update(text=row['text'].replace('X-5', wrong)))
            self.assertEqual(code, 1)
            self.assertIn('number X-5mm is missing', out)
        for source, wrong in (('Rotate A - 5 degrees.', 'Drehe A + 5 degrees.'), ('Move to - 5 mm.', 'Gehe zu + 5 mm.'),
                              ('| Retract | stock top + 10 |\n|---|---|', 'Rohteiloberkante - 10'),
                              ('| R plane | model top + 2 mm |\n|---|---|', 'Modelloberkante - 2 mm')):
            self.page('cut.md', source + '\n')
            code, out = self.give(self.todo(), lambda row: row.update(text=wrong) if re.search(r'\d', row['source']) else None)
            self.assertEqual(code, 1, source)
            self.assertIn('is missing', out)
        self.assertFalse(os.path.exists(os.path.join(self.root, 'memory')))

    def test_no_english_stays_without_a_word_about_it(self):
        self.page('cut.md', '# Help\n\n<kbd>Esc</kbd> closes the panel.\n')
        rows = self.todo()
        self.assertIn('<kbd>Esc</kbd> closes the panel.', [r['source'] for r in rows])
        self.assertEqual(self.give([r for r in rows if r['source'] == 'Help'], lambda row: None, '--reviewed')[0], 0)
        self.assertIsNone(self.render()[1])  # the paragraph is missing, so the page is not whole
        (_, out), page = self.render('--partial')
        self.assertIn('1 segments in English', out)
        self.assertIn('reviewed: no', page)
        self.page('cut.md', '# Help\n\n<div>\nMore help\n</div>\n\n<div></div>\n')
        self.assertIn('1 HTML blocks with words stay in English', self.render()[0][1])

    def test_one_bad_segment_writes_nothing(self):
        def spoil(row):
            row['text'] = row['text'].replace('-2.5', '2.5')
        code, out = self.give(self.todo(), spoil)
        self.assertEqual(code, 1)
        self.assertIn('number -2.5mm is missing', out)
        self.assertFalse(os.path.exists(os.path.join(self.root, 'memory')))

    def test_a_changed_paragraph_is_the_only_work_left(self):
        self.assertEqual(self.give(self.todo())[0], 0)
        self.page('cut.md', PAGE.replace('cut 5 mm deep', 'cut 6 mm deep'))
        rows = self.todo()
        self.assertEqual([r['source'][:31] for r in rows], ['Set the stock to `G54` and cut '])
        self.assertIn('5 mm', rows[0]['before']['source'])
        self.assertIsNone(self.render()[1])  # a page is written only when it is whole
        (_, out), page = self.render('--partial')
        self.assertIn('1 segments in English', out)
        self.assertIn('cut 6 mm deep', page)

    def test_a_review_is_recorded_per_segment(self):
        self.assertEqual(self.give(self.todo())[0], 0)
        rows = self.todo('--unreviewed', '--page', 'site/content/guide/cut.md')
        self.assertEqual(self.give(rows, lambda row: None, '--reviewed')[0], 0)
        self.assertEqual(self.todo('--unreviewed', '--page', 'site/content/guide/cut.md'), [])
        self.assertIn('translation_reviewed = true', self.render()[1])

    def test_a_wrong_page_or_language_is_an_error(self):
        self.assertEqual(self.run_cmd('status', '--page', 'nothing.md')[0], 2)
        with contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(docs_i18n.main(['status', '--docs', self.root, '--lang', 'xx']), 2)
        self.assertIn('no language xx', err.getvalue())


class Committed(unittest.TestCase):
    """The memory in the repository, without a CamCraft checkout. `check` also reads the pages and the glossary."""

    def test_every_entry_can_stand_for_its_english(self):
        root = os.path.join(docs_i18n.DATA, 'docs-i18n')
        count = 0
        for lang in sorted(os.listdir(root)):
            for page, entries in docs_i18n.Memory(root, lang).pages.items():
                for h, e in entries.items():
                    piece = mdpage.Piece('paragraph', '', e['source'])
                    self.assertEqual(piece.hash, h, page)
                    self.assertEqual(keep.problems(e['source'], e['text'], 'paragraph'), [], '%s %s' % (page, h))
                    count += 1
        self.assertGreater(count, 0)


if __name__ == '__main__':
    unittest.main()
