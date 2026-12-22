# Provenance: malformed answer Unicode regressions through the translation CLI; synthetic fixtures (CamCraftLabs#768).
import json
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import test_pipeline
import jobs


class AnswerUnicode(test_pipeline.Pipeline):
    def test_apply_refuses_surrogates_in_all_answer_values(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = pathlib.Path(self.tmp.name) / 'jobs' / 'de' / '01.answer.json'
        original = json.loads(path.read_text(encoding='utf-8'))
        for field in ('id', 'text', 'other_sense'):
            for surrogate in ('\ud800', '\udfff'):
                with self.subTest(field=field, surrogate=ascii(surrogate)):
                    rows = [dict(row) for row in original]
                    rows[0][field] = [surrogate] if field == 'other_sense' else surrogate
                    content = json.dumps(rows).encode()
                    path.write_bytes(content)
                    code, out = self.run_tool('apply', '--model', 'test')
                    self.assertEqual(code, 2, out)
                    self.assertIn('01.answer.json: row 1', out)
                    self.assertIn('lone surrogate', out)
                    self.assertIn(field, out)
                    self.assertNotIn('Traceback', out)
                    self.assertFalse((pathlib.Path(self.tmp.name) / 'memory').exists())
                    self.assertEqual(path.read_bytes(), content)

    def test_escaped_unicode_pairs_are_valid_answer_text(self):
        path = pathlib.Path(self.tmp.name) / 'answer.json'
        row = {'id': 'segment', 'text': 'Fläche 𠮷', 'other_sense': ['表面']}
        for escaped in (False, True):
            with self.subTest(escaped=escaped):
                path.write_text(json.dumps([row], ensure_ascii=escaped), encoding='utf-8')
                self.assertEqual(jobs.read_answer(str(path)), [row])


def load_tests(loader, _tests, _pattern):
    return unittest.TestSuite(AnswerUnicode(n) for n in vars(AnswerUnicode) if n.startswith('test_'))
