"""Tests of coverage_check.py's own logic, without SolidCraft (CamCraftLabs#742). Original code."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coverage_check as cc  # noqa: E402

SCAN = {"groups": [
    {"id": "g1", "quantity": "length", "value": 40, "members": [
        {"param": "d1", "owner": "Box1", "field": "Length"},
        {"param": "d4", "owner": "Outline", "field": "LinearDimension"}]},
    {"id": "g2", "quantity": "count", "value": 4, "members": [{"param": "d2", "owner": "Row", "field": "Quantity"}]},
    {"id": "g3", "quantity": "length", "value": 30, "members": [{"param": "d5", "owner": "Outline", "field": "LinearDimension"}]},
], "skipped": [{"owner": "Twin", "reason": "no_numeric_input"}]}

LIST = {"parameters": [
    {"name": "d1", "expression": "40", "unit": "mm", "value": 40, "source": "feature", "feature": "Box1", "input": "Length"},
    {"name": "d2", "expression": "4", "unit": "", "value": 4, "source": "feature", "feature": "Row", "input": "Quantity"},
    {"name": "d3", "expression": "0", "unit": "mm", "value": 0, "source": "feature", "feature": "Box1", "input": "Offset"},
    {"name": "d4", "expression": "40", "unit": "mm", "value": 40, "source": "sketch"},
    {"name": "d5", "expression": "30", "unit": "mm", "value": 30, "source": "sketch"},
]}


class Scan(unittest.TestCase):
    def test_the_right_fields_and_units_pass(self):
        case = {"inputs": {"Box1": [{"field": "Length", "quantity": "length"}],
                           "Row": [{"field": "Quantity", "quantity": "count"}],
                           "Outline": [{"field": "LinearDimension", "quantity": "length"}] * 2}}
        self.assertEqual(cc.check_scan(case, SCAN, LIST), [])

    def test_a_missing_field_and_a_wrong_quantity_fail(self):
        case = {"inputs": {"Box1": [{"field": "Length", "quantity": "angle"}, {"field": "Width", "quantity": "length"}]}}
        self.assertEqual(len(cc.check_scan(case, SCAN, LIST)), 1)

    def test_a_plain_input_the_scan_missed_fails(self):
        listed = {"parameters": LIST["parameters"] + [
            {"name": "d9", "expression": "7", "unit": "mm", "value": 7, "source": "feature", "feature": "Box1"}]}
        case = {"inputs": {"Box1": [{"field": "Length", "quantity": "length"}]}}
        fails = cc.check_scan(case, SCAN, listed)
        self.assertTrue(any("d9" in f for f in fails), fails)

    def test_a_sketch_dimension_the_scan_missed_fails(self):
        listed = {"parameters": LIST["parameters"] + [
            {"name": "d9", "expression": "7", "unit": "mm", "value": 7, "source": "sketch"}]}
        fails = cc.check_scan({"inputs": {}}, SCAN, listed)
        self.assertEqual(len(fails), 1)
        self.assertIn("d9", fails[0])

    def test_a_unit_other_than_the_quantitys_fails(self):
        listed = {"parameters": [dict(r, unit="deg") if r["name"] == "d2" else r for r in LIST["parameters"]]}
        case = {"inputs": {"Row": [{"field": "Quantity", "quantity": "count"}]}}
        self.assertEqual(len(cc.check_scan(case, SCAN, listed)), 1)


class Choose(unittest.TestCase):
    def test_a_parameter_is_the_group_of_its_owners_field_and_value(self):
        case = {"parameters": [{"name": "w", "owner": "Outline", "field": "LinearDimension", "value": 30},
                               {"name": "n", "owner": "Row", "field": "Quantity"}]}
        self.assertEqual(cc.chosen(case, SCAN), {"groups": ["g3", "g2"], "names": {"g3": "w", "g2": "n"}})

    def test_an_unknown_input_is_an_error(self):
        with self.assertRaises(ValueError):
            cc.chosen({"parameters": [{"name": "x", "owner": "Box1", "field": "Width"}]}, SCAN)


class Skip(unittest.TestCase):
    def test_a_skipped_feature_with_its_reason_passes(self):
        self.assertEqual(cc.check_skip({"skip": {"owner": "Twin", "reason": "no_numeric_input"}}, SCAN), [])

    def test_another_reason_or_an_offered_input_fails(self):
        self.assertEqual(len(cc.check_skip({"skip": {"owner": "Twin", "reason": "text"}}, SCAN)), 1)
        self.assertEqual(len(cc.check_skip({"skip": {"owner": "Box1", "reason": "no_numeric_input"}}, SCAN)), 2)


class Measure(unittest.TestCase):
    def measure(self, volume, hi_x):
        return {"body_count": 2, "total": {"volume_mm3": volume}, "bodies": [
            {"bbox": {"min": [0, 0, 0], "max": [10, 10, 10]}}, {"bbox": {"min": [5, -1, 0], "max": [hi_x, 5, 3]}}]}

    def test_the_box_is_the_union_of_the_bodies(self):
        self.assertEqual(cc.bbox(self.measure(1, 20)), [0, -1, 0, 20, 10, 10])

    def test_equal_measures_pass_and_a_longer_box_fails(self):
        self.assertEqual(cc.compare([self.measure(100, 20)], [self.measure(100, 20)], "x"), [])
        self.assertEqual(len(cc.compare([self.measure(100, 21)], [self.measure(100, 20)], "x")), 1)

    def test_cylinder_radii_are_compared(self):
        faces = lambda r: {"faces": [{"surface_type": "plane"}, {"surface_type": "cylinder", "cylinder": {"radius": r}}]}
        self.assertEqual(cc.radii(faces(3.3)), [3.3])
        m = self.measure(1, 20)
        self.assertEqual(len(cc.compare([m, faces(4)], [m, faces(3.3)], "x")), 1)

    def test_plain_numbers_as_the_plugin_reads_them(self):
        for yes in ("6.6", "10 mm", "90 deg", "-2", "1e3"):
            self.assertTrue(cc.plain(yes), yes)
        for no in ("w", "d3 * 2", "", "inf", "M6"):
            self.assertFalse(cc.plain(no), no)


class Table(unittest.TestCase):
    def test_one_row_per_case(self):
        t = cc.table([{"case": "01-box", "kind": "solid.box", "scanned": "yes", "applied": "yes", "follows": "yes"}])
        self.assertIn("| 01-box | solid.box | yes | yes | yes |  |", t)


if __name__ == "__main__":
    unittest.main()
