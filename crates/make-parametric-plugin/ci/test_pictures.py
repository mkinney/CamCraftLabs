"""Tests of pictures.py's captions and steps (CamCraftLabs#742); the pictures themselves are made in CI
by SolidCraft headless. Original tests."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import pictures  # noqa: E402


def group(name, expression, unit="mm"):
    return {"name": name, "expression": expression, "unit": unit}


class Captions(unittest.TestCase):
    def test_the_names_and_first_values_are_the_scans(self):
        scan = {"groups": [group("m6_clearance", "6.6"), group("plate_length", "100 mm"), group("fillet_radius", "3")]}
        before, after = pictures.captions(scan)
        self.assertEqual(before, [("plate_length", "100 mm", False), ("fillet_radius", "3 mm", False),
                                  ("m6_clearance", "6.6 mm", False)])
        self.assertEqual(after, [("plate_length", "140 mm", True), ("fillet_radius", "10 mm", True),
                                 ("m6_clearance", "6.6 mm", False)])

    def test_a_group_the_scan_did_not_find_is_an_error(self):
        with self.assertRaisesRegex(SystemExit, "no group plate_length, fillet_radius"):
            pictures.captions({"groups": [group("m6_clearance", "6.6")]})

    def test_the_plate_is_saved_before_and_after_the_changes(self):
        steps = pictures.steps()
        self.assertEqual([s.get("entry") or s["command"] for s in steps],
                         ["scan", "apply", "file.save_as", "parameters.change", "parameters.change", "file.save_as"])
        self.assertLessEqual(set(pictures.CHANGES), set(steps[1]["params"]["groups"]))


if __name__ == "__main__":
    unittest.main()
