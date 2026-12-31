"""Tests of at_once_check.py. Original code."""
import json
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import at_once_check  # noqa: E402
from at_once_check import at_once  # noqa: E402


class AtOnceCheck(unittest.TestCase):
    def test_every_part_is_checked_with_and_without_settings(self):
        jobs = at_once.jobs(at_once_check.MOLDABILITY)
        self.assertEqual(len(jobs), 40)
        self.assertEqual(len({json.dumps(j) for j in jobs}), 2 * len(at_once_check.DESIGNS))
        # Eight runs at a time are of four designs, so a part that is mixed up is seen.
        self.assertEqual(len({json.dumps(j) for j in jobs[:at_once.AT_ONCE]}), at_once.AT_ONCE)

    def test_the_parts_are_there(self):
        for d in at_once_check.DESIGNS:
            path = os.path.join(HERE, "..", "..", "..", "tools", "mold-parts", f"{d}.json")
            self.assertTrue(os.path.exists(path), d)


if __name__ == "__main__":
    unittest.main()
