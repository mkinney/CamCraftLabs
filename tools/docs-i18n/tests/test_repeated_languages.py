# Provenance: repeated language options through the docs translation CLI; our own fixtures (CamCraftLabs#768).
import os
import sys
from unittest.mock import patch

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
import docs_i18n


class RepeatedLanguages(test_pipeline.Pipeline):
    def test_repeated_language_completes_plan_and_apply(self):
        code, out = self.run_tool('plan', '--lang', 'de')
        self.assertEqual(code, 0, out)
        self.answer(test_pipeline.GERMAN)
        code, out = self.run_tool('apply', '--model', 'test', '--lang', 'de')
        self.assertEqual(code, 0, out)
        self.assertEqual(out.count(' accepted'), 1, out)
        code, out = self.run_tool('build', '--lang', 'de')
        self.assertEqual(code, 0, out)
        self.assertEqual(out.count('segments,'), 1, out)
        code, out = self.run_tool('check', '--lang', 'de')
        self.assertEqual(code, 0, out)
        self.assertEqual(out.count('page errors,'), 1, out)
        code, out = self.run_tool('status', '--lang', 'de')
        self.assertEqual(code, 0, out)
        self.assertEqual(out.count('de:'), 1, out)

    def test_language_order_keeps_first_occurrence(self):
        with patch.object(docs_i18n, 'cmd_status', return_value=0) as status:
            self.assertEqual(self.run_tool('status', '--lang', 'fr', '--lang', 'de', '--lang', 'fr')[0], 0)
        self.assertEqual(status.call_args.args[0].lang, ['de', 'fr'])


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_repeated_language_completes_plan_and_apply',
        'test_language_order_keeps_first_occurrence',
    ], RepeatedLanguages)
