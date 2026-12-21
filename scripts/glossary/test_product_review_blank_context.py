# Provenance: checks Labs' product worksheets retain required English context (#756).
import contextlib
import csv
import io
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import product_review as review  # noqa: E402


class BlankContextTests(unittest.TestCase):
    def test_blank_context_refuses_even_a_row_outside_the_selected_batch(self):
        fields = ['rank', 'term', 'meaning', 'domain', 'projects', 'risk', 'confused_with']
        first = ['399', 'mold', 'hollow forming tool', 'molding', 'moldability', 'high', 'cast']
        second = ['400', 'chill', 'local cooling insert', 'casting', 'moldability', 'medium', '']
        for field in fields[:6]:
            for blank in ('', '   '):
                with self.subTest(field=field, blank=blank), tempfile.TemporaryDirectory() as folder:
                    glossary = Path(folder) / 'glossary'
                    glossary.mkdir()
                    (glossary / 'de.tsv').write_text('rank\tterm\tmeaning\n', encoding='utf-8')
                    source = glossary / 'terms-products.tsv'
                    changed = second.copy()
                    changed[fields.index(field)] = blank
                    with source.open('w', encoding='utf-8', newline='') as stream:
                        writer = csv.writer(stream, delimiter='\t')
                        writer.writerows([fields, first, changed])
                    before = source.read_bytes()
                    output = Path(folder) / 'review.tsv'
                    args = ['--glossary', str(glossary), '--lang', 'de', '--out', str(output),
                            '--domain', 'molding', '--high-risk']
                    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as err:
                        self.assertEqual(review.main(args), 1)
                    self.assertFalse(output.exists())
                    self.assertEqual(source.read_bytes(), before)
                    self.assertIn('terms-products.tsv: product row 2 has blank context: ' + field,
                                  err.getvalue())

    def refusal(self, rows, *extra):
        """The error text of an export that must fail and write nothing."""
        fields = ['rank', 'term', 'meaning', 'domain', 'projects', 'risk', 'confused_with']
        with tempfile.TemporaryDirectory() as folder:
            glossary = Path(folder) / 'glossary'
            glossary.mkdir()
            (glossary / 'de.tsv').write_text('rank\tterm\tmeaning\n', encoding='utf-8')
            text = '\n'.join('\t'.join(row) for row in [fields, *rows]) + '\n'
            (glossary / 'terms-products.tsv').write_text(text, encoding='utf-8')
            output = Path(folder) / 'review.tsv'
            args = ['--glossary', str(glossary), '--lang', 'de', '--out', str(output), *extra]
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as err:
                self.assertEqual(review.main(args), 1)
            self.assertFalse(output.exists())
            return err.getvalue()

    def test_a_row_of_tabs_alone_is_refused(self):
        first = ['399', 'mold', 'hollow forming tool', 'molding', 'moldability', 'high', 'cast']
        self.assertIn('product row 2 has blank context: rank, term, meaning, domain, projects, risk',
                      self.refusal([first, [''] * 7]))

    def test_a_blank_domain_is_named_before_an_unknown_domain(self):
        first = ['399', 'mold', 'hollow forming tool', 'molding', 'moldability', 'high', 'cast']
        second = ['400', 'chill', 'local cooling insert', '', 'moldability', 'medium', '']
        error = self.refusal([first, second], '--domain', 'casting')
        self.assertIn('product row 2 has blank context: domain', error)
        self.assertNotIn('unknown product domain', error)


if __name__ == '__main__':
    unittest.main()
