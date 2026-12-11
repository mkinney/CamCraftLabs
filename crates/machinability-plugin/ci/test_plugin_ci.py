"""Tests of plugin_ci.py and stub_adapters.py (CamCraftLabs#220).
Run: python3 -I -m unittest discover -s crates/machinability-plugin/ci -p 'test_*.py'
"""
import importlib.util
import json
import os
import tempfile
import unittest
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


ci = load("plugin_ci", os.path.join(HERE, "plugin_ci.py"))
stubs = load("stub_adapters", os.path.join(HERE, "..", "stub_adapters.py"))

ANALYSIS = {
    "score": 82.5, "verdict": "moderate", "setups": 1, "setup_directions": ["+Z"],
    "material": "aluminum-6061",
    "report": {"findings": [{"rule_id": "MACH-HOLE-DEEP"}, {"rule_id": "MACH-ODD-ANGLE"},
                            {"rule_id": "MACH-ODD-ANGLE"}]},
}


class Zip(unittest.TestCase):
    def test_the_release_zip_holds_the_manifest_first_and_no_tests(self):
        with tempfile.TemporaryDirectory() as d:
            pkg = os.path.join(d, "pkg")
            os.makedirs(os.path.join(pkg, "tests"))
            with open(os.path.join(pkg, "plugin.json"), "w") as f:
                json.dump({"id": "machinability", "version": "1.0.0", "runtime": {"module": "m.wasm"}}, f)
            with open(os.path.join(pkg, "m.wasm"), "wb") as f:
                f.write(b"\0asm")
            with open(os.path.join(pkg, "tests", "a.json"), "w") as f:
                f.write("{}")
            a = ci.make_zip(pkg, os.path.join(d, "a"))
            b = ci.make_zip(pkg, os.path.join(d, "b"))
            self.assertTrue(a.endswith("machinability-1.0.0.zip"))
            with open(a, "rb") as fa, open(b, "rb") as fb:
                self.assertEqual(fa.read(), fb.read())
            with zipfile.ZipFile(a) as z:
                self.assertEqual(z.namelist(), ["plugin.json", "m.wasm"])
                self.assertEqual(z.testzip(), None)


class Cases(unittest.TestCase):
    def test_the_summary_counts_the_rules(self):
        s = ci.summary(ANALYSIS)
        self.assertEqual(s["rules"], {"MACH-HOLE-DEEP": 1, "MACH-ODD-ANGLE": 2})
        self.assertEqual((s["finding_count"], s["setups"], s["score"]), (3, 1, 82.5))
        c = ci.case("odd", s)
        self.assertEqual(c["design"], "part-odd.sc")
        self.assertEqual(c["entry"], "rate")
        self.assertEqual(c["expect"]["reply"]["result"], s)
        # The six sides, as expected.json (the default is the top only since CamCraftLabs#261).
        self.assertEqual(c["params"], {"directions": "6"})

    def test_a_cli_result_off_expected_json_fails(self):
        s = ci.summary(ANALYSIS)
        want = {"rules": {"MACH-HOLE-DEEP": 1, "MACH-ODD-ANGLE": 2}, "setups": 1, "score": [60, 95]}
        self.assertEqual(ci.check_expected("p", s, want), [])
        bad = dict(want, rules={"MACH-HOLE-DEEP": 1}, setups=2, score=[90, 100])
        fails = ci.check_expected("p", s, bad)
        self.assertEqual(len(fails), 3, fails)


class Approve(unittest.TestCase):
    def test_the_install_approves_each_requested_folder_by_its_manifest_name(self):
        # The shape of a `plugin.install` dry run's `permissions` (SolidCraft 0.60.2).
        review = {"permissions": {"command_groups": ["file"], "files": [
            {"name": "work-folder-for-step-export", "read": True, "write": True}]}}
        got = ci.approve_folders(review, "scratch/work")
        self.assertEqual(got, [{"name": "work-folder-for-step-export",
                                "path": os.path.abspath("scratch/work"),
                                "read": True, "write": True}])
        self.assertEqual(ci.approve_folders({}, "x"), [])

    def test_the_dialog_fields_name_the_folder_and_each_entry(self):
        review = {"name": "Machinability", "version": "1.0.0", "description": "Rates.",
                  "commands": ["a", "b"],
                  "permissions": {"command_groups": ["file"], "files": [
                      {"name": "work-folder-for-step-export", "read": True, "write": True},
                      {"name": "out", "write": True}]},
                  "entry_points": [{"name": "rate", "input_schema": {"title": "Rate this design"},
                                    "slots": [{"kind": "ribbon", "name": "Inspect"}]},
                                   {"name": "show", "input_schema": {}}]}
        got = ci.dialog_fields(review)
        self.assertEqual(got["summary"], "Rates.")
        self.assertEqual(got["folders"], ["work-folder-for-step-export (read and write)",
                                          "out (write)"])
        self.assertEqual(got["commands"], 2)
        self.assertEqual(got["entries"][0], {"name": "rate", "title": "Rate this design",
                                             "slots": [{"kind": "ribbon", "name": "Inspect"}]})
        self.assertEqual(got["entries"][1], {"name": "show", "title": None, "slots": []})
        self.assertEqual(ci.dialog_fields({})["entries"], [])


