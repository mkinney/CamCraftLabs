"""Tests of the corpus run's own logic, without SolidCraft (CamCraftLabs#742). Original code."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import corpus_check as cc  # noqa: E402
import corpus_compare as cmp  # noqa: E402
import corpus_report  # noqa: E402
import workshop_models  # noqa: E402


def part(volume, x=10.0, failing=None):
    return {"features": 1, "failing": failing or {}, "unmeasured": [], "body_count": 1,
            "volume": volume, "area": volume, "box": [0, 0, 0, x, 10, 10]}


def group(name="wall", expression="2", unit="mm", value=2.0, params=("d1", "d2")):
    return {"id": name, "name": name, "expression": expression, "unit": unit, "value": value,
            "display": expression, "members": [
                {"param": p, "expression": expression, "owner": "Shell1", "field": "Thickness"}
                for p in params]}


def looks(*volumes):
    """The replies of a change, an inspect and a measure for each volume."""
    out = []
    for v in volumes:
        body = {"bbox": {"min": [0, 0, 0], "max": [10, 10, 10]}}
        out += [{}, {"timeline": [], "sketches": []},
                {"body_count": 1, "bodies": [body], "total": {"volume_mm3": v, "area_mm2": v}}]
    return out


class FakeRunner:
    """Gives each call's prepared (results, error), and keeps the steps it was asked."""

    def __init__(self, replies):
        self.replies, self.asked = list(replies), []

    def late(self):
        return not self.replies

    def steps(self, _design, steps):
        self.asked.append(len(steps) // 6)
        return self.replies.pop(0)

    def entry(self, name, params=None):
        return {"entry": name, "params": params}


class State(unittest.TestCase):
    def test_failing_features_and_unsolved_sketches(self):
        doc = {"timeline": [{"name": "A"}, {"name": "B", "error": "bad"}],
               "sketches": [{"name": "S", "status": "solved"}, {"name": "T", "status": "failed"}]}
        s = cmp.state(doc, {"body_count": 0, "bodies": []})
        self.assertEqual(s["failing"], {"B": "bad", "T": "sketch failed"})
        self.assertIsNone(s["box"])

    def test_the_box_is_round_all_bodies(self):
        bodies = [{"bbox": {"min": [0, 0, 0], "max": [1, 1, 1]}},
                  {"bbox": {"min": [-5, 0, 0], "max": [0, 2, 1]}}, {"error": "x"}]
        self.assertEqual(cmp.box_of({"bodies": bodies}), [-5, 0, 0, 1, 2, 1])

    def test_rounding_is_no_difference(self):
        self.assertEqual(cmp.differs(part(1000.0), part(1000.0000001)), [])
        self.assertEqual(len(cmp.differs(part(1000.0), part(1001.0, x=11))), 3)


class Changes(unittest.TestCase):
    def test_a_length_takes_ten_percent_and_a_count_one_more(self):
        self.assertEqual(cmp.by_parameter(group(), True), {"wall": "(2) * 1.1"})
        n = group("n", "4", "", 4.0)
        self.assertEqual(cmp.by_parameter(n, True), {"n": "(4) + 1"})
        self.assertEqual(cmp.by_hand(n, True), {"d1": "(4) + 1", "d2": "(4) + 1"})
        self.assertEqual(cmp.by_hand(group(), False), {"d1": "2", "d2": "2"})

    def test_a_factor_is_no_count(self):
        self.assertFalse(cmp.is_count(group("f", "0.5", "", 0.5)))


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

    def test_the_same_size_in_another_place_is_listed(self):
        self.assertEqual(
            self.result(self.run_of(part(110.0, x=12)), self.run_of(part(110.0))), "moves")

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


class Moves(unittest.TestCase):
    base = cmp.state(*looks(100.0)[1:])

    def go(self, replies):
        run = FakeRunner(replies)
        groups = [group("a"), group("b"), group("c")]
        return cc.moves(run, "x.sc", self.base, groups, cmp.by_parameter), run.asked

    def test_all_in_one_run(self):
        done, asked = self.go([(looks(110.0, 100.0) * 3, None)])
        self.assertEqual((sorted(done), asked), (["a", "b", "c"], [3]))

    def test_an_error_names_its_group_and_the_rest_start_again(self):
        done, asked = self.go([(looks(110.0, 100.0), "refused"), (looks(110.0, 100.0), None)])
        self.assertEqual(asked, [3, 1])
        self.assertEqual(done["b"], {"error": "refused"})
        self.assertIn("back", done["c"])

    def test_a_part_that_did_not_return_does_not_spoil_the_next(self):
        done, asked = self.go([(looks(110.0, 104.0, 9.0, 9.0, 9.0, 9.0), None),
                               (looks(110.0, 100.0, 110.0, 100.0), None)])
        self.assertEqual(asked, [3, 2])
        self.assertEqual(done["b"]["up"]["volume"], 110.0)

    def test_after_no_answer_one_at_a_time(self):
        one = (looks(110.0, 100.0), None)
        done, asked = self.go([([], "no answer in 5 s"), one, ([], "no answer in 5 s"), one])
        self.assertEqual(asked, [3, 1, 1, 1])
        self.assertEqual(done["b"], {"error": "no answer in 5 s"})

    def test_groups_left_when_the_time_is_out_are_absent(self):
        done, _ = self.go([(looks(110.0, 100.0), "refused")])
        self.assertEqual(sorted(done), ["a", "b"])


class Apply(unittest.TestCase):
    base = cmp.state(*looks(100.0)[1:])

    def go(self, replies):
        return cc.apply_all(FakeRunner(replies), "x.sc", self.base, [group("a"), group("b")], "p", "c")

    def test_all_groups_at_once(self):
        good, bad, base, same = self.go([(looks(100.0), None)])
        self.assertEqual((len(good), bad, base, same), (2, [], self.base, None))

    def test_a_design_that_changes_when_retyped_is_not_the_plugin(self):
        good, bad, base, same = self.go([(looks(99.0), None), (looks(99.0), None)])
        self.assertEqual((len(good), bad, base["volume"]), (2, [], 99.0))
        self.assertIn("volume 100.0 -> 99.0", same)

    def test_a_change_that_retyping_does_not_make_is_a_failure(self):
        ok, off = (looks(100.0), None), (looks(99.0), None)
        good, bad, _, same = self.go([off, ok, ok, off, ok])
        self.assertEqual(([g["id"] for g in good], same), (["a"], None))
        self.assertEqual([g["id"] for g, _ in bad], ["b"])

    def test_many_inputs_take_more_changes(self):
        steps = cc.change_steps({f"d{k}": "1" for k in range(1001)})
        self.assertEqual([len(s["params"]["changes"]) for s in steps], [500, 500, 1])


class Report(unittest.TestCase):
    def test_results_and_table(self):
        rows = [{"design": "a/plate.sc", "inputs": 3, "groups": 2, "ticked": 1, "applied": 2,
                 "returns": 2, "changed": {"ok": 1, "no effect": 1}, "failures": []},
                {"design": "b/plate.sc", "not_opened": "bad | file", "failures": []},
                {"design": "c.sc", "inputs": 0, "groups": 0, "ticked": 0, "failures": []},
                {"design": "d.sc", "inputs": 1, "groups": 1, "ticked": 0, "not_run": 1, "failures": [],
                 "failing_before": {"Fillet1": "lost"}}]
        for r in rows:
            r["result"] = cmp.design_result(r)
        self.assertEqual([r["result"] for r in rows], ["pass", "not opened", "nothing", "incomplete"])
        text = corpus_report.markdown({"repository": "r", "commit": "0123456789", "designs": rows,
                                       "solidcraft_cli": "cli", "totals": corpus_report.totals(rows)})
        self.assertIn("| a/plate | 3 | 2 (1) | 2 | yes | 2/2 | 2/2 | pass |", text)
        self.assertIn("bad \\| file", text)
        self.assertIn("| d | Fillet1 | lost |", text)


class Workshop(unittest.TestCase):
    def test_only_models_with_their_licences(self):
        index = {"items": [{"kind": "model", "id": "b", "licence": "CC-BY-NC-4.0"},
                           {"kind": "plugin", "id": "p", "licence": "MIT"},
                           {"kind": "model", "id": "a", "licence": "CC-BY-4.0"}]}
        self.assertEqual(workshop_models.models(index),
                         [{"id": "a", "licence": "CC-BY-4.0", "open": True},
                          {"id": "b", "licence": "CC-BY-NC-4.0", "open": False}])


if __name__ == "__main__":
    unittest.main()
