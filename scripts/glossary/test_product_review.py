# Provenance: checks reviewer exports against Labs' product glossary and synthetic source rows (#756).
import contextlib
import csv
import io
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import product_review as review  # noqa: E402


class ProductReview(unittest.TestCase):
    def test_every_language_keeps_sense_and_unreviewed_provenance(self):
        for language in review.tb.languages(review.tb.GLOSSARY):
            rows = review.rows(review.tb.GLOSSARY, language)
            terms = review.tb.tsv(os.path.join(review.tb.GLOSSARY, 'terms-products.tsv'))
            self.assertEqual([r['term'] for r in rows], [r['term'] for r in terms])
            for row, term in zip(rows, terms):
                self.assertEqual(row['meaning'], term['meaning'])
                self.assertEqual(row['confused_with'], term['confused_with'])
                self.assertEqual(row['verdict'], '')
                self.assertEqual(row['reviewer_term'], '')
                if row['origin'] == 'agent':
                    self.assertIn(row['confidence'], ('agent', 'agent-doubt'))
                    self.assertTrue(row['source'].startswith('agent '))

    def test_source_metadata_cannot_prepopulate_reviewer_answers(self):
        fields = ('verdict', 'reviewer_term', 'reviewer_source', 'reviewer_note')
        terms = review.tb.tsv(os.path.join(review.tb.GLOSSARY, 'terms-products.tsv'))
        contaminated = dict(terms[0], **dict.fromkeys(fields, 'source metadata'))
        with patch.object(review.tb, 'tsv', return_value=[contaminated]), \
                patch.object(review.tb, 'language_rows', return_value=[]):
            row = review.rows(review.tb.GLOSSARY, 'de')[0]
        for field in fields:
            self.assertEqual(row[field], '', field)
        self.assertEqual(row['meaning'], terms[0]['meaning'])
        with tempfile.TemporaryDirectory() as folder, \
                contextlib.redirect_stdout(io.StringIO()), \
                patch.object(review.tb, 'tsv', return_value=[contaminated]), \
                patch.object(review.tb, 'language_rows', return_value=[]):
            path = Path(folder) / 'review.tsv'
            self.assertEqual(review.main(['--lang', 'de', '--out', str(path)]), 0)
            with path.open(encoding='utf-8', newline='') as stream:
                exported = list(csv.DictReader(stream, delimiter='\t'))
            self.assertEqual(exported, [row])

    def test_high_risk_filter(self):
        all_rows = review.rows(review.tb.GLOSSARY, 'de')
        self.assertEqual(review.rows(review.tb.GLOSSARY, 'de', True),
                         [r for r in all_rows if r['risk'] == 'high'])
        self.assertTrue(review.rows(review.tb.GLOSSARY, 'de', True))

    def test_domain_batches_preserve_order_and_combine_with_risk(self):
        all_rows = review.rows(review.tb.GLOSSARY, 'de')
        for domains in (['casting'], ['molding', 'casting'], ['casting', 'casting']):
            for high_risk in (False, True):
                selected = review.rows(review.tb.GLOSSARY, 'de', high_risk, domains)
                self.assertEqual(selected, [r for r in all_rows if r['domain'] in domains
                                           and (not high_risk or r['risk'] == 'high')])
                self.assertTrue(selected)

    def test_domain_cli_and_invalid_domain_create_no_output(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()) as err:
            path = Path(folder) / 'review.tsv'
            args = ['--lang', 'de', '--out', str(path)]
            self.assertEqual(review.main(args + ['--domain', 'castng']), 1)
            self.assertFalse(path.exists())
            self.assertIn('unknown product domain: castng', err.getvalue())
            self.assertEqual(review.main(args + ['--domain', 'casting', '--domain', 'molding', '--high-risk']), 0)
            with path.open(encoding='utf-8', newline='') as stream:
                records = list(csv.DictReader(stream, delimiter='\t'))
            self.assertEqual(records, review.rows(review.tb.GLOSSARY, 'de', True, ['casting', 'molding']))

    def test_sourced_candidate_wins_and_absent_candidate_is_blank(self):
        term = review.tb.tsv(os.path.join(review.tb.GLOSSARY, 'terms-products.tsv'))[0]['term']
        base = dict(term=term, native_term='draft', source='model', confidence='agent', origin='agent', note='')
        sourced = dict(base, native_term='checked', source='public source p. 2', confidence='high', origin='books')
        with patch.object(review.tb, 'language_rows', return_value=sorted([base, sourced], key=review.tb.order)):
            rows = review.rows(review.tb.GLOSSARY, 'de')
        self.assertEqual(rows[0]['candidate'], 'checked')
        self.assertEqual(rows[0]['source'], 'public source p. 2')
        self.assertEqual(rows[1]['candidate'], '')

    def test_cli_roundtrip_and_no_overwrite(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            path = Path(folder) / 'review.tsv'
            args = ['--lang', 'de', '--out', str(path)]
            self.assertEqual(review.main(args), 0)
            before = path.read_bytes()
            with path.open(encoding='utf-8', newline='') as stream:
                records = list(csv.DictReader(stream, delimiter='\t'))
            self.assertEqual(records, review.rows(review.tb.GLOSSARY, 'de'))
            self.assertEqual(review.main(args), 1)
            self.assertEqual(path.read_bytes(), before)

    def test_unknown_language_creates_nothing(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stderr(io.StringIO()):
            path = Path(folder) / 'review.tsv'
            with self.assertRaises(SystemExit):
                review.main(['--lang', '../unknown', '--out', str(path)])
            self.assertFalse(path.exists())

    def test_missing_or_empty_product_terms_are_refused(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stderr(io.StringIO()) as err:
            glossary = Path(folder) / 'glossary'
            glossary.mkdir()
            (glossary / 'de.tsv').write_text('rank\tterm\tmeaning\n', encoding='utf-8')
            path = Path(folder) / 'review.tsv'
            args = ['--glossary', str(glossary), '--lang', 'de', '--out', str(path)]
            self.assertEqual(review.main(args), 1)
            self.assertFalse(path.exists())
            (glossary / 'terms-products.tsv').write_text('# comment only\n', encoding='utf-8')
            self.assertEqual(review.main(args), 1)
            self.assertFalse(path.exists())
            (glossary / 'terms-products.tsv').write_text('rank\tterm\tmeaning\trisk\n', encoding='utf-8')
            self.assertEqual(review.main(args), 1)
            self.assertFalse(path.exists())
            self.assertIn('product terms', err.getvalue())

    def test_missing_sense_columns_create_no_worksheet(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stderr(io.StringIO()) as err:
            glossary = Path(folder) / 'glossary'
            glossary.mkdir()
            (glossary / 'de.tsv').write_text('rank\tterm\tmeaning\n', encoding='utf-8')
            fields = dict(rank='1', term='core', meaning='inner mold shape', domain='molding',
                          projects='moldability', risk='high', confused_with='cavity')
            for missing in fields:
                with self.subTest(missing=missing):
                    out = Path(folder) / (missing + '.tsv')
                    columns = [key for key in fields if key != missing]
                    text = '\t'.join(columns) + '\n'
                    text += '\t'.join(fields[key] for key in columns) + '\n'
                    (glossary / 'terms-products.tsv').write_text(text, encoding='utf-8')
                    self.assertEqual(review.main(['--glossary', str(glossary), '--lang', 'de',
                                                  '--out', str(out)]), 1)
                    self.assertFalse(out.exists())
                    self.assertIn(missing, err.getvalue())

    def test_missing_glossary_folder_is_a_clean_error(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stderr(io.StringIO()) as err:
            path = Path(folder) / 'review.tsv'
            args = ['--glossary', str(Path(folder) / 'nonexistent'), '--lang', 'de', '--out', str(path)]
            self.assertEqual(review.main(args), 1)
            self.assertFalse(path.exists())
            self.assertIn('cannot export product review', err.getvalue())

    def test_duplicate_term_is_refused_even_outside_selected_domain(self):
        with tempfile.TemporaryDirectory() as folder:
            glossary = Path(folder) / 'glossary'
            glossary.mkdir()
            (glossary / 'de.tsv').write_text('rank\tterm\tmeaning\n', encoding='utf-8')
            fields = review.COLUMNS[:7]
            source = glossary / 'terms-products.tsv'
            with source.open('w', encoding='utf-8', newline='') as stream:
                writer = csv.writer(stream, delimiter='\t')
                writer.writerow(fields)
                writer.writerow(['1', 'core', 'inner mold shape', 'molding',
                                 'moldability', 'high', 'cavity'])
                writer.writerow(['2', 'core', 'casting insert', 'casting',
                                 'moldability', 'high', 'cavity'])
            for index, filters in enumerate(([], ['--domain', 'molding'], ['--high-risk'])):
                with self.subTest(filters=filters), contextlib.redirect_stderr(io.StringIO()) as err:
                    out = Path(folder) / ('review-%d.tsv' % index)
                    self.assertEqual(review.main(['--glossary', str(glossary), '--lang', 'de',
                                                  '--out', str(out)] + filters), 1)
                    self.assertFalse(out.exists())
                    self.assertIn('duplicate product term', err.getvalue())
                    self.assertIn('core', err.getvalue())


if __name__ == '__main__':
    unittest.main()
