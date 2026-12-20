# Provenance: tests of the old text that a translator sees for a changed segment, and of the links between translated pages; our own text (CamCraftLabs#806).
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline  # noqa: E402  (its folder is on the path now; it adds the folder of the tool)
import checks  # noqa: E402
import links  # noqa: E402
from memory import Memory, key  # noqa: E402

LONG = ('Set the stock to `G54` with **File** and leave 0.4 mm on each side of the part, because the clamp moves a '
        'little when the tool goes round the corner and the wall is still thin; then look at [the zero](b.md#the-zero) '
        'and at `G55`, and run the program above the part before the first cut in real material.')
LONG_DE = ('Das Rohteil mit **File** auf `G54` setzen, 0.4 mm stehen lassen, dann [den Nullpunkt](b.md#the-zero) und '
           '`G55` ansehen.')
ZERO = '# Start\n\nText.\n\n## The zero\n\nMore text.\n'


class Tool(test_pipeline.Pipeline):
    def remember(self, rows, page='a', reviewed='no'):
        m = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
        for source, text, date in rows:
            m.put(page, source, text, 'test', date, [])
            m.records[key(source)]['reviewed'] = reviewed
        m.save([])

    def plan(self, *more):
        """English text with its tokens -> the segment of the job."""
        folder = os.path.join(self.tmp.name, 'jobs', str(len(os.listdir(self.tmp.name))), self.id())
        code, out = self.run_tool('plan', '--jobs', folder, *more)
        self.assertEqual(code, 0, out)
        with open(os.path.join(folder, 'de', '01.json'), encoding='utf-8') as fh:
            job = json.load(fh)
        self.assertTrue(any('`before`' in rule for rule in job['rules']))
        return {s['text']: s for s in job['segments']}

    def pages(self, **texts):
        for name, text in texts.items():
            self.put('docs/%s.md' % name, text)
        self.commit()

    def all_translated(self, *more):
        """Translates each open segment as `x` and its links, then builds."""
        self.assertEqual(self.run_tool('plan', *more)[0], 0)
        self.answer({})
        code, out = self.run_tool('apply', '--model', 'test', *more)
        self.assertEqual(code, 0, out)


class Before(Tool):
    def test_a_changed_segment_shows_the_old_text_with_the_tokens_of_the_new_one(self):
        self.remember([(LONG, LONG_DE, '2026-12-19')], reviewed='yes')
        self.pages(a='%s\n\nA new text.\n' % LONG.replace('0.4 mm', '0.5 mm').replace('`G55`', '`G56`'))
        todo = self.plan()
        changed = next(s for text, s in todo.items() if '0.5 mm' in text)
        self.assertEqual(changed['spans'], {'⟦1⟧': '`G54`', '⟦2⟧': '**File**', '⟦3⟧': '(b.md#the-zero)', '⟦4⟧': '`G56`'})
        # `G55` is gone from the English: it stays readable and has no token
        self.assertEqual(changed['before']['text'], 'Das Rohteil mit ⟦2⟧ auf ⟦1⟧ setzen, 0.4 mm stehen lassen, dann '
                                                    '[den Nullpunkt]⟦3⟧ und `G55` ansehen.')
        self.assertTrue(changed['before']['source'].startswith('Set the stock to ⟦1⟧ with ⟦2⟧ and leave 0.4 mm on'))
        self.assertEqual(changed['before']['reviewed'], 'yes')
        self.assertNotIn('before', todo['A new text.'])

    def test_a_text_that_a_page_still_has_is_not_an_old_text(self):
        self.remember([('Open the top part.', 'Das obere Teil.', '2026-12-19')])
        self.pages(a='Open the top part.\n\nOpen the low part.\n')
        self.assertNotIn('before', self.plan()['Open the low part.'])
        self.pages(a='Open the low part.\n')
        self.assertEqual(self.plan()['Open the low part.']['before']['text'], 'Das obere Teil.')

    def test_the_old_text_of_a_page_outside_the_run_is_not_shown(self):
        self.remember([('Open the top part.', 'Das obere Teil.', '2026-12-19')], page='b')
        self.pages(a='Open the low part.\n', b='Open the top part.\n')
        self.assertNotIn('before', self.plan('--page', 'a.md')['Open the low part.'])

    def test_the_same_page_comes_first_and_then_the_newest(self):
        self.remember([('Open the top part.', 'b', '2026-12-19')], page='b')
        self.remember([('Open the red part.', 'alt', '2026-12-01'), ('Open the old part.', 'neu', '2026-12-02')])
        self.pages(a='Open the low part.\n', b='Other.\n')
        self.assertEqual(self.plan()['Open the low part.']['before']['text'], 'neu')


