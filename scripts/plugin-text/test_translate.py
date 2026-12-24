"""Tests of translate.py (CamCraftLabs#1107). Provenance: our own tests, made-up texts."""

import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).parent))
import translate

TEXTS = {"mold": {"a.fix": {"en": "Add draft", "from": "11111111"}, "a.why": {"en": "Do not pull {n}", "from": "22222222"},
                  "a.end": {"en": "; step {n}", "from": "33333333"}},
         "moldability-plugin": {"button.check": {"en": "Check again", "from": "44444444"}}}
GERMAN = {"mold/a.fix": "Formschräge ergänzen", "mold/a.why": "{n} nicht ziehen", "mold/a.end": "; Schritt {n}",
          "moldability-plugin/button.check": "Neu prüfen"}


class Translate(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def merge(self, answers, by="a model, 2026-12-23"):
        (self.root / "answer-01.json").write_text(json.dumps(answers), encoding="utf-8")
        return translate.merge(TEXTS, "de", self.root, by, self.root)

    def catalog(self, crate="mold"):
        return translate.read(translate.locale(crate, "de", self.root))

    def test_merge_writes_each_text_with_the_key_of_its_english(self):
        self.assertEqual(len(translate.wanted(TEXTS, "de", self.root)), 4)
        self.assertEqual(self.merge(GERMAN), [])
        self.assertEqual(self.catalog()["a.fix"], {"from": "11111111", "text": "Formschräge ergänzen"})
        self.assertEqual(self.catalog()["_language"], "Deutsch")
        self.assertIn("Not reviewed by a native speaker", self.catalog()["_note"])
        self.assertIn("a model, 2026-12-23", self.catalog()["_note"])
        self.assertEqual(translate.wanted(TEXTS, "de", self.root), [])

    def test_a_reviewed_text_is_not_replaced_and_not_asked_for_again(self):
        self.merge(GERMAN)
        path = translate.locale("mold", "de", self.root)
        catalog = self.catalog()
        catalog["a.fix"].update(text="Schräge anbringen", reviewed="2026-12-24")
        catalog["a.fix"]["from"] = "99999999"  # the English changed after the review
        translate.write(path, catalog)
        problems = self.merge(GERMAN)
        self.assertEqual(len(problems), 1)
        self.assertIn("mold/a.fix: a native speaker reviewed it", problems[0])
        self.assertEqual(self.catalog()["a.fix"]["text"], "Schräge anbringen")
        self.assertEqual(self.catalog()["a.fix"]["reviewed"], "2026-12-24")
        self.assertEqual(translate.outdated(TEXTS, "de", self.root), ["mold/a.fix"])
        self.assertEqual(translate.wanted(TEXTS, "de", self.root), [])

    def test_a_changed_english_text_is_asked_for_again(self):
        self.merge(GERMAN)
        catalog = self.catalog()
        catalog["a.why"]["from"] = "00000000"
        translate.write(translate.locale("mold", "de", self.root), catalog)
        self.assertEqual(translate.wanted(TEXTS, "de", self.root), [("mold", "a.why", "Do not pull {n}")])

    def test_unknown_ids_empty_texts_and_lost_spaces_are_refused(self):
        for answer in ({"mold/a.other": "x"}, {"mold/a.fix": " "}, {"mold/a.fix": "Text "}, {"mold/a.end": " ; Schritt {n}"},
                       {"mold/a.fix": 3}):
            with self.subTest(answer=answer):
                self.assertEqual(len(self.merge(answer)), 1)
                self.assertEqual(len(translate.wanted(TEXTS, "de", self.root)), 4)

    def test_a_text_that_english_no_longer_has_is_dropped(self):
        self.merge(GERMAN)
        catalog = self.catalog() | {"a.gone": {"from": "55555555", "text": "weg"}}
        translate.write(translate.locale("mold", "de", self.root), catalog)
        self.merge({})
        self.assertNotIn("a.gone", self.catalog())

    def test_the_file_has_one_sorted_line_for_each_text(self):
        self.merge(GERMAN)
        lines = translate.locale("mold", "de", self.root).read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), 2 + 2 + 3)
        self.assertEqual(lines[1:-1], sorted(lines[1:-1]))

    def test_a_warning_is_read_twice(self):
        for text in ("Do not cast wet", "it tears", "only one", "at least 2 mm", "the core breaks"):
            self.assertTrue(translate.WARNS.search(text), text)
        self.assertFalse(translate.WARNS.search("Settings"))

    def test_the_words_of_a_language_are_complete(self):
        for path in Path(translate.__file__).with_name("senses").glob("*.json"):
            own = json.loads(path.read_text(encoding="utf-8"))
            self.assertIn(path.stem, translate.NAMES)
            self.assertEqual(sorted(own), ["_note", "buttons", "words"])
            self.assertIn("not reviewed by a native speaker", own["_note"])


if __name__ == "__main__":
    unittest.main()
