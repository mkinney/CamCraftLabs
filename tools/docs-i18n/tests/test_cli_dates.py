# Provenance: provenance-date validation through the docs translation CLI; our own fixtures (CamCraftLabs#768).
import contextlib
import io
import os
import pathlib
import sys
from unittest.mock import patch

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
import docs_i18n
from memory import Memory


class CliDates(test_pipeline.Pipeline):
    def test_invalid_dates_stop_both_commands_before_source_access(self):
        for command in ('apply', 'feedback'):
            for date in ('', 'today', '2026-02-29', '2024-02-30', '2026-13-01', '2026-00-01',
                         '2026-12-00', '0000-01-01', '20261221', '2026-W52-1', '2026-1-01',
                         '2026-12-21T00:00:00', ' 2026-12-21', '２０２６-１２-２１'):
                with self.subTest(command=command, date=date):
                    args = [command, '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs',
                            '--memory', os.path.join(self.tmp.name, 'memory'), '--date', date]
                    args += (['--lang', 'de', '--jobs', self.tmp.name, '--model', 'test']
                             if command == 'apply' else ['--issue', 'unused.json', '--accept'])
                    stderr = io.StringIO()
                    with patch.object(docs_i18n, 'Source') as source, contextlib.redirect_stderr(stderr), \
                            self.assertRaises(SystemExit) as result:
                        docs_i18n.main(args)
                    self.assertEqual(result.exception.code, 2)
                    source.assert_not_called()
                    self.assertIn('--date: date must be a real calendar date in YYYY-MM-DD form', stderr.getvalue())
                    self.assertNotIn('Traceback', stderr.getvalue())

    def test_invalid_apply_date_preserves_memory_and_answers(self):
        folder = pathlib.Path(self.tmp.name)
        memory = Memory(str(folder / 'memory'), 'de')
        memory.put('other', 'Other text', 'Anderer Text', 'test', '2026-12-20', [])
        memory.save([])
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        paths = list((folder / 'memory').rglob('*.jsonl')) + list((folder / 'jobs').rglob('*.json'))
        before = {path: path.read_bytes() for path in paths}
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as result:
            self.run_tool('apply', '--model', 'test', '--date', '2026-02-29')
        self.assertEqual(result.exception.code, 2)
        self.assertEqual({path: path.read_bytes() for path in paths}, before)
        self.assertEqual(list((folder / 'memory').rglob('*.jsonl')), [folder / 'memory' / 'de' / 'other.jsonl'])

    def test_valid_explicit_dates_and_default_survive_apply(self):
        for date in ('0001-01-01', '2024-02-29', '9999-12-31', None):
            with self.subTest(date=date):
                self.assertEqual(self.run_tool('plan')[0], 0)
                self.answer(test_pipeline.GERMAN)
                extra = ['--date', date] if date else []
                code, out = self.run_tool('apply', '--model', 'test', *extra)
                self.assertEqual(code, 0, out)
                memory = Memory(os.path.join(self.tmp.name, 'memory'), 'de')
                self.assertTrue(memory.records)
                expected = date or docs_i18n.datetime.date.today().isoformat()
                self.assertEqual({r['date'] for r in memory.records.values()}, {expected})
                for root in ('jobs', 'memory'):
                    for path in pathlib.Path(self.tmp.name, root).rglob('*'):
                        if path.is_file():
                            path.unlink()


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_invalid_dates_stop_both_commands_before_source_access',
        'test_invalid_apply_date_preserves_memory_and_answers',
        'test_valid_explicit_dates_and_default_survive_apply',
    ], CliDates)
