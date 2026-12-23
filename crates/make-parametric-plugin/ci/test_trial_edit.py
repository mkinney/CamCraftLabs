"""Tests of trial_edit.py and of the pairs that use it, without SolidCraft (CamCraftLabs#1116).
Original code. The numbers are those of the 40 x 24 x 10 plate in replay/."""
import contextlib
import copy
import io
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import step_replay_check as rc  # noqa: E402
import trial_edit as te  # noqa: E402

PAIRS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "trial-edits.json")
CORNER_EDIT = {
    "edit": {"command": "timeline.edit", "params": {"feature": "Corner", "set": {"radius": 5}}},
    "holds": ["envelope", {"through": [12, 12, 0], "radius": 3}],
    "gives": [{"through": [35, 19, 0], "radius": 5}],
}


def cylinder(x, y, radius, area, axis=(0.0, 0.0, 1.0)):
    return {"area": area, "cylinder": {"origin": [x, y, -0.5], "axis": list(axis), "radius": radius}}


def measured(length, *faces):
    """The answers of inspect.measure and model.faces for one body, `Part`."""
    box = {"min": [0.0, 0.0, 0.0], "max": [length, 24.0, 10.0]}
    return [{"bodies": [{"name": "Part", "bbox": box}]},
            {"body": "Part", "faces": [{"area": 240.0}, *faces]}]


BORE = cylinder(12.0, 12.0, 3.0, 188.496)
BEFORE = measured(40.0, cylinder(37.0, 21.0, 3.0, 47.124), BORE)
R5 = cylinder(35.0, 19.0, 5.0, 78.540)


def compared(volume=9297.942496, faces=8, box=0.0, identical=False):
    """One inspect.compare answer against the plate's STEP."""
    return {"a": {"name": "replay__Part", "volume_mm3": volume, "area_mm2": 3315.207948, "faces": faces},
            "b": {"name": "Part", "volume_mm3": 9297.942496, "area_mm2": 3315.207948, "faces": 8},
            "difference": {"volume_mm3": 9297.942496 - volume, "volume_percent": 0.0,
                           "bbox_min": [0.0, 0.0, 0.0], "bbox_max": [box, 0.0, 0.0]},
            "identical": identical, "verdict": "identical" if identical else "2 regions differ"}


class Edits(unittest.TestCase):
    def fails(self, after, before=None, reply=None, edit=None):
        return te.edit_fails(edit or CORNER_EDIT, before or BEFORE, reply or {}, after)

    def test_a_right_edit_holds(self):
        self.assertEqual(self.fails(measured(40.0, R5, BORE)), ([], []))

    def test_a_changed_envelope_fails(self):
        broken, spec = self.fails(measured(42.0, R5, BORE))
        self.assertEqual((len(broken), spec), (1, []))
        self.assertIn("envelope", broken[0])

    def test_a_moved_resized_tilted_or_shorter_bore_fails(self):
        for name, bore in {"moved": cylinder(16.0, 12.0, 3.0, 188.496),
                           "resized": cylinder(12.0, 12.0, 3.5, 188.496),
                           "tilted": cylinder(12.0, 12.0, 3.0, 188.496, (0.0, 0.6, 0.8)),
                           "shorter": cylinder(12.0, 12.0, 3.0, 94.248)}.items():
            with self.subTest(name):
                broken, spec = self.fails(measured(40.0, R5, bore))
                self.assertEqual((len(broken), spec), (1, []), broken)
                self.assertIn("R3", broken[0])

    def test_a_reversed_axis_and_a_split_face_are_the_same_bore(self):
        halves = [cylinder(12.0, 12.0, 3.0, 94.248, (0.0, 0.0, -1.0)), cylinder(12.0, 12.0, 3.0, 94.248)]
        self.assertEqual(self.fails(measured(40.0, R5, *halves)), ([], []))

    def test_an_edit_that_changes_nothing_fails(self):
        broken, _ = self.fails(BEFORE)
        self.assertEqual(broken, ["the edit did not give a cylinder R5 through [35, 19, 0]"])

    def test_a_feature_that_no_longer_builds_fails(self):
        after = measured(40.0, R5, BORE)
        for key in ("failing", "errors"):
            broken, _ = self.fails(after, reply={key: [{"feature": "Bore", "error": "no face"}]})
            self.assertEqual(broken, ["Bore no longer builds: no face"])

    def test_a_lost_body_fails(self):
        after = measured(40.0, R5, BORE)
        after[0]["bodies"][0]["name"] = "Other"
        self.assertIn("bodies ['Part'] became ['Other']", self.fails(after)[0])

    def test_a_hold_that_is_not_in_the_part_is_a_mistake_of_the_pairs_file(self):
        edit = dict(CORNER_EDIT, holds=[{"through": [20, 12, 0], "radius": 3}])
        broken, spec = self.fails(measured(40.0, R5, BORE), edit=edit)
        self.assertEqual((broken, len(spec)), ([], 1))
        edit = dict(CORNER_EDIT, gives=[{"through": [37, 21, 0], "radius": 3}])
        self.assertEqual(len(self.fails(measured(40.0, R5, BORE), edit=edit)[1]), 1)


