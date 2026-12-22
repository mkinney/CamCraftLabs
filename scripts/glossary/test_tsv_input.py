# Provenance: validates Labs glossary TSV parsing against our tabular file contract (#756).
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from camcraft_terms import tsv


class TsvInputTests(unittest.TestCase):
    def test_refuses_corrupt_rows_with_physical_line(self):
        for row in ('gate', 'gate\topening\textra'):
            with self.subTest(row=row), tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / 'terms.tsv'
                content = '# source\nterm\tmeaning\n\n' + row + '\n'
                path.write_text(content, encoding='utf-8')
                with self.assertRaisesRegex(ValueError, r'terms.tsv:4: expected 2 TSV cells'):
                    tsv(path)
                self.assertEqual(path.read_text(encoding='utf-8'), content)

    def test_refuses_missing_or_ambiguous_header(self):
        for content in ('', '# source\n', 'term\tterm\n', 'term\t\n', 'term\t \n'):
            with self.subTest(content=content), tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / 'terms.tsv'
                path.write_text(content, encoding='utf-8')
                with self.assertRaisesRegex(ValueError, 'terms.tsv:'):
                    tsv(path)

    def test_preserves_blank_cells_unicode_and_header_only(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / 'terms.tsv'
            path.write_text('# source\nterm\tmeaning\tnote\nentrée\topening\t\n', encoding='utf-8')
            self.assertEqual(tsv(path), [{'term': 'entrée', 'meaning': 'opening', 'note': ''}])
            path.write_text('term\tmeaning\n', encoding='utf-8')
            self.assertEqual(tsv(path), [])
            self.assertEqual(tsv(Path(folder) / 'optional.tsv'), [])

    def test_a_row_of_tabs_is_a_row_and_an_empty_line_is_not(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / 'terms.tsv'
            path.write_text('term\tmeaning\n\n  \ngate\topening\n\t\n', encoding='utf-8')
            self.assertEqual(tsv(path), [{'term': 'gate', 'meaning': 'opening'}, {'term': '', 'meaning': ''}])
            path.write_text('term\tmeaning\ngate\topening\n\t\t\n', encoding='utf-8')
            with self.assertRaisesRegex(ValueError, r'terms.tsv:3: expected 2 TSV cells, got 3'):
                tsv(path)

    def test_unicode_whitespace_separators_preserve_row_numbers(self):
        for separator in ('\u00a0', '\u2003', ' \u00a0\u2003 '):
            with self.subTest(separator=separator), tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / 'terms.tsv'
                content = 'term\tmeaning\n' + separator + '\ngate\topening\n'
                path.write_text(content, encoding='utf-8')
                self.assertEqual(tsv(path), [{'term': 'gate', 'meaning': 'opening'}])
                path.write_text(content + separator + '\t\n', encoding='utf-8')
                self.assertEqual(tsv(path)[1], {'term': separator, 'meaning': ''})
                path.write_text(content + 'broken\n', encoding='utf-8')
                with self.assertRaisesRegex(ValueError, r'terms.tsv:4: expected 2 TSV cells'):
                    tsv(path)


if __name__ == '__main__':
    unittest.main()
