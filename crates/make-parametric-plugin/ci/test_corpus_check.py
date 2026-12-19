"""Tests of the corpus run's own logic, without SolidCraft (CamCraftLabs#742). Original code."""
import contextlib
import io
import json
import os
import sys
import tempfile
import time
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import corpus_check as cc  # noqa: E402
import corpus_compare as cmp  # noqa: E402
import corpus_report  # noqa: E402
import workshop_models  # noqa: E402


def part(volume, x=10.0, failing=None, centre=(5, 5, 5)):
    return {"features": 1, "failing": failing or {}, "unmeasured": [], "body_count": 1,
            "volume": volume, "area": volume, "box": [0, 0, 0, x, 10, 10],
            "centres": [list(centre)]}


def group(name="wall", expression="2", unit="mm", value=2.0, params=("d1", "d2")):
    return {"id": name, "name": name, "expression": expression, "unit": unit, "value": value,
            "display": expression, "members": [
                {"param": p, "expression": expression, "owner": "Shell1", "field": "Thickness",
                 "sketch": False}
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
    """Gives each call's prepared (results, error), and keeps the steps it was asked. With none
    left, the time is out."""
    folder = "scratch"

    def __init__(self, replies):
        self.replies, self.asked = list(replies), []

    def entry(self, name, params=None):
        return {"command": "plugin.run", "params": {"entry": name, "params": params or {}}}

    def clean(self, text):
        return str(text)

    def open_copy(self, _source):
        return "original.sc", None

    def steps(self, _design, steps):
        if not self.replies:
            raise cc.OutOfTime
        self.asked.append(len(steps) // 6)
        return self.replies.pop(0)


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


    def test_a_body_that_moves_inside_the_same_box_differs(self):
        measure = {"body_count": 1, "total": {"volume_mm3": 9, "area_mm2": 9}, "bodies": [
            {"center_of_mass": [5, 5, 5], "bbox": {"min": [0, 0, 0], "max": [10, 10, 10]}}]}
        a = cmp.state({}, measure)
        measure["bodies"][0]["center_of_mass"] = [5.1, 5, 5]
        b = cmp.state({}, measure)
        self.assertEqual(cmp.differs(a, b), ["centre of mass [5, 5, 5] -> [5.1, 5, 5]"])
        self.assertFalse(cmp.same_state(a, b))
        measure["bodies"][0]["center_of_mass"] = None
        self.assertEqual(len(cmp.differs(a, cmp.state({}, measure))), 1)


class Changes(unittest.TestCase):
    def test_more_inputs_than_solidcraft_takes_at_once_are_set_in_parts(self):
        steps = cc.change({f"d{k}": "1" for k in range(1001)})
        self.assertEqual([len(s["params"]["changes"]) for s in steps], [500, 500, 1])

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


def after(volume, error=None):
    """The replies of an Apply, or of the numbers typed again, and the two looks."""
    return looks(volume), error


class ApplyAll(unittest.TestCase):
    base = cmp.state(*looks(100.0)[1:])

    def go(self, *replies):
        run = FakeRunner(replies)
        groups = [group("a"), group("b"), group("c")]
        out = cc.apply_all(run, "x.sc", self.base, groups, "y.sc", "control.sc")
        self.out = out
        names = [g["name"] for g in out["good"]], [g["name"] for g in out["untried"]]
        return *names, *[[(g and g["name"], w) for g, w in out[k]] for k in ("bad", "limits")]

    def test_all_at_once(self):
        self.assertEqual(self.go(after(100.0)), (["a", "b", "c"], [], [], []))

    def test_the_group_at_fault_is_named_and_the_others_go_on(self):
        good, untried, bad, limits = self.go(
            ([], "refused"), after(100.0), ([], "b is refused"), after(100.0), after(100.0))
        self.assertEqual((good, untried, bad, limits), (["a", "c"], [], [("b", "b is refused")], []))

    def test_two_groups_that_only_fail_together_are_reported(self):
        # b and c are good without each other: c is the one that fails beside b.
        good, _, bad, _ = self.go(after(90.0), after(100.0), after(100.0), after(100.0), after(90.0),
                                  after(100.0), after(100.0))
        self.assertEqual((good, [g for g, _ in bad]), (["a", "b"], ["c"]))

    def test_a_failure_only_of_all_at_once_is_a_failure(self):
        good, _, bad, _ = self.go(([], "too many"), *[after(100.0)] * 4)
        self.assertEqual((good, bad), (["a", "b", "c"], [(None, "too many")]))

    def test_a_change_that_typing_the_same_numbers_again_makes_too_is_a_limit(self):
        good, _, bad, limits = self.go(after(90.0), after(90.0))
        self.assertEqual((good, bad, [g for g, _ in limits]), (["a", "b", "c"], [], [None]))
        # What follows is compared with the design with the numbers typed again.
        self.assertEqual((self.out["base"]["volume"], self.out["control"]), (90.0, "control.sc"))

    def test_the_same_for_one_group_when_all_at_once_differ(self):
        good, _, bad, limits = self.go(after(80.0), after(90.0), after(100.0), after(90.0),
                                       after(90.0), after(100.0), after(100.0))
        self.assertEqual((good, bad, [g for g, _ in limits]), (["a", "c"], [], ["b"]))
        self.assertEqual((self.out["base"], self.out["control"]), (self.base, None))

    def test_the_control_does_not_excuse_a_part_that_only_the_plugin_moves(self):
        moved = looks(90.0)
        moved[2]["bodies"][0]["center_of_mass"] = [9, 5, 5]
        typed = looks(90.0)
        typed[2]["bodies"][0]["center_of_mass"] = [5, 5, 5]
        good, _, bad, limits = self.go((moved, None), (typed, None), *[([], "refused")] * 3)
        self.assertEqual((good, limits, len(bad)), ([], [], 3))

    def test_the_groups_the_time_does_not_allow_are_counted(self):
        good, untried, bad, _ = self.go(([], "refused"), ([], "a is refused"))
        self.assertEqual((good, untried, bad), ([], ["b", "c"], [("a", "a is refused")]))
        good, untried, bad, _ = self.go(([], "refused"), after(100.0))
        self.assertEqual((good, untried, bad), ([], ["a", "b", "c"], [(None, "refused")]))
        self.assertEqual(self.go(), ([], ["a", "b", "c"], [], []))


class Run(unittest.TestCase):
    """The whole run with SolidCraft faked: what makes it fail, and what it leaves behind."""

    def go(self, checks, expected=(), seconds_total=60):
        """`checks`: {design: what check() does to its row}. Returns (exit code, report)."""
        def check(_run, source, row):
            checks[os.path.basename(source)](row)
        with tempfile.TemporaryDirectory() as d:
            repo, out = os.path.join(d, "repo"), os.path.join(d, "out")
            os.makedirs(repo)
            for name in checks:
                with open(os.path.join(repo, name), "w", encoding="utf-8"):
                    pass
            config = os.path.join(d, "config.json")
            with open(config, "w", encoding="utf-8") as f:
                json.dump({"repository": "r", "commit": "0123456789", "designs": ["*.sc"],
                           "expected_count": len(checks), "seconds_per_run": 5, "seconds_per_design": 5,
                           "seconds_total": seconds_total, "expected": list(expected)}, f)
            with mock.patch.object(cc, "check", check), \
                    mock.patch.object(cc.sequence_check, "make_zip", return_value="z"), \
                    mock.patch.object(cc.sequence_check, "install", return_value=([], "p", "a", [])), \
                    mock.patch.object(cc.plugin_ci, "run", return_value="cli"), \
                    contextlib.redirect_stdout(io.StringIO()):
                code = cc.main(["x", "--config", config, "--solidcraft-repo", repo, "--package", d,
                                "--solidcraft", "s", "--scratch", os.path.join(d, "s"), "--out", out])
            with open(os.path.join(out, "corpus.json"), encoding="utf-8") as f:
                return code, json.load(f)

    @staticmethod
    def good(row):
        row.update(inputs=1, groups=1, ticked=1, applied=1)

    @staticmethod
    def closed(row):
        row["not_opened"] = "bad shell"

    @staticmethod
    def left(row):
        row.update(inputs=9, groups=9, ticked=9, applied=3, not_run=6)

    def test_a_design_not_opened_or_not_run_fails_unless_it_is_expected(self):
        self.assertEqual(self.go({"a.sc": self.good})[0], 0)
        self.assertEqual(self.go({"a.sc": self.closed})[0], 1)
        self.assertEqual(self.go({"a.sc": self.left})[0], 1)
        shell = {"design": "a.sc", "result": "not opened", "because": "shell"}
        self.assertEqual(self.go({"a.sc": self.closed}, [shell])[0], 0)
        self.assertEqual(self.go({"a.sc": self.closed}, [{**shell, "because": "fillet"}])[0], 1)
        self.assertEqual(self.go({"a.sc": self.left}, [shell])[0], 1)
        many = {"design": "a.sc", "result": "incomplete", "because": "groups not run"}
        self.assertEqual(self.go({"a.sc": self.left}, [{**many, "applied": 3}])[0], 0)
        self.assertEqual(self.go({"a.sc": self.left}, [{**many, "applied": 4}])[0], 1)

    def test_a_reply_of_another_shape_fails_its_design_and_the_others_are_reported(self):
        code, report = self.go({"a.sc": lambda row: [].get("x"), "b.sc": self.good})
        self.assertEqual(code, 1)
        self.assertEqual([r["result"] for r in report["designs"]], ["fail", "pass"])
        self.assertIn("AttributeError", report["designs"][0]["failures"][0]["why"])

    def test_the_report_is_written_after_each_design(self):
        seen = []
        write = corpus_report.write
        with mock.patch.object(corpus_report, "write",
                               lambda r, out: (seen.append(len(r["designs"])), write(r, out))):
            self.go({"a.sc": self.good, "b.sc": self.good, "c.sc": self.good})
        self.assertEqual(seen, [1, 2, 3])

    def test_no_program_starts_after_the_time_and_the_row_says_so(self):
        with tempfile.TemporaryDirectory() as d:
            run = cc.Runner(["false"], "p", "a", d, 5, time.monotonic() - 1)
            with self.assertRaises(cc.OutOfTime), mock.patch.object(cc.subprocess, "run") as started:
                run.call([])
            started.assert_not_called()
            with contextlib.redirect_stdout(io.StringIO()):
                row = cc.timed(run, "a.sc", "a.sc")
        self.assertEqual(row["result"], "incomplete")

    def test_a_program_is_stopped_at_the_end_of_the_time(self):
        with tempfile.TemporaryDirectory() as d:
            run = cc.Runner([sys.executable, "-c", "import time; time.sleep(30)"], "p", "a", d, 60,
                            time.monotonic() + 0.3)
            with self.assertRaises(cc.OutOfTime):
                run.call([])
            run = cc.Runner(run.sc, "p", "a", d, 0.3, time.monotonic() + 60)
            self.assertEqual(run.call([])[1], "no answer in 0.3 s")

    def test_the_config_names_its_exclusions_in_full(self):
        path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "corpus.json")
        with open(path, encoding="utf-8") as f:
            config = json.load(f)
        for e in config["expected"]:
            self.assertTrue(e["because"] and e["why"], e["design"])
            self.assertIn(e["result"], ("not opened", "incomplete", "fail"))
        # The job stops at 180 minutes: its other steps need some of them.
        self.assertLessEqual(config["seconds_total"], 160 * 60)


class Report(unittest.TestCase):
    def test_a_report_of_a_part_of_the_designs_says_so(self):
        report = {"repository": "r", "commit": "0", "solidcraft_cli": "c", "designs": [],
                  "expected_count": 2, "totals": corpus_report.totals([])}
        self.assertIn("Not finished: 0 of 2 designs", corpus_report.markdown(report))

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
