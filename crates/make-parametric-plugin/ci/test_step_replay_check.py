"""Tests of step_replay_check.py's own logic, without SolidCraft (CamCraftLabs#952). Original code."""
import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import step_replay_check as rc  # noqa: E402


def result_for(name, identical=True, volume=24000.0):
    """One inspect.compare result as the kernel answers it."""
    return {
        "a": {"name": rc.REPLAY_PREFIX + name, "volume_mm3": volume},
        "b": {"name": name, "volume_mm3": volume},
        "difference": {"volume_mm3": 0.0, "volume_percent": 0.0,
                       "bbox_min": [0.0, 0.0, 0.0], "bbox_max": [0.0, 0.0, 0.0]},
        "identical": identical,
        "verdict": "identical within 0.01 mm" if identical else "1 region differs by more than 0.01 mm",
    }


class Pairs(unittest.TestCase):
    def test_the_pairs_resolve_against_the_pairs_file_folder(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "pairs.json")
            with open(path, "w", encoding="utf-8") as f:
                json.dump([{"step": "../coverage/01-box.step", "script": "../coverage/01-box.json"}], f)
            pairs = rc.load_pairs(path)
        self.assertEqual(len(pairs), 1)
        self.assertTrue(pairs[0][0].endswith(os.path.join("coverage", "01-box.step")), pairs[0][0])
        self.assertTrue(pairs[0][1].endswith(os.path.join("coverage", "01-box.json")), pairs[0][1])

    def test_a_pair_without_a_script_fails_with_its_index(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "pairs.json")
            with open(path, "w", encoding="utf-8") as f:
                json.dump([{"step": "a.step"}, {"step": "b.step", "script": "b.json"}], f)
            with self.assertRaises(rc.CheckError) as e:
                rc.load_pairs(path)
        self.assertIn("pair 0", str(e.exception))

    def test_an_empty_list_fails(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "pairs.json")
            with open(path, "w", encoding="utf-8") as f:
                json.dump([], f)
            with self.assertRaises(rc.CheckError):
                rc.load_pairs(path)


class Scripts(unittest.TestCase):
    def test_a_commands_script_and_a_coverage_case_both_give_their_list(self):
        with tempfile.TemporaryDirectory() as d:
            cmds_path = os.path.join(d, "script.json")
            with open(cmds_path, "w", encoding="utf-8") as f:
                json.dump({"commands": [{"command": "solid.box", "params": {}}]}, f)
            self.assertEqual(rc.commands_of(cmds_path), [{"command": "solid.box", "params": {}}])
            case_path = os.path.join(d, "case.json")
            with open(case_path, "w", encoding="utf-8") as f:
                json.dump({"kind": "solid.box", "design": [{"command": "solid.box", "params": {}}]}, f)
            self.assertEqual(rc.commands_of(case_path), [{"command": "solid.box", "params": {}}])

    def test_a_file_with_neither_list_fails(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "case.json")
            with open(path, "w", encoding="utf-8") as f:
                json.dump({"kind": "solid.box"}, f)
            with self.assertRaises(rc.CheckError):
                rc.commands_of(path)


class CompareScript(unittest.TestCase):
    def test_rename_then_import_then_one_compare_per_body(self):
        cmds = [{"command": "solid.box", "params": {"name": "Block"}}]
        script = rc.compare_script(cmds, ["Part", "Part (2)"], "/tmp/x.step")
        steps = script["commands"]
        self.assertEqual(steps[0], cmds[0])
        self.assertEqual(steps[1], {"command": "body.rename",
                                    "params": {"bodies": ["Part"], "name": "replay__Part"}})
        self.assertEqual(steps[3], {"command": "file.insert_step", "params": {"path": "/tmp/x.step"}})
        self.assertEqual(steps[4], {"command": "inspect.compare",
                                    "params": {"a": "replay__Part", "b": "Part"}})
        self.assertEqual(steps[5], {"command": "inspect.compare",
                                    "params": {"a": "replay__Part (2)", "b": "Part (2)"}})

    def test_the_caller_s_commands_are_not_mutated(self):
        cmds = [{"command": "solid.box", "params": {"name": "Block"}}]
        rc.compare_script(cmds, ["Part"], "/tmp/x.step")
        self.assertEqual(cmds, [{"command": "solid.box", "params": {"name": "Block"}}])


class Summarize(unittest.TestCase):
    def test_identical_parts_pass_and_report_their_volumes(self):
        lines, fails = rc.summarize([result_for("Part")], ["Part"])
        self.assertEqual(fails, [])
        self.assertIn("24000.000", lines[0])
        self.assertIn("identical within 0.01 mm", lines[0])

    def test_a_part_that_differs_fails_with_the_verdict(self):
        bad = result_for("Part", identical=False)
        bad["difference"] = {"volume_mm3": 600.0, "volume_percent": 2.5,
                             "bbox_min": [0.0, 0.0, 0.0], "bbox_max": [1.0, 0.0, 0.0]}
        bad["verdict"] = "1 region differs by more than 0.01 mm"
        lines, fails = rc.summarize([bad], ["Part"])
        self.assertEqual(len(fails), 1)
        self.assertIn("Part", fails[0])
        self.assertEqual(len(lines), 1)

    def test_a_body_with_no_result_fails(self):
        _, fails = rc.summarize([result_for("Other")], ["Part"])
        self.assertEqual(fails, ["Part: no inspect.compare result"])


