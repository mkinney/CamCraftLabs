# Provenance: synthetic returned-sheet and termbase integration checks for #756; our own code.
import contextlib
import csv
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import import_product_review as imp  # noqa: E402
import termbase as tb  # noqa: E402


class ProductReviewImport(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory()
        self.addCleanup(self.scratch.cleanup)
        self.root = Path(self.scratch.name)
        self.gdir = self.root / 'glossary'
        self.gdir.mkdir()
        canonical = tb.tsv(str(Path(tb.GLOSSARY) / 'terms-products.tsv'))[:3]
        self.original = []
        for term in canonical:
            row = dict.fromkeys(imp.COLUMNS, '')
            row.update(term, language='de', candidate='Entwurf ' + term['term'],
                       source='agent draft', confidence='agent', origin='agent',
                       candidate_note='not reviewed')
            self.original.append(row)
        self.write(self.gdir / 'terms-products.tsv', canonical, list(canonical[0]))
        source_rows = [dict(r, native_term=r['candidate'], note=r['candidate_note']) for r in self.original]
        self.write(self.gdir / 'de-products-agent.tsv', source_rows,
                   ['rank', 'term', 'meaning', 'language', 'native_term', 'source', 'confidence', 'note'])
        self.write(self.gdir / 'de.tsv', [],
                   ['rank', 'term', 'meaning', 'language', 'native_term', 'source', 'confidence', 'note'])
        self.saved = self.root / 'original.tsv'
        self.returned = self.root / 'returned.tsv'
        self.output = self.gdir / 'de-products-review.tsv'
        self.write(self.saved, self.original)
        self.edited = [dict(r) for r in self.original]
        self.edited[0].update(verdict='correct', reviewer_source='Public reference, p. 7',
                              reviewer_note='The molding sense, not machining.')
        self.edited[1].update(verdict='replace', reviewer_term='Neuer Begriff', reviewer_note='Use this term.')
        self.edited[2].update(verdict='unsure', reviewer_term='Maybe this', reviewer_note='Needs another reader.')
        self.write(self.returned, self.edited)

    def write(self, path, rows, columns=imp.COLUMNS, encoding='utf-8'):
        with path.open('w', encoding=encoding, newline='') as stream:
            writer = csv.DictWriter(stream, fieldnames=columns, delimiter='\t', extrasaction='ignore')
            writer.writeheader()
            writer.writerows(rows)

    def run_import(self, *extra):
        out, err = io.StringIO(), io.StringIO()
        argv = ['--original', str(self.saved), '--returned', str(self.returned),
                '--lang', 'de', '--date', '2026-12-20', '--glossary', str(self.gdir), *extra]
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = imp.main(argv)
        return code, out.getvalue(), err.getvalue()

    def test_preview_then_import_preserves_sources_and_doubts_and_orders_before_agent(self):
        before = {p: p.read_bytes() for p in (self.saved, self.returned, self.gdir / 'de-products-agent.tsv')}
        code, out, err = self.run_import()
        self.assertEqual((code, err), (0, ''))
        self.assertIn('no file written', out)
        self.assertFalse(self.output.exists())
        self.assertEqual(self.run_import('--out', str(self.output))[0], 0)
        records = tb.tsv(str(self.output))
        self.assertEqual([r['status'] for r in records], ['confirmed', 'reviewer-term', 'unsure'])
        for got, edited in zip(records, self.edited):
            self.assertEqual(got['shown_term'], edited['candidate'])
            self.assertEqual(got['shown_source'], edited['source'])
            self.assertEqual(got['note'], edited['reviewer_note'])
            self.assertEqual(got['reviewer_source'], edited['reviewer_source'])
            self.assertEqual(got['review_date'], '2026-12-20')
        rows = tb.language_rows(str(self.gdir), 'de')
        for edited in self.edited:
            same = [r for r in rows if r['term'] == edited['term']]
            self.assertEqual([r['origin'] for r in same], ['native-review', 'agent'])
        best = tb.best_rows(rows)
        self.assertEqual(best[0]['native_term'], self.edited[0]['candidate'])
        self.assertIn('2026-12-20; Public reference, p. 7', best[0]['source'])
        self.assertEqual(best[1]['native_term'], 'Neuer Begriff')
        self.assertEqual(best[2]['confidence'], 'unsure')
        for p, contents in before.items():
            self.assertEqual(p.read_bytes(), contents)
        capture = io.TextIOWrapper(io.BytesIO(), encoding='utf-8')
        self.addCleanup(capture.close)
        with contextlib.redirect_stdout(capture):
            self.assertEqual(tb.main(['--glossary', str(self.gdir), 'lookup', best[0]['term'], '--lang', 'de']), 0)

    def test_a_partial_review_skips_blank_rows_and_can_omit_unreviewed_rows(self):
        self.edited[1] = self.original[1]
        self.write(self.returned, self.edited[:2])
        self.assertEqual(self.run_import('--out', str(self.output))[0], 0)
        self.assertEqual(len(tb.tsv(str(self.output))), 1)

    def test_every_fixed_column_is_checked_against_the_saved_sheet(self):
        for column in imp.FROZEN:
            with self.subTest(column=column):
                edited = [dict(r) for r in self.edited]
                edited[0][column] += ' changed'
                self.write(self.returned, edited)
                self.assertEqual(self.run_import('--out', str(self.output))[0], 1)
                self.assertFalse(self.output.exists())

    def test_original_must_still_match_the_english_sense_and_language(self):
        for column in imp.FROZEN[:8]:
            with self.subTest(column=column):
                changed = [dict(r) for r in self.original]
                changed[0][column] += ' changed'
                self.write(self.saved, changed)
                self.assertEqual(self.run_import()[0], 1)

    def test_original_must_have_blank_review_cells(self):
        self.write(self.saved, self.edited)
        self.assertEqual(self.run_import()[0], 1)

    def test_invalid_verdicts_and_incomplete_rows_never_create_output(self):
        for changes in [dict(verdict='approved'), dict(verdict=''),
                        dict(verdict='replace', reviewer_term=''),
                        dict(verdict='correct', reviewer_term='other')]:
            with self.subTest(changes=changes):
                edited = [dict(r) for r in self.edited]
                edited[0].update(changes)
                self.write(self.returned, edited)
                self.assertEqual(self.run_import('--out', str(self.output))[0], 1)
                self.assertFalse(self.output.exists())
        self.original[0]['candidate'] = ''
        self.write(self.saved, self.original)
        self.edited[0]['candidate'] = ''
        self.write(self.returned, self.edited)
        self.assertEqual(self.run_import()[0], 1)

    def test_blank_sheet_is_not_approval(self):
        self.write(self.returned, self.original)
        self.assertEqual(self.run_import()[0], 1)

    def test_duplicates_unknown_terms_and_malformed_rows_are_refused(self):
        self.write(self.returned, self.edited + self.edited[:1])
        self.assertEqual(self.run_import()[0], 1)
        self.edited[0]['term'] = 'not in the original'
        self.write(self.returned, self.edited)
        self.assertEqual(self.run_import()[0], 1)
        for contents in ['', '\t'.join(imp.COLUMNS) + '\nonly one cell\n',
                         '\t'.join(imp.COLUMNS) + '\n' + '\t'.join(['x'] * 18) + '\n',
                         '\t'.join(imp.COLUMNS) + '\n"unclosed quote\n']:
            with self.subTest(contents=contents):
                self.returned.write_text(contents, encoding='utf-8')
                self.assertEqual(self.run_import()[0], 1)

    def test_bom_and_quoted_cells_preserve_literal_quotes(self):
        self.edited[0]['reviewer_note'] = 'The reviewer says "yes".'
        self.write(self.returned, self.edited, encoding='utf-8-sig')
        self.assertEqual(self.run_import('--out', str(self.output))[0], 0)
        self.assertEqual(tb.tsv(str(self.output))[0]['note'], 'The reviewer says "yes".')

    def test_tabs_line_breaks_and_nul_are_refused_in_cells(self):
        for char in ['\t', '\n', '\r', '\0']:
            with self.subTest(char=char):
                self.edited[0]['reviewer_note'] = 'before' + char + 'after'
                self.write(self.returned, self.edited)
                self.assertEqual(self.run_import()[0], 1)

    def test_existing_output_and_symlink_are_not_overwritten(self):
        self.output.write_text('earlier evidence', encoding='utf-8')
        self.assertEqual(self.run_import('--out', str(self.output))[0], 1)
        self.assertEqual(self.output.read_text(), 'earlier evidence')
        link = self.root / 'link.tsv'
        link.symlink_to(self.output)
        self.assertEqual(self.run_import('--out', str(link))[0], 1)
        self.assertEqual(self.output.read_text(), 'earlier evidence')
        missing = self.root / 'missing.tsv'
        dangling = self.root / 'dangling.tsv'
        dangling.symlink_to(missing)
        self.assertEqual(self.run_import('--out', str(dangling))[0], 1)
        self.assertFalse(missing.exists())

    def test_bad_date_language_or_input_returns_a_clear_error(self):
        for extra in [('--date', '2026-02-30'), ('--date', '20261220'), ('--lang', 'xx'),
                      ('--returned', str(self.root / 'missing.tsv'))]:
            code, _, err = self.run_import(*extra)
            self.assertEqual(code, 1)
            self.assertIn('cannot import product review:', err)

    def test_an_unusable_product_terms_file_returns_a_clear_error(self):
        path = self.gdir / 'terms-products.tsv'
        header, first = path.read_text(encoding='utf-8').splitlines()[:2]
        for contents in ['', '\n', '# only a comment\n', header + '\n', header.replace('term', 'word', 1) + '\n' + first,
                         header + '\n' + first.split('\t')[0] + '\n', None]:
            with self.subTest(contents=contents):
                if contents is None:
                    path.unlink()
                else:
                    path.write_text(contents, encoding='utf-8')
                code, _, err = self.run_import('--out', str(self.output))
                self.assertEqual(code, 1)
                self.assertRegex(err, r'^cannot import product review: .*terms-products\.tsv')
                self.assertFalse(self.output.exists())

    def test_an_output_in_the_glossary_cannot_be_a_legacy_or_other_language_review(self):
        for name in ['de-review.tsv', 'fr-products-review.tsv', 'de-books.tsv']:
            with self.subTest(name=name):
                output = self.gdir / name
                self.assertEqual(self.run_import('--out', str(output))[0], 1)
                self.assertFalse(output.exists())

    def test_duplicate_canonical_terms_are_refused_before_preview_or_write(self):
        path = self.gdir / 'terms-products.tsv'
        canonical = tb.tsv(str(path))
        for meaning in [canonical[0]['meaning'], 'A conflicting English definition']:
            for first in [True, False]:
                for write in [False, True]:
                    with self.subTest(meaning=meaning, first=first, write=write):
                        self.output.unlink(missing_ok=True)
                        duplicate = dict(canonical[0], meaning=meaning)
                        rows = [duplicate] + canonical if first else canonical + [duplicate]
                        self.write(path, rows, list(canonical[0]))
                        before = {p: p.read_bytes() for p in (path, self.saved, self.returned)}
                        extra = ['--out', str(self.output)] if write else []
                        code, out, err = self.run_import(*extra)
                        self.assertEqual(code, 1)
                        self.assertEqual(out, '')
                        self.assertIn('terms-products.tsv', err)
                        self.assertIn('repeated term', err)
                        self.assertFalse(self.output.exists())
                        for source, contents in before.items():
                            self.assertEqual(source.read_bytes(), contents)

    def test_blank_required_english_fields_are_refused_even_outside_the_worksheet(self):
        path = self.gdir / 'terms-products.tsv'
        canonical = tb.tsv(str(path))
        self.write(self.saved, self.original[:2])
        self.write(self.returned, self.edited[:2])
        for column in ['rank', 'term', 'meaning', 'domain', 'projects', 'risk']:
            for blank in ['', '  ']:
                for write in [False, True]:
                    with self.subTest(column=column, blank=blank, write=write):
                        self.output.unlink(missing_ok=True)
                        rows = [dict(r) for r in canonical]
                        rows[-1][column] = blank
                        self.write(path, rows, list(canonical[0]))
                        before = {p: p.read_bytes() for p in (path, self.saved, self.returned)}
                        extra = ['--out', str(self.output)] if write else []
                        code, out, err = self.run_import(*extra)
                        self.assertEqual(code, 1)
                        self.assertEqual(out, '')
                        self.assertIn('terms-products.tsv', err)
                        self.assertIn('product row 3', err)
                        self.assertIn(column, err)
                        self.assertFalse(self.output.exists())
                        for source, contents in before.items():
                            self.assertEqual(source.read_bytes(), contents)

    def test_a_matching_blank_definition_cannot_become_a_confirmed_review(self):
        path = self.gdir / 'terms-products.tsv'
        canonical = tb.tsv(str(path))
        canonical[0]['meaning'] = ''
        self.write(path, canonical, list(canonical[0]))
        self.original[0]['meaning'] = ''
        self.edited[0]['meaning'] = ''
        self.write(self.saved, self.original)
        self.write(self.returned, self.edited)
        before = {p: p.read_bytes() for p in (path, self.saved, self.returned)}
        result = subprocess.run(
            [sys.executable, '-I', str(Path(imp.__file__)), '--original', str(self.saved),
             '--returned', str(self.returned), '--glossary', str(self.gdir), '--lang', 'de',
             '--date', '2026-12-20', '--out', str(self.output)],
            capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout, '')
        self.assertIn('terms-products.tsv product row 1', result.stderr)
        self.assertIn('meaning', result.stderr)
        self.assertNotIn('Traceback', result.stderr)
        self.assertFalse(self.output.exists())
        for source, contents in before.items():
            self.assertEqual(source.read_bytes(), contents)

    def test_the_default_glossary_is_guarded_when_another_glossary_is_named(self):
        default = self.root / 'default-glossary'
        default.mkdir()
        with mock.patch.object(tb, 'GLOSSARY', str(default)):
            for name in ['de-review.tsv', 'de-products-review.tsv']:
                with self.subTest(name=name):
                    output = default / name
                    self.assertEqual(self.run_import('--out', str(output))[0], 1)
                    self.assertFalse(output.exists())

    def test_another_spelling_of_a_glossary_folder_is_the_same_folder(self):
        # Simulates a case-insensitive filesystem: the two spellings have one identity.
        def samefile(one, other):
            return str(one).casefold() == str(other).casefold()

        other = self.root / 'GLOSSARY'
        other.mkdir(exist_ok=True)
        copy = self.root / 'copy'
        shutil.copytree(self.gdir, copy)
        with mock.patch.object(imp.os.path, 'samefile', samefile):
            self.assertEqual(self.run_import('--out', str(other / 'de-review.tsv'))[0], 1)
            with mock.patch.object(tb, 'GLOSSARY', str(self.gdir)):
                output = other / 'de-products-review.tsv'
                self.assertEqual(self.run_import('--glossary', str(copy), '--out', str(output))[0], 1)
            self.assertFalse(list(other.glob('*-review.tsv')))
            self.assertEqual(self.run_import('--out', str(other / 'de-products-review.tsv'))[0], 0)

    def test_a_linked_folder_is_guarded_and_a_missing_folder_is_a_clear_error(self):
        link = self.root / 'link'
        link.symlink_to(self.gdir, target_is_directory=True)
        self.assertEqual(self.run_import('--out', str(link / 'de-review.tsv'))[0], 1)
        self.assertFalse((self.gdir / 'de-review.tsv').exists())
        code, _, err = self.run_import('--out', str(self.root / 'none' / 'de.tsv'))
        self.assertEqual(code, 1)
        self.assertIn('cannot import product review:', err)
        with mock.patch.object(tb, 'GLOSSARY', str(self.root / 'none')):
            self.assertEqual(self.run_import('--out', str(self.output))[0], 0)


if __name__ == '__main__':
    unittest.main()
