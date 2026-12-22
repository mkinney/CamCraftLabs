# Provenance: tests of segment.py, protect.py and checks.py with seeded faults; our own text (CamCraftLabs#768).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import protect  # noqa: E402
import segment  # noqa: E402

PAGE = '''# Cut a slot

A wrapped paragraph with `G1 X-10.165` and a
[link](other.md#target-part) to 0.245 mm (#6707).

## Target part

1. First step
   goes on here.
2. Second step:
   - an inner item

> Quoted text
> in two lines.

| Option | Value |
|---|---:|
| `--ui` | off \\| on |
| Rough | 0.245 |

```sh
cargo run  # not text
```

Last line.
'''


def unchanged(text):
    return segment.render(segment.parse(text), lambda s: s.text)


class Segments(unittest.TestCase):
    def test_kinds_and_texts(self):
        got = [(s.kind, s.text) for s in segment.segments(PAGE)]
        self.assertIn(('paragraph', 'A wrapped paragraph with `G1 X-10.165` and a [link](other.md#target-part) '
                                    'to 0.245 mm (#6707).'), got)
        self.assertIn(('item', 'First step goes on here.'), got)
        self.assertIn(('item', 'an inner item'), got)
        self.assertIn(('paragraph', 'Quoted text in two lines.'), got)
        self.assertIn(('cell', 'off \\| on'), got)
        self.assertNotIn('not text', ' '.join(t for _, t in got))

    def test_unwrapped_page_is_stable_and_passes(self):
        once = unchanged(PAGE)
        self.assertEqual(unchanged(once), once)
        self.assertEqual(checks.page_errors(PAGE, once), [])
        self.assertIn('\n> Quoted text in two lines.\n', once)

    def test_front_matter_gives_only_title_and_description(self):
        page = '+++\ntitle = "A \\"b\\""\nweight = 3\ndescription = "Text."\n+++\n\nBody.\n'
        self.assertEqual([s.text for s in segment.segments(page)], ['A \\"b\\"', 'Text.', 'Body.'])
        self.assertEqual(unchanged(page), page)

    def test_hard_break_stays(self):
        self.assertEqual(unchanged('one  \ntwo\nthree\n'), 'one  \ntwo three\n')

    def test_html_and_shortcode_lines_are_copied(self):
        page = '<div class="x">\n{{ <icon name="op-pocket" /> }}\n</div>\n'
        self.assertEqual(segment.segments(page), [])
        self.assertEqual(unchanged(page), page)

    def test_open_code_block_is_refused(self):
        with self.assertRaises(segment.SegmentError):
            segment.parse('```\nG1 X0\n')


class Protect(unittest.TestCase):
    UI = {'File': '文件', 'Model': '模型', 'Post': '后处理'}

    def test_hide_and_restore(self):
        text = 'Run `a b` with **File > Model**, **other** and [text](x.md "t") (#12), https://a.b/c.'
        hidden, spans = protect.hide(text, {k: k for k in self.UI})
        self.assertEqual(hidden, 'Run ⟦1⟧ with ⟦2⟧, **other** and [text]⟦3⟧ (⟦4⟧), ⟦5⟧.')
        self.assertEqual(protect.restore(hidden, spans), text)

    def test_app_label_becomes_the_label_of_the_language(self):
        hidden, spans = protect.hide('Click **File > Model**.', self.UI)
        self.assertEqual(protect.restore(hidden, spans), 'Click **文件 > 模型**.')

    def test_lost_and_doubled_tokens_are_refused(self):
        for bad in ('no token', '⟦1⟧ ⟦1⟧', '⟦1⟧ ⟦2⟧'):
            with self.assertRaises(ValueError):
                protect.restore(bad, ['`x`'])

    def test_code_only_text_has_no_words(self):
        self.assertFalse(protect.has_words(protect.hide('`--ui`, `-h` 12', {})[0]))
        self.assertTrue(protect.has_words('Print ⟦1⟧'))


