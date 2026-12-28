# Provenance: tests of the names that a page has as a heading and the app as a name; our own code.
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import build  # noqa: E402
from memory import Memory  # noqa: E402

PAGE = 'The list has a **Recipes** column. See **Add a tool** below.\n\n## Recipes\n\n## Add a tool\n'


class AppNameTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.memory = Memory(self.tmp.name, 'de')
        for source, text in (('Recipes', 'Rezepte'), ('Add a tool', 'Ein Werkzeug anlegen')):
            self.memory.put('tools', source, text, 'test', '2026-12-28', [])

    def test_a_column_of_the_app_is_not_a_reference_to_the_section(self):
        self.assertEqual(build.section_names(PAGE, self.memory, {}), {'Add a tool': 'Ein Werkzeug anlegen'})

    def test_the_check_accepts_the_english_name_and_still_wants_the_other_reference(self):
        good = 'Die Liste hat eine Spalte **Recipes**. Siehe **Ein Werkzeug anlegen** unten.\n\n## Rezepte\n\n## Ein Werkzeug anlegen\n'
        self.assertEqual(build.reference_errors(PAGE, good, self.memory, {}), [])
        bad = good.replace('**Ein Werkzeug anlegen**', '**Add a tool**')
        self.assertEqual(len(build.reference_errors(PAGE, bad, self.memory, {})), 1)


if __name__ == '__main__':
    unittest.main()