class Contains(unittest.TestCase):
    def test_objects_match_on_their_keys_and_lists_item_by_item(self):
        got = {"rules": {"A": 1}, "dirs": ["+Z", "-X"], "score": 92.0000001, "extra": 1}
        self.assertEqual(ci.contains(got, {"rules": {"A": 1}, "dirs": ["+Z", "-X"], "score": 92}), [])
        self.assertTrue(ci.contains(got, {"dirs": ["+Z"]}))
        self.assertTrue(ci.contains(got, {"rules": {"B": 1}}))
        self.assertTrue(ci.contains(got, {"score": 91}))
        self.assertTrue(ci.contains(got, {"verdict": "easy"}))

    def test_json_after_text_is_found(self):
        self.assertEqual(ci.first_json('note: x\n{"a": [1]}\n'), {"a": [1]})
        with self.assertRaises(ValueError):
            ci.first_json("nothing")

    def test_flags_need_every_name(self):
        self.assertEqual(ci.flags(["--a", "1"], ["--a"]), {"--a": "1"})
        with self.assertRaises(SystemExit):
            ci.flags(["--a", "1"], ["--a", "--b"])
        with self.assertRaises(SystemExit):
            ci.flags(["--c", "1"], ["--a"])


RATE = {"result": {"findings": [{"rule_id": "MACH-THIN-WALL", "row": "1|0.4"},
                                 {"rule_id": "MACH-SHARP-CORNER", "row": "2|0.10,0.11"}]}}


class Sequences(unittest.TestCase):
    def test_a_row_reference_names_the_first_finding_of_the_rule(self):
        ref = {"$row": {"step": 1, "rule": "MACH-SHARP-CORNER"}}
        params = {"panel": "machinability", "event": "press", "row": ref}
        self.assertEqual(ci.resolve(params, [RATE])["row"], "2|0.10,0.11")
        self.assertEqual(ci.resolve({"row": {"$row": {"step": 1}}}, [RATE])["row"], "1|0.4")
        # Not run yet: the step cannot be written.
        self.assertIsNone(ci.resolve(params, []))
        self.assertIsNone(ci.resolve([params], []))
        # Plain values, a JSON null among them, stay as they are.
        self.assertEqual(ci.resolve({"a": None, "b": [1, None]}, []), {"a": None, "b": [1, None]})
        with self.assertRaises(ValueError):
            ci.row_of({"step": 1, "rule": "MACH-HOLE-DEEP"}, [RATE])

    def test_a_row_reference_near_a_point_names_that_corner_also_in_a_fix_reply(self):
        corners = {"findings": [
            {"rule_id": "MACH-SHARP-CORNER", "row": "1|0.1", "at": [-52, -19, 2]},
            {"rule_id": "MACH-SHARP-CORNER", "row": "2|0.2", "at": [-48, -31, 2]},
            {"rule_id": "MACH-THIN-WALL", "row": "3|0.3", "at": [-48, -31, 2]}]}
        ref = {"step": 1, "rule": "MACH-SHARP-CORNER", "near": [-48, -31, 2]}
        self.assertEqual(ci.row_of(ref, [{"result": corners}]), "2|0.2")
        fixed = {"result": {"applied": True, "rating": corners}}
        self.assertEqual(ci.row_of(dict(ref, **{"in": "rating"}), [fixed]), "2|0.2")
        # No corner at that point (one already rounded): an error, not another corner.
        with self.assertRaises(ValueError):
            ci.row_of(dict(ref, near=[0, 0, 2]), [{"result": corners}])

    def test_a_step_counts_the_fillets_of_the_timeline(self):
        tl = {"timeline": [{"type": "sketch"}, {"type": "extrude"}, {"type": "fillet"}, {"type": "Fillet"}]}
        self.assertEqual(ci.fillets(tl), 2)
        self.assertEqual(ci.fillets({}), 0)
        steps = [{"command": "document.inspect", "fillets": 2}]
        self.assertEqual(ci.check_steps(steps, [tl], None), [])
        self.assertEqual(len(ci.check_steps([{"command": "document.inspect", "fillets": 1}], [tl], None)), 1)

    def test_the_script_runs_entries_through_plugin_run_and_commands_as_they_are(self):
        s = ci.script([{"entry": "rate", "params": {"directions": "6"}},
                       {"command": "edit.undo"}], "/p/machinability", "HASH")
        self.assertEqual(s["commands"][0], {"command": "plugin.run", "params": {
            "path": "/p/machinability", "approval": "HASH", "entry": "rate",
            "params": {"directions": "6"}}})
        self.assertEqual(s["commands"][1], {"command": "edit.undo", "params": {}})

    def test_each_step_is_checked_and_only_the_last_may_fail(self):
        steps = [{"entry": "fix-like", "expect": {"corners": 71}},
                 {"command": "inspect.measure", "expect": {"total": {"volume_mm3": 35048.451}}}]
        good = [{"result": {"corners": 71}}, {"total": {"volume_mm3": 35048.451}}]
        self.assertEqual(ci.check_steps(steps, good, None), [])
        bad = [{"result": {"corners": 1}}, {"total": {"volume_mm3": 34944}}]
        self.assertEqual(len(ci.check_steps(steps, bad, None)), 2)
        self.assertTrue(ci.check_steps(steps, good[:1], "stopped"))
        refused = steps[:1] + [{"entry": "fix-like", "expect_error": "has changed"}]
        self.assertEqual(ci.check_steps(refused, good[:1], "invalid_input: the design has changed"), [])
        self.assertTrue(ci.check_steps(refused, good, None))
        early = [{"entry": "fix-like", "expect_error": "x"}, steps[1]]
        self.assertTrue(ci.check_steps(early, [], "x"))