class Links(Tool):
    def errors(self, layout, *more):
        self.assertEqual(self.run_tool('build', '--layout', layout, *more)[0], 0)
        return self.run_tool('check', '--layout', layout, *more)

    def test_a_lost_anchor_on_another_page_is_found_in_both_layouts(self):
        self.pages(a='# Place\n\nSee [it](b.md#the-zero "Zero"), [more][b] and [that](c/d.md).\n\n[b]: b.md#start\n',
                   b=ZERO, **{'c/d': 'Back to [the place](../a.md#place).\n'})
        self.all_translated()
        for layout, start, target in (('folder', 'de/a.md', 'de/b.md'), ('suffix', 'a.de.md', 'b.de.md')):
            code, out = self.errors(layout)
            self.assertEqual(code, 0, out)
            self.assertIn('de: 4 links lead to a translated page, 0 to a page with no translation', out)
            name = os.path.join(self.tmp.name, 'out', target)
            with open(name, encoding='utf-8') as fh:
                page = fh.read()
            for anchor in ('the-zero', 'start'):
                with open(name, 'w', encoding='utf-8') as fh:
                    fh.write(page.replace('"%s"' % anchor, '"other"').replace('{#%s}' % anchor, '{#other}'))
                code, out = self.run_tool('check', '--layout', layout)
                self.assertEqual(code, 1)
                self.assertIn('%s: no heading for the link to %s#%s' % (start, target, anchor), out)

    def test_a_dead_anchor_of_the_english_page_is_found(self):
        self.pages(a='See [it](b.md#nothing).\n', b=ZERO)
        self.all_translated()
        code, out = self.errors('folder')
        self.assertEqual(code, 1)
        self.assertIn('de/a.md: no heading for the link to de/b.md#nothing', out)

    def test_each_form_of_a_link_is_followed(self):
        for link in ('(<b c.md#nothing>)', '(<b%20c.md#nothing> "Title")', "(b%20c.md#nothing 'Title')", '( b%20c.md#nothing )'):
            for target, ok in ((link, False), (link.replace('nothing', 'the-zero'), True)):
                pages = {'a.md': 'See [it]%s.\n' % target, 'b c.md': ZERO}
                self.assertEqual(links.linked_ids(pages), {'the-zero' if ok else 'nothing'}, target)
                out = os.path.join(self.tmp.name, 'forms')
                os.makedirs(os.path.join(out, 'de'), exist_ok=True)
                for name, text in pages.items():
                    with open(os.path.join(out, 'de', name), 'w', encoding='utf-8') as fh:
                        fh.write(text)
                want = [] if ok else ['de/a.md: no heading for the link to de/b c.md#nothing']
                self.assertEqual(links.check(pages, out, 'de', 'folder', 'docs'), (want, int(ok), 0), target)

    def test_a_dead_anchor_in_angle_brackets_fails_the_check(self):
        self.pages(a='See [it](<b.md#nothing> "Title").\n', b=ZERO)
        self.all_translated()
        code, out = self.errors('folder')
        self.assertEqual(code, 1, out)
        self.assertIn('de/a.md: no heading for the link to de/b.md#nothing', out)

    def test_a_link_to_the_same_page_in_each_form(self):
        for link in ('(#no)', '(<#no>)', '(#no "T")'):
            self.assertEqual(checks.anchor_errors('# Yes\n\n[a]%s and `[b](#code)`\n' % link), ['no heading for the link #no'])
            self.assertEqual(checks.anchor_errors('# Yes\n\n[a]%s\n' % link.replace('no', 'yes')), [])

    def test_pages_of_two_runs_are_checked_together(self):
        self.pages(a='See [it](b.md#the-zero).\n', b=ZERO)
        self.all_translated()
        code, out = self.errors('folder', '--page', 'a.md')
        self.assertEqual(code, 0, out)  # b has no translation yet: counted, not an error
        self.assertIn('de: 0 links lead to a translated page, 1 to a page with no translation', out)
        self.errors('folder', '--page', 'b.md')  # built alone, so without the id that a needs
        self.assertIn('de/a.md: no heading for the link to de/b.md#the-zero', self.run_tool('check', '--page', 'a.md')[1])
        self.assertEqual(self.errors('folder')[0], 0)

    def test_which_links_name_a_page(self):
        for target, want in (('b.md', ('guide/b.md', '')), ('../b%20c.md#%C3%BCber', ('b c.md', 'über')),
                             ('@/guide/b.md#x', ('guide/b.md', 'x')), ('../../b.md', None), ('b.png', None), ('#x', None),
                             ('https://example.org/b.md', None), ('/b.md', None)):
            self.assertEqual(links.page_of('guide/a.md', target, 'site/content'), want, target)
        self.assertEqual(links.page_of('a.md', '@/guide/b.md', 'site/content/guide'), ('b.md', ''))

    def test_links_in_code_are_text(self):
        self.assertEqual(checks.targets('`[a](b.md)` <!-- [x](y.md) --> and [c](d.md)\n\n```\n[e](f.md)\n```\n\n> [g]: h.md\n'), ['d.md', 'h.md'])


def load_tests(loader, _tests, _pattern):
    """Only the tests of this file, not those of `Pipeline` again."""
    return unittest.TestSuite(c(n) for c in (Before, Links) for n in vars(c) if n.startswith('test_'))


if __name__ == '__main__':
    unittest.main()