class Prefix(unittest.TestCase):
    def _prefix(self, names, text):
        with tempfile.TemporaryDirectory() as d:
            step = os.path.join(d, "a.step")
            with open(step, "w", encoding="utf-8") as f:
                f.write(text)
            return rc.free_prefix(names, step)

    def test_the_usual_prefix_when_nothing_uses_it(self):
        self.assertEqual(self._prefix(["Part"], "PRODUCT('Part')"), rc.REPLAY_PREFIX)

    def test_a_body_of_the_script_or_of_the_step_with_the_prefix_gets_another_one(self):
        self.assertEqual(self._prefix(["Part", "replay__Part"], ""), "replay2__")
        self.assertEqual(self._prefix(["Part"], "PRODUCT('replay__Part') ('replay2__x')"), "replay3__")


class CheckPair(unittest.TestCase):
    """check_pair against a stubbed solidcraft-cli: the checker's control flow only."""

    def _check_pair(self, replayed, imported, results):
        with tempfile.TemporaryDirectory() as d:
            work = os.path.join(d, "work")
            script = os.path.join(d, "script.json")
            with open(script, "w", encoding="utf-8") as f:
                json.dump({"commands": [{"command": "solid.box", "params": {"name": "Block"}}]}, f)
            step = os.path.join(d, "case.step")
            with open(step, "w", encoding="utf-8") as f:
                f.write("")
            real = rc.run_quiet

            def fake_run(cmd, what):
                if what == "measure":
                    path, payload = "measured.json", {"bodies": [{"name": n} for n in replayed]}
                elif what == "measure-imported":
                    # as the real program: the renamed replayed bodies stay in the design
                    found = [rc.REPLAY_PREFIX + n for n in replayed] + imported
                    path, payload = "imported-measured.json", {"bodies": [{"name": n} for n in found]}
                else:
                    path, payload = "compare-out.json", results
                with open(os.path.join(work, path), "w", encoding="utf-8") as f:
                    json.dump(payload, f)

            rc.run_quiet = fake_run
            try:
                return rc.check_pair(["sc"], step, script, work)
            finally:
                rc.run_quiet = real

    def test_a_step_carrying_a_body_the_script_does_not_rebuild_fails(self):
        _, fails = self._check_pair(["Part"], ["Part", "Omitted"], [result_for("Part")])
        self.assertTrue(any("Omitted" in f for f in fails), fails)

    def test_a_step_carrying_the_same_body_twice_fails(self):
        _, fails = self._check_pair(["Part"], ["Part", "Part"], [result_for("Part")])
        self.assertEqual(len(fails), 1, fails)

    def test_a_replayed_body_lost_by_the_import_is_an_error(self):
        with self.assertRaises(rc.CheckError) as e:
            rc.imported_only(["replay__Part", "Part"], ["Part", "Part (2)"])
        self.assertIn("replay__Part (2)", str(e.exception))

    def test_a_body_the_step_does_not_carry_fails(self):
        _, fails = self._check_pair(["Part", "Part (2)"], ["Part"],
                                    [result_for("Part"), result_for("Part (2)")])
        self.assertTrue(any("Part (2)" in f for f in fails), fails)

    def test_a_complete_multipart_step_passes_with_one_line_per_body(self):
        names = ["Part", "Part (2)"]
        lines, fails = self._check_pair(names, names,
                                        [result_for("Part"), result_for("Part (2)")])
        self.assertEqual(fails, [])
        self.assertEqual(len(lines), 2)


class Args(unittest.TestCase):
    def test_pairs_mode_and_single_mode(self):
        self.assertEqual(rc.parse_args(["--pairs", "p.json", "--solidcraft", "sc", "--scratch", "/s"]),
                         {"--pairs": "p.json", "--solidcraft": "sc", "--scratch": "/s"})
        f = rc.parse_args(["--step", "a.step", "--script", "a.json",
                           "--solidcraft", "sc", "--scratch", "/s"])
        self.assertEqual(f["--step"], "a.step")

    def test_both_modes_or_nothing_fails(self):
        with self.assertRaises(SystemExit):
            rc.parse_args(["--pairs", "p.json", "--step", "a.step", "--script", "a.json",
                           "--solidcraft", "sc", "--scratch", "/s"])
        with self.assertRaises(SystemExit):
            rc.parse_args(["--solidcraft", "sc", "--scratch", "/s"])

    def test_a_missing_value_fails(self):
        with self.assertRaises(SystemExit):
            rc.parse_args(["--pairs"])


if __name__ == "__main__":
    unittest.main()
