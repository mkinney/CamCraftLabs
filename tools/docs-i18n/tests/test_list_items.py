# Provenance: tests of where a list item ends the paragraph above it, after the public CommonMark rules (5.2, 5.3); our own text (CamCraftLabs#820).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import checks  # noqa: E402
import segment  # noqa: E402

STEPS = '1. One\n2. Two:\n\n   More on\n   step two.\n3. Three\n4. Four\n'


def texts(page):
    return [(s.kind, s.text) for s in segment.segments(page)]


class ListItems(unittest.TestCase):
    def test_a_step_after_a_second_paragraph_is_an_item(self):
        want = [('item', 'One'), ('item', 'Two:'), ('paragraph', 'More on step two.'), ('item', 'Three'), ('item', 'Four')]
        self.assertEqual(texts(STEPS), want)
        self.assertEqual(texts(''.join('> ' + line for line in STEPS.splitlines(True))), want)
        self.assertEqual(segment.render(segment.parse(STEPS), lambda s: s.text), STEPS.replace('on\n   step', 'on step'))

    def test_in_a_nested_list(self):
        inner = '- Top\n\n  1. One\n\n     More.\n  2. Two\n\n     More.\n- Next\n'
        self.assertEqual(texts(inner), [('item', 'Top'), ('item', 'One'), ('paragraph', 'More.'), ('item', 'Two'),
                                        ('paragraph', 'More.'), ('item', 'Next')])

    def test_a_number_that_wraps_belongs_to_the_text(self):
        for page, kind, text in (('In the year\n1986. A good one.\n', 'paragraph', 'In the year 1986. A good one.'),
                                 ('- In the year\n  1986. A good one.\n', 'item', 'In the year 1986. A good one.'),
                                 ('- x\n\n  In the year\n  1986. A good one.\n', 'paragraph', 'In the year 1986. A good one.')):
            self.assertEqual(texts(page)[-1], (kind, text), page)

    def test_a_one_or_a_dash_still_ends_a_paragraph(self):
        for mark in ('1.', '-'):
            self.assertEqual(texts('Do this:\n%s Go\n' % mark), [('paragraph', 'Do this:'), ('item', 'Go')])
            self.assertEqual(texts('- Do this:\n  %s Go\n' % mark), [('item', 'Do this:'), ('item', 'Go')])

    def test_a_list_that_opens_on_the_line_of_its_outer_item(self):
        for page in ('- 1. One\n  2. Two\n  3. Three\n', '- - 4. One\n    5. Two\n  - Three\n', '- 1.\n  2. Two\n',
                     '- 1.     code\n  2. Two\n', '-\t1. One\n\t2. Two\n', '> - 1. One\n>   2. Two\n'):
            self.assertEqual(segment.render(segment.parse(page), lambda s: s.text), page)
            self.assertEqual(len(texts(page)), page.count('\n'), page)
        self.assertEqual(texts('- 1. In the year\n     1986. A good one.\n'), [('item', '1. In the year 1986. A good one.')])
        self.assertEqual(texts('- 1. One\n\n     More.\n  2. Two\n'),
                         [('item', '1. One'), ('paragraph', 'More.'), ('item', 'Two')])

    def test_a_list_after_an_item_that_starts_with_a_heading_or_a_quote(self):
        for first in ('## Title', '> Words'):
            self.assertEqual(texts('- %s\n  2. Two\n' % first), [('item', first), ('item', 'Two')])

    def test_check_finds_a_page_that_joined_the_steps(self):
        joined = STEPS.replace('More on\n   step two.\n3. Three\n4. Four', 'More on step two. 3. Three 4. Four')
        self.assertTrue(any(e.startswith('structure') for e in checks.page_errors(STEPS, joined)))


if __name__ == '__main__':
    unittest.main()
