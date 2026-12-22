# Provenance: synthetic Git filename regressions for documentation discovery (CamCraftLabs#768).
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline
from pages import Source


class PageNames(test_pipeline.Pipeline):
    def test_git_quoted_page_names_survive_plan_and_build(self):
        names = ['café.md', '日本語.md', 'with\ttab.md', 'with\nnewline.md', 'quote".md']
        for name in names:
            self.put('docs/' + name, test_pipeline.PAGE)
        self.commit()
        source = Source(self.repo, 'HEAD', 'docs')
        self.assertEqual(set(source.pages()), {'a.md', *names})
        code, out = self.run_tool('plan')
        self.assertEqual(code, 0, out)
        self.answer(test_pipeline.GERMAN)
        code, out = self.run_tool('apply', '--model', 'test')
        self.assertEqual(code, 0, out)
        code, out = self.run_tool('build')
        self.assertEqual(code, 0, out)
        for name in names:
            self.assertTrue(os.path.isfile(os.path.join(self.tmp.name, 'out', 'de', name)))
        code, out = self.run_tool('check')
        self.assertEqual(code, 0, out)


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromNames(['test_git_quoted_page_names_survive_plan_and_build'], PageNames)
