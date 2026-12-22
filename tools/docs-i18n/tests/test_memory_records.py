# Provenance: synthetic translation-memory input validation regressions (CamCraftLabs#768).
import contextlib
import io
import json
import pathlib
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from memory import Memory, key
import docs_i18n


class MemoryRecords(unittest.TestCase):
    def record(self):
        return dict(hash=key('Feed.'), source='Feed.', text='Vorschub.', model='test',
                    date='2026-12-20', reviewed='no', other_sense=['feed'])

    def load(self, line):
        with tempfile.TemporaryDirectory() as folder:
            lang = pathlib.Path(folder) / 'de'
            lang.mkdir()
            (lang / 'page.jsonl').write_text(line, encoding='utf-8')
            return Memory(folder, 'de')

    def test_valid_record(self):
        record = self.record()
        self.assertEqual(self.load(json.dumps(record)).get('Feed.'), record)

    def test_non_records(self):
        for value in (None, 1, True, [], list(self.record()), 'record', {}):
            with self.subTest(value=value), self.assertRaisesRegex(ValueError, 'page.jsonl line 1: not a memory record'):
                self.load(json.dumps(value))

    def test_wrong_field_types(self):
        for field in self.record():
            for value in (None, 1, True, {}, [], ['feed', 1]):
                if field == 'other_sense' and value == []:
                    continue
                record = self.record()
                record[field] = value
                with self.subTest(field=field, value=value), self.assertRaisesRegex(
                        ValueError, 'page.jsonl line 1: not a memory record'):
                    self.load(json.dumps(record))
        for value in ('feed', {'feed': True}):
            record = self.record()
            record['other_sense'] = value
            with self.assertRaisesRegex(ValueError, 'not a memory record'):
                self.load(json.dumps(record))

    def test_cli_refuses_before_processing(self):
        with tempfile.TemporaryDirectory() as folder:
            lang = pathlib.Path(folder) / 'de'
            lang.mkdir()
            path = lang / 'page.jsonl'
            path.write_text('null\n', encoding='utf-8')
            stderr = io.StringIO()
            with patch.object(docs_i18n, 'Source') as source, contextlib.redirect_stderr(stderr), \
                    contextlib.redirect_stdout(io.StringIO()):
                source.return_value.pages.return_value = {'page.md': 'Feed.'}
                code = docs_i18n.main(['status', '--repo', folder, '--ref', 'HEAD', '--path', 'docs',
                                      '--lang', 'de', '--memory', folder])
            self.assertEqual(code, 2)
            self.assertIn('page.jsonl line 1: not a memory record', stderr.getvalue())
            self.assertNotIn('Traceback', stderr.getvalue())
            self.assertEqual(path.read_text(encoding='utf-8'), 'null\n')

    def test_lone_surrogates_refused_in_every_text_field(self):
        for field in self.record():
            for surrogate in ('\ud800', '\udfff'):
                record = self.record()
                record[field] = [surrogate] if field == 'other_sense' else surrogate
                with self.subTest(field=field, surrogate=ascii(surrogate)), self.assertRaisesRegex(
                        ValueError, 'page.jsonl line 1: field %s has a lone surrogate' % field):
                    self.load(json.dumps(record))

    def test_cli_leaves_invalid_unicode_memory_unchanged(self):
        with tempfile.TemporaryDirectory() as folder:
            lang = pathlib.Path(folder) / 'de'
            lang.mkdir()
            path = lang / 'page.jsonl'
            record = self.record()
            record['text'] = '\ud800'
            original = (json.dumps(record) + '\n').encode('utf-8')
            path.write_bytes(original)
            stderr = io.StringIO()
            with patch.object(docs_i18n, 'Source') as source, contextlib.redirect_stderr(stderr), \
                    contextlib.redirect_stdout(io.StringIO()):
                source.return_value.pages.return_value = {'page.md': 'Feed.'}
                code = docs_i18n.main(['status', '--repo', folder, '--ref', 'HEAD', '--path', 'docs',
                                      '--lang', 'de', '--memory', folder])
            self.assertEqual(code, 2)
            self.assertIn('page.jsonl line 1: field text has a lone surrogate', stderr.getvalue())
            self.assertEqual(path.read_bytes(), original)

    def test_valid_surrogate_pair_decodes_as_unicode(self):
        record = self.record()
        record['text'] = 'Tool \U0001f6e0'
        self.assertEqual(self.load(json.dumps(record)).get('Feed.'), record)

    def test_json_error_has_location(self):
        with self.assertRaisesRegex(ValueError, 'page.jsonl line 2: invalid memory JSON'):
            self.load(json.dumps(self.record()) + '\n{broken\n')


if __name__ == '__main__':
    unittest.main()
