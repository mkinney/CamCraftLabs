# Provenance: translation-memory Unicode regressions using synthetic records (CamCraftLabs#768).
import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import test_pipeline  # noqa: E402
from memory import Memory, key  # noqa: E402


def record():
    return dict(hash=key('Other text'), source='Other text', text='Anderer Text', model='test',
                date='2026-12-20', reviewed='no', other_sense=[])


class MemoryUnicode(test_pipeline.Pipeline):
    def test_apply_refuses_surrogates_before_rewriting_memory(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        folder = pathlib.Path(self.tmp.name) / 'memory' / 'de'
        folder.mkdir(parents=True)
        path = folder / 'other.jsonl'
        for field in ('source', 'text', 'model', 'date', 'other_sense'):
            for surrogate in ('\ud800', '\udfff'):
                with self.subTest(field=field, surrogate=ascii(surrogate)):
                    bad = record()
                    bad.update(source='Unused text', hash=key('Unused text'))
                    bad[field] = [surrogate] if field == 'other_sense' else surrogate
                    original = (json.dumps(record()) + '\n' + json.dumps(bad) + '\n').encode()
                    path.write_bytes(original)
                    code, out = self.run_tool('apply', '--model', 'test')
                    self.assertEqual(code, 2, out)
                    self.assertEqual(path.read_bytes(), original)
                    self.assertIn('other.jsonl line 2:', out)
                    self.assertIn('lone surrogate', out)
                    self.assertIn(field, out)
                    self.assertNotIn('Traceback', out)
                    self.assertEqual(list(folder.iterdir()), [path])

    def test_valid_unicode_and_escaped_pairs_round_trip(self):
        with tempfile.TemporaryDirectory() as root:
            folder = pathlib.Path(root) / 'de'
            folder.mkdir()
            path = folder / 'other.jsonl'
            good = record()
            good.update(source='Other text 𠮷', text='Fläche – prüfen 𠮷', model='模型', other_sense=['表面'])
            good['hash'] = key(good['source'])
            for escaped in (False, True):
                with self.subTest(escaped=escaped):
                    path.write_text(json.dumps(good, ensure_ascii=escaped) + '\n', encoding='utf-8')
                    memory = Memory(root, 'de')
                    memory.save([])
                    self.assertEqual(Memory(root, 'de').get(good['source']), good)


def load_tests(loader, _tests, _pattern):
    return unittest.TestSuite(MemoryUnicode(n) for n in vars(MemoryUnicode) if n.startswith('test_'))


if __name__ == '__main__':
    unittest.main()
