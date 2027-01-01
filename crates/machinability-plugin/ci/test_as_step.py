"""Tests of the "as_step" check of a sequence step (CamCraftLabs#1669). Original tests."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plugin_sequences as seq  # noqa: E402


def measured(volume, x):
    body = {"name": "A", "volume_mm3": volume, "bbox": {"min": [x, 0, 0], "max": [x + 1, 1, 1]}}
    return {"body_count": 1, "total": {"volume_mm3": volume}, "bodies": [body]}


class AsStep(unittest.TestCase):
    steps = [{"command": "inspect.measure"}, {"command": "inspect.measure", "as_step": 1}]

    def fails(self, first, second):
        return seq.check_steps(self.steps, [first, second], None)

    def test_the_same_bodies_pass(self):
        first = measured(44811.6, 3)
        self.assertEqual(self.fails(first, dict(first, units="in")), [])

    def test_another_volume_or_place_fails(self):
        first = measured(44811.6, 3)
        self.assertTrue(self.fails(first, measured(44800, 3)))
        self.assertTrue(self.fails(first, measured(44811.6, 76.2)))

    def test_a_first_step_without_a_body_is_no_yardstick(self):
        self.assertTrue(self.fails({}, measured(1, 0)))
        self.assertTrue(self.fails({"body_count": 0, "bodies": []}, measured(1, 0)))

    def test_a_refused_fix_says_why_when_it_should_have_been_applied(self):
        steps = [{"entry": "fix-finding", "expect": {"applied": True}}]
        fails = seq.check_steps(steps, [{"result": {"applied": False, "why": "no such edge"}}], None)
        self.assertEqual(len(fails), 2)
        self.assertIn("no such edge", fails[1])
        steps[0]["expect"] = {"applied": False}
        self.assertEqual(seq.check_steps(steps, [{"result": {"applied": False, "why": "no such edge"}}], None), [])


if __name__ == "__main__":
    unittest.main()
