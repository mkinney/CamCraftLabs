# Provenance: regression for replaying the owner's Romanian review policy, CamCraftLabs#593; our own test.
import csv
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
DATA = HERE.parent.parent / 'data' / 'glossary'


def read(path):
    with path.open(encoding='utf-8') as stream:
        return list(csv.DictReader((line for line in stream if not line.startswith('#')),
                                   delimiter='\t', quoting=csv.QUOTE_NONE))


class NativeReviewImport(unittest.TestCase):
    def test_reimport_keeps_owner_terms_and_review_evidence(self):
        original = read(DATA / 'ro-review.tsv')
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ('terms.tsv', 'ro.tsv'):
                shutil.copyfile(DATA / name, root / name)
            sheet = root / 'returned.tsv'
            with sheet.open('w', encoding='utf-8', newline='') as stream:
                writer = csv.DictWriter(stream, ['term', 'books', 'verdict', 'reviewer_term', 'note'], delimiter='\t')
                writer.writeheader()
                for row in original:
                    writer.writerow({key: row['shown_term'] if key == 'books' else row[key]
                                     for key in writer.fieldnames})
            for _ in range(2):
                subprocess.run([sys.executable, '-I', str(HERE / 'native_review_fill.py'),
                                str(sheet), 'ro', '2026-12-17', str(root)], check=True, capture_output=True)
                for name in ('ro.tsv', 'ro-review.tsv'):
                    self.assertEqual((root / name).read_bytes(), (DATA / name).read_bytes(), name)
                cells = {r['term']: r for r in read(root / 'ro.tsv')}
                ledger = {r['term']: r for r in read(root / 'ro-review.tsv')}
                for term, translation in [('setup', 'amplasare'), ('offset', 'compensa')]:
                    self.assertEqual(cells[term]['native_term'], translation)
                    self.assertEqual(cells[term]['confidence'], 'high')
                    self.assertEqual(cells[term]['source'], 'native review 2026-12-17')
                    self.assertEqual(ledger[term]['status'], 'reviewer-term')
                for row in original:
                    for key in ('shown_term', 'verdict', 'reviewer_term', 'note'):
                        self.assertEqual(ledger[row['term']][key], row[key])
                for term in ('post', 'chain', 'block', 'lead', 'work offset', 'pocket', 'boss'):
                    self.assertEqual(cells[term]['native_term'], term)
                    self.assertEqual(cells[term]['confidence'], 'keep-english')
                    self.assertEqual(ledger[term]['status'], 'keep-english')

    def test_conflicting_review_fails_before_writing(self):
        original = read(DATA / 'ro-review.tsv')
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ('terms.tsv', 'ro.tsv', 'ro-review.tsv'):
                shutil.copyfile(DATA / name, root / name)
            before = {name: (root / name).read_bytes() for name in ('ro.tsv', 'ro-review.tsv')}
            sheet = root / 'returned.tsv'
            with sheet.open('w', encoding='utf-8', newline='') as stream:
                writer = csv.DictWriter(stream, ['term', 'books', 'verdict', 'reviewer_term', 'note'], delimiter='\t')
                writer.writeheader()
                for row in original:
                    writer.writerow({'term': row['term'], 'books': row['shown_term'],
                                     'verdict': row['verdict'], 'note': row['note'],
                                     'reviewer_term': 'different' if row['term'] == 'offset' else row['reviewer_term']})
            result = subprocess.run([sys.executable, '-I', str(HERE / 'native_review_fill.py'),
                                     str(sheet), 'ro', '2026-12-17', str(root)], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('review conflicts with owner decision: offset', result.stderr)
            for name, content in before.items():
                self.assertEqual((root / name).read_bytes(), content)


if __name__ == '__main__':
    unittest.main()