class WrongShape(unittest.TestCase):
    def test_the_same_sizes_and_a_refusal_is_what_it_must_give(self):
        self.assertEqual(te.wrong_shape_fails([compared()], ["Part"], ["Part: 2 regions differ"]), [])

    def test_a_wrong_tree_that_passes_fails_the_run(self):
        fails = te.wrong_shape_fails([compared(identical=True)], ["Part"], [])
        self.assertEqual(fails, ["wrong on purpose, but the comparison passed it"])

    def test_a_tree_that_a_size_check_already_sees_is_no_such_case(self):
        for other in (compared(volume=9297.0), compared(faces=9), compared(box=0.1)):
            self.assertEqual(len(te.wrong_shape_fails([other], ["Part"], ["differs"])), 1)
        self.assertEqual(te.wrong_shape_fails([], ["Part"], ["Part: no inspect.compare result"]),
                         ["wrong on purpose, but not the same size as the STEP: Part: no inspect.compare result"])


class PairsFile(unittest.TestCase):
    def test_the_committed_pairs_are_read_with_their_edits(self):
        pairs = rc.load_pairs(PAIRS)
        self.assertEqual([e.get("expect", "right") for _, _, e in pairs],
                         ["right", "wrong_shape", "wrong_on_edit"])
        for step, script, _ in pairs:
            self.assertTrue(os.path.isfile(step), step)
            self.assertTrue(rc.commands_of(script))

    def test_a_mistake_in_a_pair_is_refused(self):
        two_fields = copy.deepcopy(CORNER_EDIT)
        two_fields["edit"]["params"]["set"]["edges"] = []
        other_command = dict(CORNER_EDIT, edit={"command": "body.delete", "params": {}})
        for extra in ({"edit": [CORNER_EDIT]}, {"expect": "wrong"}, {"edits": {}}, {"edits": [{}]},
                      {"expect": "wrong_on_edit"}, {"expect": "wrong_shape", "edits": [CORNER_EDIT]},
                      {"edits": [two_fields]}, {"edits": [other_command]},
                      {"edits": [dict(CORNER_EDIT, holds=[])]}, {"edits": [dict(CORNER_EDIT, gives=[])]},
                      {"edits": [dict(CORNER_EDIT, holds=["box"])]},
                      {"edits": [dict(CORNER_EDIT, gives=[{"through": [1, 2], "radius": 3}])]},
                      {"edits": [dict(CORNER_EDIT, gives=[{"through": [1, 2, 3], "radius": 0}])]}):
            with self.subTest(extra), tempfile.TemporaryDirectory() as d:
                path = os.path.join(d, "pairs.json")
                with open(path, "w", encoding="utf-8") as f:
                    json.dump([{"step": "a.step", "script": "a.json", **extra}], f)
                with self.assertRaises(rc.CheckError) as e:
                    rc.load_pairs(path)
                self.assertIn("pair 0", str(e.exception))


class Run(unittest.TestCase):
    """main() against a stubbed solidcraft-cli that answers for the plate."""

    def run_main(self, entry, compare, after=None):
        def fake_run(cmd, what):
            payload = {"measure": {"bodies": [{"name": "Part"}]},
                       "measure-imported": {"bodies": [{"name": "replay__Part"}, {"name": "Part"}]},
                       "compare": [compare]}.get(what)
            if what.startswith("edit "):
                payload = [{}, *BEFORE, {}, *after]
            if payload is not None:
                with open(cmd[cmd.index("--json-out") + 1], "w", encoding="utf-8") as f:
                    json.dump(payload, f)

        with tempfile.TemporaryDirectory() as d:
            for name, data in (("a.step", ""), ("a.json", {"commands": [{"command": "solid.box"}]}),
                               ("pairs.json", [{"step": "a.step", "script": "a.json", **entry}])):
                with open(os.path.join(d, name), "w", encoding="utf-8") as f:
                    json.dump(data, f)
            real, rc.run_quiet = rc.run_quiet, fake_run
            out = io.StringIO()
            try:
                with contextlib.redirect_stdout(out):
                    code = rc.main(["x", "--pairs", os.path.join(d, "pairs.json"),
                                    "--solidcraft", "sc", "--scratch", os.path.join(d, "s")])
            finally:
                rc.run_quiet = real
            return code, out.getvalue()

    def test_the_exit_code_of_each_expectation(self):
        same, differs = compared(identical=True), compared()
        good, drifted = measured(40.0, R5, BORE), measured(42.0, R5, BORE)
        edits = {"edits": [CORNER_EDIT]}
        for want, entry, compare, after in (
                (0, {}, same, None), (1, {}, differs, None),
                (0, {"expect": "wrong_shape"}, differs, None), (1, {"expect": "wrong_shape"}, same, None),
                (0, edits, same, good), (1, edits, same, drifted), (1, edits, differs, good),
                (0, {"expect": "wrong_on_edit", **edits}, same, drifted),
                (1, {"expect": "wrong_on_edit", **edits}, same, good),
                (1, {"expect": "wrong_on_edit", **edits}, differs, drifted)):
            with self.subTest(entry=entry, identical=compare["identical"], after=after):
                code, out = self.run_main(entry, compare, after)
                self.assertEqual(code, want, out)

    def test_a_mistake_in_a_hold_does_not_count_as_a_wrong_tree_found(self):
        edit = dict(CORNER_EDIT, holds=["envelope", {"through": [20, 12, 0], "radius": 3}])
        code, out = self.run_main({"expect": "wrong_on_edit", "edits": [edit]},
                                  compared(identical=True), measured(42.0, R5, BORE))
        self.assertEqual(code, 1, out)
        self.assertIn("to hold before the edit", out)


if __name__ == "__main__":
    unittest.main()
