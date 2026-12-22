# Provenance: strict translation-answer field regressions through the CLI; our own fixtures (CamCraftLabs#768).
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
import jobs


class AnswerUnknownFields(test_pipeline.Pipeline):
    def test_unknown_field_in_later_row_refuses_file_before_memory_save(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
        with open(path, encoding='utf-8') as fh:
            original = json.load(fh)
        for field in ('other_senses', 'reviewed', 'metadata\n1 accepted', ''):
            with self.subTest(field=field):
                rows = [dict(row) for row in original]
                rows[-1][field] = []
                content = json.dumps(rows)
                with open(path, 'w', encoding='utf-8') as fh:
                    fh.write(content)
                code, out = self.run_tool('apply', '--model', 'test')
                self.assertEqual(code, 2, out)
                self.assertIn('01.answer.json: row %d: unknown answer fields: %r' % (len(rows), field), out)
                self.assertNotIn('\n1 accepted', out)
                self.assertNotIn('Traceback', out)
                self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'memory')))
                with open(path, encoding='utf-8') as fh:
                    self.assertEqual(fh.read(), content)

    def test_optional_other_sense_and_row_order_remain_supported(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
        with open(path, encoding='utf-8') as fh:
            rows = json.load(fh)
        for index, row in enumerate(rows):
            row.pop('other_sense', None)
            if index % 2:
                row['other_sense'] = []
        with open(path, 'w', encoding='utf-8') as fh:
            json.dump(list(reversed(rows)), fh)
        self.assertEqual(len(jobs.read_answer(path)), len(rows))
        code, out = self.run_tool('apply', '--model', 'test')
        self.assertEqual(code, 0, out)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_unknown_field_in_later_row_refuses_file_before_memory_save',
        'test_optional_other_sense_and_row_order_remain_supported',
    ], AnswerUnknownFields)
