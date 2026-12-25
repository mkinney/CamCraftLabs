# Provenance: tests that a job holds the rules of its own language and of no other; our own text (CamCraftLabs#768).
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
import jobs  # noqa: E402


class LanguageRules(unittest.TestCase):
    def test_dutch_rules_follow_the_common_rules(self):
        common, dutch = jobs.rules('de'), jobs.rules('nl')
        self.assertEqual(dutch[:len(common)], common)
        own = dutch[len(common):]
        self.assertTrue(own)
        self.assertTrue(all(r.startswith('Dutch') for r in own), 'each rule names its language')
        self.assertFalse(any('<!--' in r for r in dutch))

    def test_a_language_without_a_file_gets_the_common_rules_only(self):
        self.assertFalse(os.path.exists(os.path.join(jobs.LANG_RULES, 'de.md')))
        self.assertFalse(any(r.startswith('Dutch') for r in jobs.rules('de')))


if __name__ == '__main__':
    unittest.main()
