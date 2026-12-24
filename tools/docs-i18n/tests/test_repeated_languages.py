# Provenance: repeated language options through the docs translation CLI; our own fixtures (CamCraftLabs#768).
import os
import sys
from unittest.mock import patch

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
import docs_i18n

ENDS_IN_DE = '9fa2645ade' + '0' * 30


class SourceEndsInDe(docs_i18n.Source):
    """The fixture commit under a fixed id whose short form ends in "de"."""

    def _git(self, *args):
        if args[0] == 'rev-parse':
            return ENDS_IN_DE + '\n'
        return super()._git(*(a.replace(ENDS_IN_DE, 'HEAD') for a in args))


def language_lines(out, lang):
    """The status lines of one language; the first line has a commit id and a colon, so a plain text count is wrong."""
    return [line for line in out.splitlines() if line.startswith(lang + ':')]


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
        self.assertEqual(len(language_lines(out, 'de')), 1, out)

    def test_commit_id_that_ends_in_the_language_is_not_counted(self):
        with patch.object(docs_i18n, 'Source', SourceEndsInDe):
            code, out = self.run_tool('status', '--lang', 'de')
        self.assertEqual(code, 0, out)
        self.assertIn('docs at 9fa2645ade: ', out)
        self.assertEqual(len(language_lines(out, 'de')), 1, out)

    def test_language_listed_two_times_is_counted_two_times(self):
        status = docs_i18n.cmd_status

        def without_the_merge(a, src, pages):
            a.lang = ['de', 'de']
            return status(a, src, pages)

        with patch.object(docs_i18n, 'cmd_status', without_the_merge):
            code, out = self.run_tool('status')
        self.assertEqual(code, 0, out)
        self.assertEqual(len(language_lines(out, 'de')), 2, out)

    def test_language_order_keeps_first_occurrence(self):
        with patch.object(docs_i18n, 'cmd_status', return_value=0) as status:
            self.assertEqual(self.run_tool('status', '--lang', 'fr', '--lang', 'de', '--lang', 'fr')[0], 0)
        self.assertEqual(status.call_args.args[0].lang, ['de', 'fr'])


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames([
        'test_repeated_language_completes_plan_and_apply',
        'test_commit_id_that_ends_in_the_language_is_not_counted',
        'test_language_listed_two_times_is_counted_two_times',
        'test_language_order_keeps_first_occurrence',
    ], RepeatedLanguages)
