# Provenance: exercises Labs' product reviewer exporter with synthetic risk metadata (#756).
import csv
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).with_name('product_review.py')


class ProductRisk(unittest.TestCase):
    def test_invalid_risk_is_refused_before_filters_and_retry_works(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'de.tsv').write_text('rank\tterm\tmeaning\n', encoding='utf-8')
            source = root / 'terms-products.tsv'
            out = root / 'review.tsv'

            def write(risk):
                source.write_text(
                    'rank\tterm\tmeaning\tdomain\tprojects\trisk\tconfused_with\n'
                    '1\tcore\tinner mold shape\tmolding\tmoldability\thigh\tcavity\n'
                    '2\triser\tfeeds a casting\tcasting\tmoldability\t' + risk + '\t\n',
                    encoding='utf-8')

            for risk in ('hgh', 'HIGH', 'high ', ' medium', 'unknown'):
                for filters in ([], ['--high-risk'], ['--domain', 'molding']):
                    with self.subTest(risk=risk, filters=filters):
                        out.unlink(missing_ok=True)
                        write(risk)
                        before = source.read_bytes()
                        args = [sys.executable, '-I', str(SCRIPT), '--glossary', str(root),
                                '--lang', 'de', '--out', str(out)]
                        result = subprocess.run(args + filters, capture_output=True, text=True)
                        self.assertEqual(result.returncode, 1, result.stderr)
                        self.assertIn('invalid product risk', result.stderr)
                        self.assertIn('riser', result.stderr)
                        self.assertIn(repr(risk), result.stderr)
                        self.assertNotIn('Traceback', result.stderr)
                        self.assertFalse(out.exists())
                        self.assertEqual(source.read_bytes(), before)
                        write('high')
                        result = subprocess.run(args, capture_output=True, text=True)
                        self.assertEqual(result.returncode, 0, result.stderr)
                        with out.open(encoding='utf-8', newline='') as stream:
                            rows = list(csv.DictReader(stream, delimiter='\t'))
                        self.assertEqual([r['term'] for r in rows], ['core', 'riser'])
                        self.assertTrue(all(not r['verdict'] for r in rows))
                        out.unlink()

    def test_all_supported_risks_preserve_selection(self):
        sys.path.insert(0, str(SCRIPT.parent))
        import product_review as review
        from unittest.mock import patch
        terms = [dict(rank=str(i), term=risk, meaning='meaning', domain='casting',
                      projects='moldability', risk=risk, confused_with='')
                 for i, risk in enumerate(('high', 'medium', 'low'), 1)]
        with patch.object(review.tb, 'tsv', return_value=terms), \
                patch.object(review.tb, 'language_rows', return_value=[]):
            self.assertEqual([r['risk'] for r in review.rows(review.tb.GLOSSARY, 'de')],
                             ['high', 'medium', 'low'])
            self.assertEqual([r['risk'] for r in review.rows(review.tb.GLOSSARY, 'de', True)],
                             ['high'])


if __name__ == '__main__':
    unittest.main()
