# Provenance: tests that a job holds the rules of its own language and of no other; our own text (CamCraftLabs#768, CamCraftLabs#1315).
import contextlib
import io
import json
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, '..')]
import jobs  # noqa: E402
import test_pipeline  # noqa: E402


def files() -> list[str]:
    return sorted(n[:-3] for n in os.listdir(jobs.LANG_RULES) if n.endswith('.md'))


class LanguageRules(unittest.TestCase):
    def test_the_rules_of_a_language_follow_the_common_rules(self):
        common = jobs.rules('xx')
        self.assertIn('nl', files())
        for lang in files():
            with self.subTest(lang=lang):
                found = jobs.rules(lang)
                self.assertEqual(found[:len(common)], common)
                own = found[len(common):]
                self.assertTrue(own)
                self.assertFalse(any('<!--' in r for r in own))
                self.assertTrue(all(re.match(r'[A-Z][A-Za-z ]+[,:] ', r) for r in own), 'each rule names its language')
                self.assertEqual(len({re.split('[,:]', r)[0] for r in own}), 1, 'and only its own')

    def test_the_first_line_says_who_made_the_rules(self):
        for lang in files():
            with self.subTest(lang=lang), open(os.path.join(jobs.LANG_RULES, lang + '.md'), encoding='utf-8') as fh:
                head = fh.readline()
                self.assertTrue(head.startswith('<!-- provenance: '))
                self.assertIn('native Dutch CAM user' if lang == 'nl' else 'not by a native reader', head)

    def test_a_language_without_a_file_gets_the_common_rules_only(self):
        self.assertNotIn('xx', files())
        with open(jobs.RULES, encoding='utf-8') as fh:
            self.assertEqual(jobs.rules('xx'), [r.rstrip('\n') for r in fh if r.strip() and not r.startswith('<!--')])

    def test_a_tag_with_two_variants_needs_one_of_them(self):
        with self.assertRaisesRegex(ValueError, 'pt-BR and pt-PT: name one with --rules'):
            jobs.rules('pt')
        self.assertNotEqual(jobs.rules('pt-BR'), jobs.rules('pt-PT'))

    def test_norwegian_has_its_rules_under_the_name_of_its_pages(self):
        with self.assertRaisesRegex(ValueError, 'no has rules for nb: name one with --rules'):
            jobs.rules('no')
        self.assertTrue(any(r.startswith('Norwegian, ') for r in jobs.rules('nb')))


class PlanWithAVariant(test_pipeline.Pipeline):
    def plan(self, *more):
        folder = self.tmp.name
        args = ['plan', '--repo', self.repo, '--ref', 'HEAD', '--path', 'docs', '--lang', 'pt', '--glossary', folder,
                '--memory', os.path.join(folder, 'memory'), '--jobs', os.path.join(folder, 'jobs')]
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            return test_pipeline.docs_i18n.main(args + list(more))

    def test_plan_takes_the_rules_of_the_named_variant(self):
        with open(os.path.join(self.tmp.name, 'pt.tsv'), 'w', encoding='utf-8') as fh:
            fh.write(test_pipeline.ROWS.replace('\tde\t', '\tpt\t'))
        folder = os.path.join(self.tmp.name, 'jobs', 'pt')
        for more in ([], ['--rules', 'fr'], ['--rules', 'pt-XX'], ['--lang', 'de', '--rules', 'pt-BR']):
            with self.subTest(more=more):
                self.assertEqual(self.plan(*more), 2)
                self.assertFalse(os.path.exists(folder), 'a refused plan leaves no folder')
        self.assertEqual(self.plan('--rules', 'pt-BR'), 0)
        with open(os.path.join(folder, '01.json'), encoding='utf-8') as fh:
            self.assertEqual(json.load(fh)['rules'], jobs.rules('pt-BR'))


def load_tests(loader, _tests, _pattern):
    """The tests of this file only, not those that PlanWithAVariant inherits."""
    return unittest.TestSuite([loader.loadTestsFromTestCase(LanguageRules),
                               PlanWithAVariant('test_plan_takes_the_rules_of_the_named_variant')])


if __name__ == '__main__':
    unittest.main()