class SegmentChecks(unittest.TestCase):
    def errors(self, source, target, kind='paragraph'):
        return checks.text_errors(source, target, kind)

    def test_good_translations_pass(self):
        self.assertEqual(self.errors('Leave 0.4 mm at X−30 Y0 of G92.', 'Bei G92 X−30 Y0 bleiben 0.4 mm.'), [])
        self.assertEqual(self.errors('A 2 mm hole, 50 %.', '2 mm 的孔，50 %。'), [])
        self.assertEqual(self.errors('a 2 mm hole', 'eine 2-mm-Bohrung'), [])

    def test_issue_number_next_to_chinese_text(self):
        self.assertEqual(self.errors('not yet (PR #802, #788)', '尚未支持（见PR #802、#788）'), [])
        self.assertEqual(self.errors('see #788', '见#788号'), [])

    def test_seeded_number_faults(self):
        for target in ('0,245 mm', '0.254 mm', '0.245 µm', '0.245', '0.245 mm und 3 mm'):
            self.assertTrue(self.errors('0.245 mm', target), target)
        self.assertTrue(self.errors('at X−30 Y0', 'bei X30 Y0'))
        self.assertTrue(self.errors('from -5 up', 'von 5 aufwärts'))

    def test_hyphen_is_no_sign(self):
        self.assertEqual(checks.numbers('0-5 and HS-70A'), checks.numbers('0–5 HS 70A'))

    def test_name_fault(self):
        self.assertTrue(self.errors('Use AGIE_QN2.', 'AGIE_QN3 verwenden.'))

    def test_markup_faults(self):
        self.assertTrue(self.errors('**Bold.** x', 'Fett. x'))
        self.assertTrue(self.errors('Text', '- Text'))
        self.assertTrue(self.errors('Text', 'a\nb'))
        self.assertTrue(self.errors('a', 'a | b', 'cell'))
        self.assertTrue(self.errors('a', 'say "b"', 'front'))
        self.assertTrue(self.errors('Text', ' '))


class KeptLabels(unittest.TestCase):
    def test_only_a_label_kept_word_for_word_is_dropped(self):
        got = checks.without_kept_labels('Press **Locate part** on the part.', '**Locate part** am Teil.')
        self.assertEqual([t.split() for t in got], [['Press', 'on', 'the', 'part.'], ['am', 'Teil.']])
        same = ('**Fixed part.** x', '**Festes Teil.** x')
        self.assertEqual(checks.without_kept_labels(*same), same)


class PageChecks(unittest.TestCase):
    """Each seeded fault in a built page is found without the memory."""

    def found(self, old, new):
        page = unchanged(PAGE)
        self.assertIn(old, page)
        return checks.page_errors(PAGE, page.replace(old, new, 1))

    def test_seeded_faults(self):
        for old, new, what in (
                ('cargo run', 'cargo  run', 'code blocks'), ('`G1 X-10.165`', '`G1 X10.165`', 'inline code'),
                ('other.md#target-part', 'andere.md#target-part', 'links'), ('#6707', '#6708', 'issue numbers'),
                ('to 0.245 mm', 'to 0.254 mm', 'numbers'), ('| Rough | 0.245 |', '| Rough 0.245 |', 'structure'),
                ('## Target', '### Target', 'structure'), ('2. Second step:\n', '', 'structure')):
            errors = self.found(old, new)
            self.assertTrue(any(e.startswith(what) for e in errors), (old, errors))

    def test_anchor(self):
        self.assertEqual(checks.anchor_errors('[a](#two-words)\n\n## Two words\n'), [])
        self.assertEqual(checks.anchor_errors('[a](#two-words)\n\n<a id="two-words"></a>\n\n## Zwei Wörter\n'), [])
        self.assertTrue(checks.anchor_errors('[a](#two-words)\n\n## Zwei Wörter\n'))


if __name__ == '__main__':
    unittest.main()
