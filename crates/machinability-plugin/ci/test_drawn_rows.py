"""Tests of drawn_rows.py. Original code."""
import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drawn_rows  # noqa: E402


class DrawnRows(unittest.TestCase):
    def test_the_other_design_has_a_few_rows_more(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "plugin-user-data", "p.json")
            os.makedirs(os.path.dirname(path))
            for note, problems in (("0123456789abcdef 2 0 14", 0), ("", 1), ("0123456789abcdef 0 0", 1)):
                with open(path, "w", encoding="utf-8") as f:
                    json.dump({"drawn_rows": note, "list_rows": []}, f)
                self.assertEqual(len(drawn_rows.checked_before(d, "p")), problems, note)
                with open(path, encoding="utf-8") as f:
                    after = json.load(f)
                want = f"{drawn_rows.head('another-design')} 5 0 17;{note}" if not problems else note
                self.assertEqual(after, {"drawn_rows": want, "list_rows": []})

    def test_the_hash_and_the_key_are_those_of_the_plugin(self):
        # The published values of FNV-1a with 64 bits for these texts.
        self.assertEqual(drawn_rows.head(""), "cbf29ce484222325")
        self.assertEqual(drawn_rows.head("a"), "af63dc4c8601ec8c")
        with open(os.path.join(HERE, "..", "..", "plugin-panel", "src", "unchecked.rs"), encoding="utf-8") as f:
            source = f.read()
        self.assertIn(f'pub const KEY: &str = "{drawn_rows.KEY}";', source)
        self.assertIn("0xcbf2_9ce4_8422_2325", source)
        self.assertIn("0x0100_0000_01b3", source)


if __name__ == "__main__":
    unittest.main()
