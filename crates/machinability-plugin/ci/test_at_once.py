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
        after = "error: Machinability: permission denied: " + at_once.AFTER_FILES.format(id="machinability")
        for said in [f"error: Machinability: {at_once.BEFORE_FILES}", after]:
            self.assertEqual(at_once.saved_or_said([(5, RATING, None), (6, None, said)], 5), [])
            self.assertEqual(len(at_once.saved_or_said([(5, RATING, None), (6, None, said)], 2)), 1)
            self.assertEqual(len(at_once.saved_or_said([(5, RATING, None), (6, None, said)], 6)), 1)
            self.assertEqual(len(at_once.saved_or_said([(5, None, said), (6, None, said)], 2)), 1)
        self.assertEqual(at_once.saved_or_said([(5, RATING, None), (6, RATING, None)], 6), [])

    def test_another_message_is_unclear(self):
        other = at_once.AFTER_FILES.format(id="moldability")
        for said in ["crash", "permission denied: files:work", "user settings changed", other]:
            self.assertEqual(len(at_once.saved_or_said([(5, RATING, None), (6, None, said)], 5)), 1, said)
        self.assertEqual(at_once.saved_or_said([(5, RATING, None), (6, None, other)], 5, "moldability"), [])

    def test_more_text_after_the_message_is_unclear(self):
        for said in [at_once.BEFORE_FILES, at_once.AFTER_FILES.format(id="machinability")]:
            self.assertIsNotNone(at_once.refusal(said, "machinability"))
            said += "\nThe last lines the plugin logged before it stopped:\nerror: panicked"
            self.assertIsNone(at_once.refusal(said, "machinability"))

    def pairs(self, run):
        """pairs() with a stand-in for SolidCraft: `run(store, values)` gives the replies."""
        store = {}
        return at_once.pairs(3, lambda values: run(store, values), lambda: store.get("v"),
                             lambda: store.update(v=2), dict.fromkeys([5, 6], at_once.answer(RATING)),
                             "machinability")

    def test_a_refused_dialog_saves_when_it_is_run_again(self):
        def run(store, values):
            store["v"] = values[0]
            return [(RATING, None), (None, at_once.AFTER_FILES.format(id="machinability"))][:len(values)]
        n, fails = self.pairs(run)
        self.assertEqual((fails, n["refused after the files"], n["both saved"]), ([], 3, 0))

    def test_a_lost_setting_and_a_second_refusal_are_problems(self):
        n, fails = self.pairs(lambda store, values: [(RATING, None)] * len(values))
        self.assertEqual((len(fails), n["lost settings"], n["both saved"]), (3, 3, 3))

        def refuses(store, values):
            if len(values) == 1:
                return [(None, at_once.BEFORE_FILES)]
            store["v"] = 5
            return [(RATING, None), (None, at_once.BEFORE_FILES)]
        n, fails = self.pairs(refuses)
        self.assertEqual((len(fails), n["lost settings"], n["not saved on the second try"]), (3, 0, 3))

    def test_a_reply_without_the_rating_is_a_problem(self):
        for reply in [{}, {"error": "crash"}, dict(RATING, faces=7)]:
            def run(store, values):
                store["v"] = values[-1]
                return [(RATING, None), (reply, None)]
            n, fails = self.pairs(run)
            self.assertEqual((len(fails), n["wrong ratings"], n["lost settings"]), (3, 3, 0), reply)

            def second_try(store, values):
                store["v"] = values[0]
                return [(reply, None)] if len(values) == 1 else [(RATING, None), (None, at_once.BEFORE_FILES)]
            n, fails = self.pairs(second_try)
            self.assertEqual((len(fails), n["not saved on the second try"]), (3, 3), reply)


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
