# Provenance: duplicate JSON answer-field regressions through the docs translation CLI; our own fixtures (CamCraftLabs#768).
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
import jobs


class AnswerDuplicates(test_pipeline.Pipeline):
    def test_apply_refuses_duplicate_fields_without_writing_memory(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
        with open(path, encoding='utf-8') as fh:
            original = json.load(fh)
        for field in ('id', 'text', 'other_sense'):
            for spelling in (json.dumps(field), '"\\u%04x%s"' % (ord(field[0]), field[1:])):
                with self.subTest(field=field, spelling=spelling):
                    row = dict(original[0], other_sense=[])
                    duplicate = json.dumps(row)[:-1] + ', ' + spelling + ': ' + json.dumps(row[field]) + '}'
                    content = '[' + duplicate + ', ' + ', '.join(map(json.dumps, original[1:])) + ']'
                    with open(path, 'w', encoding='utf-8') as fh:
                        fh.write(content)
                    code, out = self.run_tool('apply', '--model', 'test')
                    self.assertEqual(code, 2, out)
                    self.assertIn('01.answer.json: duplicate answer field', out)
                    self.assertNotIn('Traceback', out)
                    self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'memory')))
                    with open(path, encoding='utf-8') as fh:
                        self.assertEqual(fh.read(), content)

    def test_fields_can_repeat_across_distinct_answer_rows(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
        rows = jobs.read_answer(path)
        self.assertGreater(len(rows), 1)
        code, out = self.run_tool('apply', '--model', 'test')
        self.assertEqual(code, 0, out)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_apply_refuses_duplicate_fields_without_writing_memory',
        'test_fields_can_repeat_across_distinct_answer_rows',
    ], AnswerDuplicates)
