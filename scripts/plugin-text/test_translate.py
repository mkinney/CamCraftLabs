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
RU_TEXTS = {"mold": {"a.one": {"en": "{n} cavity", "from": "11111111"},
                     "a.other": {"en": "{n} cavities", "from": "22222222"},
                     "b.other": {"en": "{n} holes", "from": "33333333"}}}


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
        self.assertEqual(translate.wanted(TEXTS, "de", self.root),
                         [("mold", "a.why", "Do not pull {n}", None)])

    def test_unknown_ids_empty_texts_and_lost_spaces_are_refused(self):
        for answer in ({"mold/a.other": "x"}, {"mold/a.fix": " "}, {"mold/a.fix": "Text "}, {"mold/a.end": " ; Schritt {n}"},
                       {"mold/a.fix": 3}):
            with self.subTest(answer=answer):
                self.assertEqual(len(self.merge(answer)), 1)
                self.assertEqual(len(translate.wanted(TEXTS, "de", self.root)), 4)

    def test_a_changed_text_without_by_writes_nothing_and_keeps_the_mark(self):
        # CamCraftLabs#1690: a merge that adds or changes a machine text and names no model writes
        # nothing, so the "Reviewed" note never covers a text nobody named.
        self.merge(GERMAN)
        catalog = self.catalog()
        catalog["_note"] = "Reviewed by a native speaker."
        translate.write(translate.locale("mold", "de", self.root), catalog)
        problems = self.merge({"mold/a.fix": "Anderer Text"}, by="")
        self.assertEqual(len(problems), 1)
        self.assertIn("mold", problems[0])
        self.assertEqual(self.catalog()["a.fix"], {"from": "11111111", "text": "Formschräge ergänzen"})
        self.assertEqual(self.catalog()["_note"], "Reviewed by a native speaker.")

    def test_an_unchanged_catalog_keeps_its_review_note(self):
        # CamCraftLabs#1690: a merge that changes no machine text keeps the note, with --by too.
        self.merge(GERMAN)
        catalog = self.catalog()
        catalog["_note"] = "Reviewed by a native speaker."
        translate.write(translate.locale("mold", "de", self.root), catalog)
        self.merge(GERMAN, by="")
        self.assertEqual(self.catalog()["_note"], "Reviewed by a native speaker.")
        self.merge(GERMAN)
        self.assertEqual(self.catalog()["_note"], "Reviewed by a native speaker.")

    def test_a_changed_text_with_by_loses_the_mark(self):
        # CamCraftLabs#1690: with a model named, the merge writes the text and the note goes back
        # to "Not reviewed by a native speaker".
        self.merge(GERMAN)
        catalog = self.catalog()
        catalog["_note"] = "Reviewed by a native speaker."
        translate.write(translate.locale("mold", "de", self.root), catalog)
        self.assertEqual(self.merge({"mold/a.fix": "Anderer Text"}), [])
        self.assertEqual(self.catalog()["a.fix"]["text"], "Anderer Text")
        self.assertIn("Not reviewed by a native speaker", self.catalog()["_note"])
        self.assertIn("a model, 2026-12-23", self.catalog()["_note"])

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

    def test_a_forms_language_asks_for_the_few_and_many_of_every_counted_pair(self):
        self.assertEqual(translate.wanted(RU_TEXTS, "ru", self.root),
                         [("mold", "a.one", "{n} cavity", None),
                          ("mold", "a.other", "{n} cavities", None),
                          ("mold", "b.other", "{n} holes", None),
                          ("mold", "a.few", "{n} cavities", "few"),
                          ("mold", "a.many", "{n} cavities", "many")])
        self.assertEqual(translate.wanted(RU_TEXTS, "de", self.root),
                         [("mold", "a.one", "{n} cavity", None),
                          ("mold", "a.other", "{n} cavities", None),
                          ("mold", "b.other", "{n} holes", None)])

    def test_merge_writes_a_form_from_the_key_of_the_pair_other_and_keeps_it(self):
        answers = {"mold/a.one": "1 гніздо", "mold/a.other": "{n} гнізд",
                   "mold/b.other": "{n} отворів",
                   "mold/a.few": "{n} гнізда", "mold/a.many": "{n} гнізд"}
        (self.root / "answer-01.json").write_text(json.dumps(answers), encoding="utf-8")
        self.assertEqual(translate.merge(RU_TEXTS, "ru", self.root, "a model, 2026-12-25", self.root), [])
        catalog = translate.read(translate.locale("mold", "ru", self.root))
        self.assertEqual(catalog["a.few"], {"from": "22222222", "text": "{n} гнізда"})
        self.assertEqual(catalog["a.many"], {"from": "22222222", "text": "{n} гнізд"})
        self.assertEqual(translate.wanted(RU_TEXTS, "ru", self.root), [])
        # A text English no longer has is dropped; the forms of a counted pair stay, and a form of
        # no counted pair goes.
        catalog["a.gone"] = {"from": "55555555", "text": "weg"}
        catalog["b.few"] = {"from": "11111111", "text": "x"}
        translate.write(translate.locale("mold", "ru", self.root), catalog)
        translate.merge(RU_TEXTS, "ru", self.root, "", self.root)
        catalog = translate.read(translate.locale("mold", "ru", self.root))
        self.assertNotIn("a.gone", catalog)
        self.assertIn("a.few", catalog)
        self.assertNotIn("b.few", catalog)

    def test_a_form_is_asked_for_again_when_the_pair_english_changes(self):
        answers = {"mold/a.one": "1 гніздо", "mold/a.other": "{n} гнізд",
                   "mold/a.few": "{n} гнізда", "mold/a.many": "{n} гнізд"}
        (self.root / "answer-01.json").write_text(json.dumps(answers), encoding="utf-8")
        translate.merge(RU_TEXTS, "ru", self.root, "a model, 2026-12-25", self.root)
        changed = {"mold": {"a.one": {"en": "{n} cavity", "from": "11111111"},
                            "a.other": {"en": "{n} cavities, pull {pull}", "from": "99999999"},
                            "b.other": {"en": "{n} holes", "from": "33333333"}}}
        self.assertEqual(translate.wanted(changed, "ru", self.root),
                         [("mold", "a.other", "{n} cavities, pull {pull}", None),
                          ("mold", "b.other", "{n} holes", None),
                          ("mold", "a.few", "{n} cavities, pull {pull}", "few"),
                          ("mold", "a.many", "{n} cavities, pull {pull}", "many")])

    def test_a_reviewed_form_whose_english_changed_is_named(self):
        answers = {"mold/a.one": "1 гніздо", "mold/a.other": "{n} гнізд", "mold/b.other": "{n} отворів",
                   "mold/a.few": "{n} гнізда", "mold/a.many": "{n} гнізд"}
        (self.root / "answer-01.json").write_text(json.dumps(answers), encoding="utf-8")
        translate.merge(RU_TEXTS, "ru", self.root, "a model, 2026-12-25", self.root)
        path = translate.locale("mold", "ru", self.root)
        catalog = translate.read(path)
        catalog["a.few"].update({"from": "99999999", "reviewed": "2026-12-25"})
        catalog["a.many"]["reviewed"] = "2026-12-25"  # reviewed, and its English is the same
        translate.write(path, catalog)
        self.assertEqual(translate.outdated(RU_TEXTS, "ru", self.root), ["mold/a.few"])
        self.assertEqual(translate.wanted(RU_TEXTS, "ru", self.root), [])
        translate.merge(RU_TEXTS, "ru", self.root, "", self.root)
        self.assertEqual(translate.read(path)["a.few"]["text"], "{n} гнізда")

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
