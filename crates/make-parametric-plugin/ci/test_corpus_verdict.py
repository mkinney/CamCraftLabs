"""Tests of the corpus run's verdict on one parameter, without SolidCraft (CamCraftLabs#742). Original code."""
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import corpus_compare as cmp  # noqa: E402


def part(volume, x=10.0, failing=None, centre=(5, 5, 5)):
    return {"features": 1, "failing": failing or {}, "unmeasured": [], "body_count": 1,
            "volume": volume, "area": volume, "box": [0, 0, 0, x, 10, 10],
            "centres": [list(centre)]}


class Verdict(unittest.TestCase):
    base = part(100.0)

    def run_of(self, up, back=None):
        return {"up": up, "back": back or self.base}

    def result(self, mine, hand):
        return cmp.verdict(self.base, mine, hand)[0]

    def test_follows_and_returns(self):
        self.assertEqual(self.result(self.run_of(part(110.0)), self.run_of(part(110.0))), "ok")
        same = self.run_of(self.base)
        self.assertEqual(self.result(same, same), "no effect")

    def test_another_size_than_by_hand_fails(self):
        self.assertEqual(self.result(self.run_of(part(105.0)), self.run_of(part(110.0))), "fail")

    def test_the_same_size_in_another_place_is_listed_for_a_sketch_and_else_fails(self):
        mine, hand = self.run_of(part(110.0, centre=(6, 5, 5))), self.run_of(part(110.0))
        self.assertEqual(cmp.verdict(self.base, mine, hand, sketch=True)[0], "moves")
        self.assertEqual(self.result(mine, hand), "fail")

    def test_a_parameter_that_does_nothing_when_the_typed_number_moves_a_hole_fails(self):
        nothing, hand = self.run_of(self.base), self.run_of(part(100.0, centre=(6, 5, 5)))
        for sketch in (False, True):
            self.assertEqual(cmp.verdict(self.base, nothing, hand, sketch)[0], "fail")

    def test_a_feature_that_breaks_both_ways_is_a_limit(self):
        broken = self.run_of(part(90.0, failing={"Fillet1": "too big"}))
        self.assertEqual(self.result(broken, broken), "limit")
        self.assertEqual(self.result(broken, self.run_of(part(110.0))), "fail")

    def test_not_returning_fails_only_when_the_hand_edit_returns(self):
        stuck = self.run_of(part(110.0), part(101.0))
        self.assertEqual(self.result(stuck, self.run_of(part(110.0))), "fail")
        self.assertEqual(self.result(stuck, stuck), "limit")

    def test_a_refused_change(self):
        no = {"error": "refused"}
        self.assertEqual(self.result(no, no), "limit")
        self.assertEqual(self.result(no, self.run_of(part(110.0))), "fail")
        self.assertEqual(self.result(self.run_of(part(110.0)), no), "fail")

    def test_both_refused_for_different_reasons_fails(self):
        def refused(why, step):
            return {"error": json.dumps({"command": "parameters.change", "error": why, "step": step})}
        conflict = refused("constraints conflict", 1)
        self.assertEqual(self.result(refused("unknown parameter wall", 1), conflict), "fail")
        # The place in the script is no part of the reason.
        self.assertEqual(self.result(refused("constraints conflict", 19), conflict), "limit")

    def test_a_refusal_that_also_names_the_plugins_parameters_is_the_same_refusal(self):
        # The words of SolidCraft 0.78.0 (CamCraftLabs#1605).
        def refused(one, two, by="is already set by"):
            return {"error": json.dumps({"command": "parameters.change", "step": 1, "error":
                    f"sketch `S`: its constraints would conflict (k1, k4): {one} {by} {two}"})}
        names = cmp.names_of([{"name": "angle", "members": [{"param": "d1"}]},
                              {"name": "dim", "members": [{"param": "d4"}, {"param": "d6"}]}])
        self.assertEqual(names, {"d1": "angle", "d4": "dim", "d6": "dim"})
        hand = refused("`d1`", "`d4`")
        mine = refused("`d1` (`angle`)", "`d4` (`dim`)")

        def result(a, b=hand):
            return cmp.verdict(self.base, a, b, names=names)[0]
        self.assertEqual(result(mine), "limit")
        up = {"up": part(110.0)}
        self.assertEqual(result({**up, **mine}, {**up, **hand}), "limit")
        # Another reason, another dimension, and a name that the plugin did not give to it.
        self.assertEqual(result(refused("`d1` (`angle`)", "`d4` (`dim`)", "is not set by")), "fail")
        self.assertEqual(result(refused("`d1` (`angle`)", "`d6` (`dim`)")), "fail")
        self.assertEqual(result(refused("`d1` (`dim`)", "`d4` (`dim`)")), "fail")
        self.assertEqual(result(refused("`d1` (`angle`)", "`d4` (`other`)")), "fail")
        self.assertEqual(result({**up, **refused("`d1` (`dim`)", "`d4`")}, {**up, **hand}), "fail")

    def test_the_same_broken_feature_with_another_part_fails(self):
        def broken(volume, x=10.0, centre=(5, 5, 5)):
            return self.run_of(part(volume, x, {"Fillet1": "too big"}, centre))
        self.assertEqual(self.result(broken(500.0, 50.0), broken(90.0)), "fail")
        self.assertEqual(self.result(broken(100.0), broken(90.0)), "fail")
        # The same size in another place: as without a broken feature.
        moved = broken(90.0, centre=(6, 5, 5))
        self.assertEqual(self.result(moved, broken(90.0)), "fail")
        result, why = cmp.verdict(self.base, moved, broken(90.0), sketch=True)
        self.assertEqual((result, why[-1]), ("moves", "Fillet1: too big"))

    def test_both_not_returning_to_different_parts_fails(self):
        def stuck(back):
            return self.run_of(part(110.0), back)
        result, why = cmp.verdict(self.base, stuck(part(900.0)), stuck(part(101.0)))
        self.assertEqual(result, "fail")
        # The report has both ends.
        self.assertIn("does not return, and not as typed by hand: volume 101.0 -> 900.0", why)
        self.assertIn("typed by hand it does not return either: volume 100.0 -> 101.0", why)
        self.assertEqual(self.result(stuck(part(101.0, failing={"A": "x"})), stuck(part(101.0))), "fail")
        self.assertEqual(self.result(stuck(part(101.0, centre=(6, 5, 5))), stuck(part(101.0))), "fail")
        self.assertEqual(self.result({"up": part(110.0), "error": "x"}, stuck(part(101.0))), "fail")
        self.assertEqual(self.result({"up": part(110.0), "error": "x"},
                                     {"up": part(110.0), "error": "y"}), "fail")
        self.assertEqual(self.result({"up": part(110.0), "error": "x"},
                                     {"up": part(110.0), "error": "x"}), "limit")


if __name__ == "__main__":
    unittest.main()
