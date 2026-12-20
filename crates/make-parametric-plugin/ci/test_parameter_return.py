"""Tests of the three-way check of a dimension set back, without SolidCraft (CamCraftLabs#803). Original code."""
import contextlib
import copy
import io
import json
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import parameter_return as pr  # noqa: E402

GROUP = {"id": "g1", "name": "width", "expression": "20", "unit": "mm", "value": 20.0,
         "display": "20 mm", "members": [{"param": "d1", "expression": "20"}]}


class FakeRunner:
    """Answers as a SolidCraft whose sketch has one line: a typed length keeps its start, and a
    parameter moves both ends. `plugin_off` moves the plugin's line that much further."""

    def __init__(self, plugin_off=0.0, refuse=None):
        self.off, self.refuse = plugin_off, refuse

    def entry(self, name, params=None):
        return {"entry": name, "params": params or {}}

    def open_copy(self, source):
        return source, None

    def steps(self, design, steps):
        start, end, linked, off, out = 10.0, 30.0, False, 0.0, []
        for s in steps:
            if s.get("entry") == "scan":
                out.append({"groups": [GROUP]})
            elif s.get("entry") == "apply":
                linked, off = True, self.off
                out.append({})
            elif s["command"] == "parameters.add":
                if self.refuse:
                    return out, self.refuse
                out.append({})
            elif s["command"] == "parameters.change":
                (name, e), = s["params"]["changes"].items()
                if e == "width":
                    linked = True
                else:
                    new, old = (22.0 if "1.1" in e else 20.0), end - start
                    if linked and name == "width":
                        start, end = start - (new - old) / 2 - off, end + (new - old) / 2 - off
                    else:
                        end = start + new
                out.append({})
            elif s["command"] == "document.inspect":
                out.append({"timeline": [{"name": "S"}]})
            elif s["command"] == "inspect.measure":
                out.append({"body_count": 1, "total": {"volume_mm3": end - start, "area_mm2": 1.0},
                            "bodies": [{"bbox": {"min": [start, 0, 0], "max": [end, 1, 1]},
                                        "center_of_mass": [(start + end) / 2, 0.5, 0.5]}]})
            else:
                out.append({"points": [{"id": "a", "at": [start, 0.0]}, {"id": "b", "at": [end, 0.0]}]})
        return out, None


class ParameterReturn(unittest.TestCase):
    case = {"design": "x.json", "parameter": "d1", "sketch": 1}

    def test_a_difference_that_a_hand_made_parameter_has_too_is_solidcrafts(self):
        row = pr.check(FakeRunner(), "x", self.case)
        self.assertEqual(row["faults"], [])
        self.assertTrue(any("up: point a" in d for d in row["solidcraft"]), row["solidcraft"])
        self.assertEqual(row["routes"]["typed"]["up"]["points"]["a"], [10.0, 0.0])

    def test_a_difference_that_only_the_plugin_has_is_its_fault(self):
        row = pr.check(FakeRunner(plugin_off=0.5), "x", self.case)
        self.assertTrue(any(f.startswith("up: plugin, not as by hand") for f in row["faults"]))

    def test_a_route_that_does_not_run_fails(self):
        row = pr.check(FakeRunner(refuse="no such unit"), "x", self.case)
        self.assertEqual(row["faults"], ["by hand: no such unit"])
        with contextlib.redirect_stdout(io.StringIO()) as out:
            pr.show(row)
        self.assertNotIn("NOTE", out.getvalue())

    def test_a_feature_that_fails_in_one_route_only_is_seen(self):
        a = {"failing": {}, "unmeasured": [], "body_count": 1, "volume": 1.0, "area": 1.0,
             "box": None, "centres": [], "points": {}}
        b = copy.deepcopy(a)
        b["failing"] = {"Rib": "x"}
        self.assertEqual(pr.apart(a, b), ["Rib fails only in the second"])
        self.assertEqual(pr.apart(b, a), ["Rib fails only in the first"])
        self.assertEqual(pr.apart(a, a), [])

    def test_the_config_names_dimensions_that_are_there(self):
        with open(os.path.join(HERE, "parameter-return.json"), encoding="utf-8") as f:
            config = json.load(f)
        with open(os.path.join(HERE, "corpus.json"), encoding="utf-8") as f:
            expected = {e["design"] for e in json.load(f)["expected"]}
        for case in config["cases"]:
            if not case.get("own"):
                self.assertIn(case["design"], expected)
                continue
            with open(os.path.join(HERE, case["design"]), encoding="utf-8") as f:
                add = json.load(f)["commands"][0]["params"]
            self.assertEqual(add["feature"]["id"], case["sketch"])
            self.assertIn(case["parameter"], [p["name"] for p in add["params"]])


if __name__ == "__main__":
    unittest.main()
