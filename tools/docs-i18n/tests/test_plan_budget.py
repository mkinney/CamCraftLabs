# Provenance: CLI translation job budget regressions; our own fixtures (CamCraftLabs#768).
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_pipeline


class PlanBudget(test_pipeline.Pipeline):
    def test_invalid_budget_creates_no_jobs_and_can_retry(self):
        for words in ('0', '-1', '-1500'):
            with self.subTest(words=words):
                code, out = self.run_tool('plan', '--words', words)
                self.assertEqual(code, 2, out)
                self.assertIn('--words must be a positive integer', out)
                self.assertNotIn('Traceback', out)
                self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'jobs')))
                self.assertFalse(os.path.exists(os.path.join(self.tmp.name, 'memory')))
        code, out = self.run_tool('plan', '--words', '1')
        self.assertEqual(code, 0, out)
        self.assertTrue(os.path.isfile(os.path.join(self.tmp.name, 'jobs', 'de', '01.json')))


def load_tests(loader, _tests, _pattern):
    return loader.loadTestsFromName('test_invalid_budget_creates_no_jobs_and_can_retry', PlanBudget)
