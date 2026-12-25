# Provenance: our own tests of page_feedback.py, the reader of the glossary page's feedback text (CamCraftLabs#1225).
import contextlib
import io
import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import page_feedback as pf  # noqa: E402
import small_glossary  # noqa: E402
import termbase as tb  # noqa: E402

HEAD = pf.TITLE + '\nName: A Reader\nNative speaker: yes\n'
DAY = '2026-12-24'
GLOSSARY = small_glossary.shared()


def word(lang, term):
    return next(r['native_term'] for r in tb.language_rows(GLOSSARY, lang) if r['term'] == term)


class FeedbackTests(unittest.TestCase):
    def setUp(self):
        self.sv, self.mold = word('sv', 'chuck'), word('sv', 'mold')

    def convert(self, text, glossary=GLOSSARY):
        return pf.convert(text, glossary, DAY)

    def test_the_rows_go_into_the_file_of_the_term_and_termbase_reads_them(self):
        text = HEAD + 'sv | chuck | %s | right\nsv | mold | %s | better: annat | why\n' % (self.sv, self.mold)
        files = self.convert('```\n' + text + '```')
        self.assertEqual(sorted(files), ['sv-products-review.tsv', 'sv-review.tsv'])
        with tempfile.TemporaryDirectory() as tmp:
            gdir = os.path.join(tmp, 'g')
            shutil.copytree(GLOSSARY, gdir)
            for name, (cols, rows) in files.items():
                Path(gdir, name).write_text('\n'.join('\t'.join(r) for r in [cols, *rows]) + '\n', encoding='utf-8')
            best = {r['term']: r for r in tb.best_rows(tb.language_rows(gdir, 'sv'))}
            for term, native, status in (('chuck', self.sv, 'confirmed'), ('mold', 'annat', 'reviewer-term')):
                self.assertEqual((best[term]['native_term'], best[term]['confidence'], best[term]['origin']),
                                 (native, status, 'native-review'))
                self.assertEqual(best[term]['source'], 'native review %s; A Reader' % DAY)
            with self.assertRaisesRegex(ValueError, 'review already'):
                self.convert(text, gdir)

    def test_an_existing_file_keeps_its_columns(self):
        term = next(r['term'] for r in tb.language_rows(GLOSSARY, 'ro')
                    if r['origin'] == 'books' and int(r['rank']) < 300
                    and r['term'] not in {x['term'] for x in tb.tsv(os.path.join(GLOSSARY, 'ro-review.tsv'))})
        cols, rows = self.convert(HEAD + 'ro | %s | - | better: altul' % term)['ro-review.tsv']
        self.assertNotIn('reviewer_source', cols)
        self.assertEqual(len(rows[0]), len(cols))
        self.assertEqual(rows[0][cols.index('note')], 'reviewer: A Reader')

    def test_no_name_when_the_reader_gave_none(self):
        cols, rows = self.convert('Native speaker: yes\nsv | chuck | %s | right' % self.sv)['sv-review.tsv']
        self.assertEqual(rows[0][cols.index('reviewer_source')], '')

    def test_what_does_not_fit_is_refused(self):
        line = 'sv | chuck | %s | right' % self.sv
        for text, why in ((HEAD, 'no marked word'), (line, 'native speaker'),
                          (line + '\nNative speaker: no', 'native speaker'), (HEAD + 'xx | chuck | a | right', 'unknown language'),
                          (HEAD + 'sv | nothing | a | right', 'unknown term'), (HEAD + line + '\n' + line, 'two lines'),
                          (HEAD + 'sv | chuck | qqq | right', 'not a word of the glossary'), (HEAD + 'hello', 'line 4'),
                          (HEAD + 'sv | chuck | %s | better:' % self.sv, 'line 4'), (HEAD + 'sv | chuck | - | right', 'no word')):
            with self.subTest(why=why, text=text[-40:]):
                with self.assertRaisesRegex(ValueError, why):
                    self.convert(text)

    def test_the_command_prints_a_whole_new_file_and_writes_nothing(self):
        before = sorted(os.listdir(GLOSSARY))
        with tempfile.TemporaryDirectory() as tmp:
            f = Path(tmp, 'text')
            f.write_text(HEAD + 'sv | chuck | %s | right\n' % self.sv, encoding='utf-8')
            out = io.TextIOWrapper(io.BytesIO(), encoding='utf-8')
            with contextlib.redirect_stdout(out):
                self.assertEqual(pf.main(['--glossary', GLOSSARY, '--date', DAY, str(f)]), 0)
            out.seek(0)
            lines = out.read().splitlines()
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(pf.main(['--glossary', GLOSSARY, '--date', '24.12.2026', str(f)]), 1)
        self.assertEqual(lines[0], '== data/glossary/sv-review.tsv (a new file)')
        self.assertEqual(lines[2].split('\t'), pf.COLUMNS)
        self.assertEqual(sorted(os.listdir(GLOSSARY)), before)


if __name__ == '__main__':
    unittest.main()