def leb(n):
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        out.append(b | (0x80 if n else 0))
        if not n:
            return bytes(out)


def name(s):
    return leb(len(s)) + s.encode()


def module(imports):
    """A core module with one type per import: (module, name, params, results)."""
    types, imps = bytearray(), bytearray()
    for i, (m, n, ps, rs) in enumerate(imports):
        types += b"\x60" + leb(len(ps)) + bytes(ps) + leb(len(rs)) + bytes(rs)
        imps += name(m) + name(n) + b"\x00" + leb(i)
    sec = lambda sid, body: bytes([sid]) + leb(len(body)) + body
    return (b"\0asm\1\0\0\0" + sec(1, leb(len(imports)) + types)
            + sec(2, leb(len(imports)) + imps))


class StubAdapters(unittest.TestCase):
    def test_wasm_bindgen_imports_become_trapping_adapters(self):
        b = module([("craft:plugin/commands@0.2.0", "run", [0x7F] * 5, []),
                    ("__wbindgen_placeholder__", "__wbindgen_describe", [0x7F], []),
                    ("__wbindgen_externref_xform__", "grow", [0x7F], [0x7F]),
                    ("__wbindgen_placeholder__", "throw", [0x7F, 0x7F], [])])
        a = stubs.adapters(b)
        self.assertEqual(sorted(a), ["__wbindgen_externref_xform__", "__wbindgen_placeholder__"])
        self.assertIn('(func (export "grow") (param i32) (result i32) unreachable)',
                      a["__wbindgen_externref_xform__"])
        self.assertIn('(func (export "throw") (param i32 i32) (result ) unreachable)',
                      a["__wbindgen_placeholder__"])
        self.assertNotIn("craft", "".join(a.values()))

    def test_an_unknown_host_import_is_refused(self):
        b = module([("wasi_snapshot_preview1", "fd_write", [0x7F] * 4, [0x7F])])
        with self.assertRaises(stubs.WasmError):
            stubs.adapters(b)
        with self.assertRaises(stubs.WasmError):
            stubs.adapters(b"not wasm")

    def test_main_writes_one_file_per_module(self):
        with tempfile.TemporaryDirectory() as d:
            core = os.path.join(d, "core.wasm")
            with open(core, "wb") as f:
                f.write(module([("__wbindgen_placeholder__", "x", [], [])]))
            self.assertEqual(stubs.main(["stub_adapters.py", core, d]), 0)
            self.assertTrue(os.path.isfile(os.path.join(d, "__wbindgen_placeholder__.wat")))


if __name__ == "__main__":
    unittest.main()
