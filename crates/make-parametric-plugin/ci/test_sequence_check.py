"""Tests of sequence_check.py's own logic, without SolidCraft (CamCraftLabs#742). Original code."""
import os
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sequence_check as sc  # noqa: E402

SCAN = {"result": {"groups": [
    {"id": "g1", "name": "m6_clearance", "members": [{"param": "d7"}, {"param": "d9"}]},
    {"id": "g5", "name": "pocket_depth", "members": [{"param": "d30"}]},
]}}


class Resolve(unittest.TestCase):
    def test_a_group_reference_is_its_id_and_a_param_reference_its_first_input(self):
        step = {"entry": "tick", "params": {"row": {"$group": {"step": 1, "name": "pocket_depth"}},
                                            "name": {"$param": {"step": 1, "name": "m6_clearance"}}}}
        self.assertEqual(sc.resolve(step, [SCAN]),
                         {"entry": "tick", "params": {"row": "g5", "name": "d7"}})

    def test_a_reference_to_a_step_not_run_is_none(self):
        self.assertIsNone(sc.resolve({"row": {"$group": {"step": 2, "name": "x"}}}, [SCAN]))

    def test_an_unknown_group_is_an_error(self):
        with self.assertRaises(ValueError):
            sc.resolve({"$group": {"step": 1, "name": "nothing"}}, [SCAN])

    def test_null_values_stay(self):
        self.assertEqual(sc.resolve({"value": None, "row": "g1"}, []), {"value": None, "row": "g1"})


class Measure(unittest.TestCase):
    def test_same_volume_within_the_tolerance(self):
        a = {"body_count": 1, "total": {"volume_mm3": 58000.0}}
        self.assertEqual(sc.same_measure(a, {"body_count": 1, "total": {"volume_mm3": 58000.00001}}), [])

    def test_another_volume_or_body_count_differs(self):
        a = {"body_count": 1, "total": {"volume_mm3": 58000.0}}
        self.assertEqual(len(sc.same_measure(a, {"body_count": 2, "total": {"volume_mm3": 57000.0}})), 2)
        self.assertEqual(len(sc.same_measure(a, {"body_count": 1})), 1)

    def test_extra_checks_compare_with_the_reference_and_count(self):
        class Refs:
            def measure(self, name):
                return {"body_count": 1, "total": {"volume_mm3": 1.0 if name == "a.sc" else 2.0}}
        steps = [{"command": "inspect.measure", "same_as": "a.sc"},
                 {"command": "inspect.measure", "same_as": "b.sc"},
                 {"command": "parameters.list", "expect_count": {"min": 3}}]
        results = [{"body_count": 1, "total": {"volume_mm3": 1.0}}] * 2 + [{"count": 2}]
        fails = sc.extra_checks(steps, results, Refs())
        self.assertEqual(len(fails), 2)
        self.assertIn("like b.sc", fails[0])
        self.assertIn("count 2 < 3", fails[1])


class Progress(unittest.TestCase):
    """A step that refers to its own or a later result stops the sequence instead of replaying."""

    def run_fake(self, steps):
        runs = []

        def run_steps(sc_, script, design, scratch, n, approval, plugin_id):
            runs.append(len(script))
            if len(runs) > 5:
                raise AssertionError("the runner replays the same steps")
            return [SCAN] * len(script), None

        saved = (sc.plugin_sequences.script, sc.plugin_sequences.run_steps)
        sc.plugin_sequences.script = lambda resolved, installed, approval: list(resolved)
        sc.plugin_sequences.run_steps = run_steps
        try:
            return sc.sequence({"design": "plate.sc", "steps": steps}, "sc", None, None, "d", "s", None)
        finally:
            sc.plugin_sequences.script, sc.plugin_sequences.run_steps = saved

    def test_a_step_that_refers_to_itself_fails_without_replaying(self):
        steps = [{"entry": "scan"},
                 {"entry": "tick", "params": {"row": {"$group": {"step": 2, "name": "pocket_depth"}}}}]
        fails = self.run_fake(steps)
        self.assertEqual(len(fails), 1)
        self.assertIn("step 2 refers to", fails[0])


class Zip(unittest.TestCase):
    def test_the_zip_holds_the_manifest_the_component_and_the_icon_only(self):
        with tempfile.TemporaryDirectory() as d:
            pkg = os.path.join(d, "pkg")
            os.makedirs(os.path.join(pkg, "tests"))
            os.makedirs(os.path.join(pkg, "icons"))
            for name in ("plugin.json", "make-parametric.wasm", "icons/make-parametric.svg",
                         "tests/case.json"):
                with open(os.path.join(pkg, name), "w", encoding="utf-8") as f:
                    f.write("{}")
            with zipfile.ZipFile(sc.make_zip(pkg, os.path.join(d, "out"))) as z:
                self.assertEqual(sorted(z.namelist()), ["icons/make-parametric.svg", "make-parametric.wasm", "plugin.json"])


if __name__ == "__main__":
    unittest.main()
