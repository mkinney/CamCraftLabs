"""Tests of large_scan_check.py's own logic, without SolidCraft (CamCraftLabs#797). Original code."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import large_scan_check as ls  # noqa: E402


def reply(name, fuel, owner=ls.OWNER):
    return {"result": {"groups": [
        {"name": "other", "members": [{"owner": "Block", "field": "Length"}]},
        {"name": name, "members": [{"owner": owner, "field": "Length"}]}]},
        "usage": {"fuel_consumed": fuel}}


class Check(unittest.TestCase):
    TAKEN = set(ls.numbered("long"))

    def test_the_taken_names_are_the_name_and_2_to_999(self):
        self.assertEqual(len(self.TAKEN), 999)
        self.assertTrue({"long", "long_2", "long_999"} <= self.TAKEN)

    def test_a_new_name_over_the_default_fuel_passes(self):
        self.assertEqual(ls.check(reply("lon_1000", 49_000_000), self.TAKEN), [])

    def test_a_taken_or_missing_name_fails(self):
        self.assertIn("is taken", ls.check(reply("long_7", 49_000_000), self.TAKEN)[0])
        self.assertIn("does not list", ls.check(reply("x", 49_000_000, "Block"), self.TAKEN)[0])

    def test_a_scan_within_the_default_fuel_or_without_usage_fails(self):
        self.assertIn("tests no limit", ls.check(reply("x", 9_000_000), self.TAKEN)[0])
        self.assertIn("no usage", ls.check({"result": reply("x", 1)["result"]}, self.TAKEN)[0])


if __name__ == "__main__":
    unittest.main()
