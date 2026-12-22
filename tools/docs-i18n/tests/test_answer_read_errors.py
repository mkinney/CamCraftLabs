# Provenance: malformed translation-answer CLI regressions using synthetic input (CamCraftLabs#768).
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline


class AnswerReadErrors(test_pipeline.Pipeline):
    def test_bad_answer_names_file_and_preserves_inputs(self):
        self.assertEqual(self.run_tool('plan')[0], 0)
        self.answer(test_pipeline.GERMAN)
        path = os.path.join(self.tmp.name, 'jobs', 'de', '01.answer.json')
        for content, diagnostic in (
                (b'[\n{broken\n]', 'invalid answer JSON at line 2 column 2'),
                (b'[{"text": "\xff"}]', 'answer file is not valid UTF-8')):
            with self.subTest(content=content):
                with open(path, 'wb') as fh:
                    fh.write(content)
                code, out = self.run_tool('apply', '--model', 'test')
                self.assertEqual(code, 2, out)
                self.assertIn(path + ': ' + diagnostic, out)
                self.assertNotIn('Traceback', out)
                self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'memory')))
                with open(path, 'rb') as fh:
                    self.assertEqual(fh.read(), content)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames(['test_bad_answer_names_file_and_preserves_inputs'], AnswerReadErrors)
