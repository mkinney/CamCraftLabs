"""Tests of at_once.py and dialog.py. Original code."""
import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import at_once  # noqa: E402
import dialog  # noqa: E402

RATING = {"score": 90, "faces": 6, "verdict": "easy", "findings": [{"rule_id": "MACH-A", "at": [0, 0, 1]}]}


class AtOnce(unittest.TestCase):
    def test_each_design_is_rated_with_and_without_settings(self):
        jobs = at_once.jobs()
        self.assertEqual(len(jobs), 40)
        self.assertEqual(len({json.dumps(j) for j in jobs}), 2 * len(at_once.DESIGNS))
        # Eight runs at a time are eight designs, so a part that is mixed up is seen.
        self.assertEqual(len({d for d, _ in jobs[:at_once.AT_ONCE]}), at_once.AT_ONCE)
        for d in at_once.DESIGNS:
            path = os.path.join(HERE, "..", "..", "..", "tools", "solidcraft-parts", "designs", f"{d}.sc")
            self.assertTrue(os.path.exists(path), d)

    def test_a_stopped_run_and_another_part_are_problems(self):
        alone = {"a": at_once.answer(RATING)}
        self.assertEqual(at_once.compare(alone, [("a", dict(RATING, usage={}), None)]), [])
        fails = at_once.compare(alone, [("a", None, "Retry"), ("a", dict(RATING, faces=7), None)])
        self.assertEqual(fails, ["run 1 (a): no rating: Retry", "run 2 (a): not the rating of its design"])

    def test_only_the_export_may_stay(self):
        with tempfile.TemporaryDirectory() as d:
            for n in [at_once.MACHINABILITY.export, "machinability-panel-00.json"]:
                with open(os.path.join(d, n), "w", encoding="utf-8"):
                    pass
            self.assertEqual(at_once.left(d), ["left in the work folder: machinability-panel-00.json"])

    def test_a_dialog_saves_or_says_that_it_did_not(self):
        lost = f"its {at_once.NOT_SAVED} or are being written by another run"
        self.assertEqual(at_once.saved_or_said([(5, RATING, None), (6, None, lost)], 5), [])
        self.assertEqual(at_once.saved_or_said([(5, RATING, None), (6, RATING, None)], 6), [])
        self.assertEqual(len(at_once.saved_or_said([(5, RATING, None), (6, None, "crash")], 5)), 1)
        self.assertEqual(len(at_once.saved_or_said([(5, RATING, None), (6, None, lost)], 2)), 1)
        self.assertEqual(len(at_once.saved_or_said([(5, None, lost), (6, None, lost)], 2)), 1)


class Dialog(unittest.TestCase):
    def test_the_dialog_sends_what_has_a_value(self):
        schema = {"properties": {
            "flag": {"type": "boolean"},
            "size": {"type": "number", "default": 3},
            "typed": {"type": "number"},
            "text": {"type": "string", "default": ""},
            "pick": {"type": "string", "default": "", "oneOf": [{"const": ""}, {"const": "yes"}]},
            "at_times": {"type": "number", "default": 0, "x-solidcraft-visible-when": {"field": "pick"}}}}
        self.assertEqual(dialog.filled(schema, {"size": 1, "text": "a"}),
                         {"flag": False, "size": 1, "pick": "", "text": "a"})


if __name__ == "__main__":
    unittest.main()
