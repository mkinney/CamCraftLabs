"""Tests of plugin_ci.py, plugin_sequences.py and stub_adapters.py (CamCraftLabs#220).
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
seq = load("plugin_sequences", os.path.join(HERE, "plugin_sequences.py"))
par = load("plugin_parity", os.path.join(HERE, "plugin_parity.py"))
stubs = load("stub_adapters", os.path.join(HERE, "..", "stub_adapters.py"))

ANALYSIS = {
    "score": 82.5, "verdict": "moderate", "setups": 1, "setup_directions": ["+Z"],
    "material": "aluminum-6061",
    "report": {"findings": [{"rule_id": "MACH-HOLE-DEEP"}, {"rule_id": "MACH-ODD-ANGLE"},
                            {"rule_id": "MACH-ODD-ANGLE"}]},
}


class Zip(unittest.TestCase):
    def test_the_release_zip_holds_the_manifest_first_the_icons_and_no_tests(self):
        with tempfile.TemporaryDirectory() as d:
            pkg = os.path.join(d, "pkg")
            os.makedirs(os.path.join(pkg, "tests"))
            os.makedirs(os.path.join(pkg, "icons"))
            with open(os.path.join(pkg, "plugin.json"), "w") as f:
                json.dump({"id": "machinability", "version": "1.0.0", "runtime": {"module": "m.wasm"}}, f)
            with open(os.path.join(pkg, "m.wasm"), "wb") as f:
                f.write(b"\0asm")
            with open(os.path.join(pkg, "icons", "rate.svg"), "w") as f:
                f.write("<svg></svg>")
            with open(os.path.join(pkg, "tests", "a.json"), "w") as f:
                f.write("{}")
            a = ci.make_zip(pkg, os.path.join(d, "a"))
            b = ci.make_zip(pkg, os.path.join(d, "b"))
            self.assertTrue(a.endswith("machinability-1.0.0.zip"))
            with open(a, "rb") as fa, open(b, "rb") as fb:
                self.assertEqual(fa.read(), fb.read())
            with zipfile.ZipFile(a) as z:
                # The icons of the buttons (CamCraftLabs#1505), in name order, and no tests.
                self.assertEqual(z.namelist(), ["plugin.json", "m.wasm", "icons/rate.svg"])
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

    def test_a_part_whose_plan_depends_on_the_mesh_is_checked_without_its_setups(self):
        # CamCraftLabs#336: loft_overhang's left setup comes from the CLI reader's coarse face 7.
        s = ci.summary(ANALYSIS)
        got = ci.case("loft_overhang", s)["expect"]["reply"]["result"]
        self.assertNotIn("setups", got)
        self.assertNotIn("setup_directions", got)
        for k in ("rules", "finding_count", "score", "verdict", "material"):
            self.assertEqual(got[k], s[k], k)
        self.assertEqual(s["setups"], 1, "the summary itself is not changed")

    def test_a_cli_result_off_expected_json_fails(self):
        s = ci.summary(ANALYSIS)
        want = {"rules": {"MACH-HOLE-DEEP": 1, "MACH-ODD-ANGLE": 2}, "setups": 1, "score": [60, 95]}
        self.assertEqual(ci.check_expected("p", s, want), [])
        bad = dict(want, rules={"MACH-HOLE-DEEP": 1}, setups=2, score=[90, 100])
        fails = ci.check_expected("p", s, bad)
        self.assertEqual(len(fails), 3, fails)


class Parity(unittest.TestCase):
    """CamCraftLabs#309: the plugin with no settings gives the CLI's result with no flags."""

    def test_a_parity_case_expects_the_whole_cli_result_with_no_settings(self):
        analysis = dict(ANALYSIS, report={"findings": [
            {"rule_id": "MACH-HOLE-DEEP", "severity": "costly", "what": "x"},
            {"rule_id": "MACH-ODD-ANGLE", "severity": "will_fail", "what": "y"}]},
            deductions=[{"rule_id": "MACH-ODD-ANGLE", "count": 1, "problems": 1, "points": 12.5}])
        want = par.parity_expect(analysis)
        self.assertEqual(want["findings"], [{"rule_id": "MACH-HOLE-DEEP", "severity": "costly"},
                                            {"rule_id": "MACH-ODD-ANGLE", "severity": "will_fail"}])
        self.assertEqual(want["deductions"], [{"rule_id": "MACH-ODD-ANGLE", "count": 1, "points": 12.5}])
        self.assertEqual((want["score"], want["verdict"], want["setups"]), (82.5, "moderate", 1))
        no_deductions = {k: v for k, v in analysis.items() if k != "deductions"}
        self.assertNotIn("deductions", par.parity_expect(no_deductions))
        c = par.parity_case("slot_plate", want)
        self.assertEqual((c["entry"], c["design"], c["params"]), ("rate", "parity-slot_plate.sc", {}))
        self.assertEqual(c["expect"]["reply"]["result"], want)
        # A reply in another order, or with another severity, is not the CLI's.
        reply = dict(want, findings=list(reversed(want["findings"])))
        self.assertTrue(ci.contains(reply, want))
        self.assertEqual(ci.contains(dict(want, extra=1), want), [])

    def test_the_parity_parts_have_scripts(self):
        self.assertEqual(par.PARITY_PARTS, ["machinability_demo", "slot_plate"])
        here = os.path.join(HERE, "..", "..", "..", "tools", "solidcraft-parts")
        for name in par.PARITY_PARTS:
            with open(os.path.join(here, f"{name}.json"), encoding="utf-8") as f:
                self.assertTrue(json.load(f)["commands"], name)


class Memory(unittest.TestCase):
    """CamCraftLabs#315: the memory parts are rated, and each rating keeps half the limit free."""

    def test_a_memory_case_rates_its_design_with_the_six_sides(self):
        c = ci.memory_case("many_faces")
        self.assertEqual((c["entry"], c["design"]), ("rate", "part-many_faces.sc"))
        # The memory line is logged only with the Debug setting (CamCraftLabs#309).
        self.assertEqual(c["params"], {"directions": "6", "verbose": True})
        self.assertEqual(ci.MEMORY_PARTS, ["machinability_demo", "many_faces"])
        here = os.path.join(HERE, "..", "..", "..", "tools", "solidcraft-parts")
        for name in ci.MEMORY_PARTS:
            with open(os.path.join(here, f"{name}.json"), encoding="utf-8") as f:
                self.assertTrue(json.load(f)["commands"], name)

    def test_the_usage_lines_of_plugin_test_are_read_per_case(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "memory-many_faces.log"), "w") as f:
                f.write('x\nmachinability: 512 faces, usage {"memory_bytes":104857600,"memory_limit_bytes":536870912}\n')
            with open(os.path.join(d, "rate-clean.log"), "w") as f:
                f.write('machinability: 16 faces, usage {"memory_bytes":18808832,"memory_limit_bytes":536870912}\n')
            with open(os.path.join(d, "notes.txt"), "w") as f:
                f.write('machinability: 1 faces, usage {"memory_bytes":1}\n')
            found = sorted(ci.usages(d))
        self.assertEqual(found, [("memory-many_faces", 512, 104857600), ("rate-clean", 16, 18808832)])

    def test_a_peak_over_half_the_limit_or_a_missing_part_fails(self):
        ok = [("memory-machinability_demo", 40, 60 << 20), ("memory-many_faces", 520, 200 << 20)]
        self.assertEqual(ci.check_usage(ok, 512), [])
        fails = ci.check_usage(ok, 256)
        self.assertEqual(len(fails), 1, fails)
        self.assertIn("memory-many_faces", fails[0])
        fails = ci.check_usage(ok[:1], 512)
        self.assertEqual(fails, ["memory-many_faces: no rating logged its memory"])

    def test_the_install_review_must_ask_for_the_memory(self):
        review = {"limits": {"fuel": 1, "memory_mib": 512}, "host_limits": {"memory_mib": 128}}
        self.assertEqual(ci.memory_review(review, 512), [])
        self.assertTrue(ci.memory_review({"limits": {"memory_mib": 128}}, 512))
        self.assertTrue(ci.memory_review({"limits": {"memory_mib": 512}, "host_limits": {"memory_mib": 1024}}, 512))
        self.assertTrue(ci.memory_review({}, 512))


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
        self.assertEqual(seq.resolve(params, [RATE])["row"], "2|0.10,0.11")
        self.assertEqual(seq.resolve({"row": {"$row": {"step": 1}}}, [RATE])["row"], "1|0.4")
        # Not run yet: the step cannot be written.
        self.assertIsNone(seq.resolve(params, []))
        self.assertIsNone(seq.resolve([params], []))
        # Plain values, a JSON null among them, stay as they are.
        self.assertEqual(seq.resolve({"a": None, "b": [1, None]}, []), {"a": None, "b": [1, None]})
        with self.assertRaises(ValueError):
            seq.row_of({"step": 1, "rule": "MACH-HOLE-DEEP"}, [RATE])

    def test_a_step_may_be_the_call_that_a_reply_returned(self):
        def reply(n):
            return {"findings": [{"fix_calls": []}, {"fix_calls": [
                {"entry": "fix-finding", "params": {"finding": n}}, {"entry": "fix", "params": {"finding": n}}]}]}
        results = [{"result": dict(reply(2), rating=reply(5))}]
        step = {"$call": {"step": 1, "entry": "fix"}, "expect": {"applied": True}}
        self.assertEqual(seq.resolve(step, results),
                         {"entry": "fix", "params": {"finding": 2}, "expect": {"applied": True}})
        self.assertEqual(seq.resolve({"$call": {"step": 1, "in": "rating"}}, results),
                         {"entry": "fix-finding", "params": {"finding": 5}})
        self.assertIsNone(seq.resolve(step, []))
        with self.assertRaises(ValueError):
            seq.resolve({"$call": {"step": 1, "entry": "fix-all"}}, results)

    def test_a_row_reference_may_name_a_group_or_a_rule_row(self):
        rate = {"result": {"groups": [
            {"rule_id": "MACH-SHARP-CORNER", "row": "g1|0.1", "rule_row": "r1|0.1"},
            {"rule_id": "MACH-THIN-WALL", "row": "g73|0.4", "rule_row": "r73|0.4"}]}}
        ref = {"step": 1, "rule": "MACH-THIN-WALL", "kind": "group"}
        self.assertEqual(seq.row_of(ref, [rate]), "g73|0.4")
        self.assertEqual(seq.row_of(dict(ref, kind="rule"), [rate]), "r73|0.4")
        with self.assertRaises(ValueError):
            seq.row_of(dict(ref, rule="MACH-HOLE-DEEP"), [rate])

    def test_a_row_reference_near_a_point_names_that_corner_also_in_a_fix_reply(self):
        corners = {"findings": [
            {"rule_id": "MACH-SHARP-CORNER", "row": "1|0.1", "at": [-52, -19, 2]},
            {"rule_id": "MACH-SHARP-CORNER", "row": "2|0.2", "at": [-48, -31, 2]},
            {"rule_id": "MACH-THIN-WALL", "row": "3|0.3", "at": [-48, -31, 2]}]}
        ref = {"step": 1, "rule": "MACH-SHARP-CORNER", "near": [-48, -31, 2]}
        self.assertEqual(seq.row_of(ref, [{"result": corners}]), "2|0.2")
        fixed = {"result": {"applied": True, "rating": corners}}
        self.assertEqual(seq.row_of(dict(ref, **{"in": "rating"}), [fixed]), "2|0.2")
        # No corner at that point (one already rounded): an error, not another corner.
        with self.assertRaises(ValueError):
            seq.row_of(dict(ref, near=[0, 0, 2]), [{"result": corners}])

    def test_a_step_counts_the_fillets_of_the_timeline(self):
        tl = {"timeline": [{"type": "sketch"}, {"type": "extrude"}, {"type": "fillet"}, {"type": "Fillet"}]}
        self.assertEqual(seq.fillets(tl), 2)
        self.assertEqual(seq.fillets({}), 0)
        steps = [{"command": "document.inspect", "fillets": 2}]
        self.assertEqual(seq.check_steps(steps, [tl], None), [])
        self.assertEqual(len(seq.check_steps([{"command": "document.inspect", "fillets": 1}], [tl], None)), 1)

    def test_the_script_runs_entries_through_plugin_run_and_commands_as_they_are(self):
        s = seq.script([{"entry": "rate", "params": {"directions": "6"}},
                       {"command": "edit.undo"}], "/p/machinability", "HASH")
        self.assertEqual(s["commands"][0], {"command": "plugin.run", "params": {
            "path": "/p/machinability", "approval": "HASH", "entry": "rate",
            "params": {"directions": "6"}}})
        self.assertEqual(s["commands"][1], {"command": "edit.undo", "params": {}})

    def test_scratch_in_a_step_is_the_run_folder(self):
        s = seq.script([{"command": "file.save_as", "params": {"path": "$SCRATCH/saved.sc"}},
                        {"command": "doc.open", "params": {"path": "$SCRATCH/saved.sc", "n": 1}}],
                       "/p/machinability", "HASH")
        out = seq.in_scratch(s, "/tmp/run-1")
        self.assertEqual(out["commands"][0]["params"], {"path": "/tmp/run-1/saved.sc"})
        self.assertEqual(out["commands"][1]["params"], {"path": "/tmp/run-1/saved.sc", "n": 1})
        # Nothing else changes.
        self.assertEqual(seq.in_scratch({"a": [1, None, "x"]}, "/t"), {"a": [1, None, "x"]})

    def test_each_step_is_checked_and_only_the_last_may_fail(self):
        steps = [{"entry": "fix-like", "expect": {"corners": 71}},
                 {"command": "inspect.measure", "expect": {"total": {"volume_mm3": 35048.451}}}]
        good = [{"result": {"corners": 71}}, {"total": {"volume_mm3": 35048.451}}]
        self.assertEqual(seq.check_steps(steps, good, None), [])
        bad = [{"result": {"corners": 1}}, {"total": {"volume_mm3": 34944}}]
        self.assertEqual(len(seq.check_steps(steps, bad, None)), 2)
        self.assertTrue(seq.check_steps(steps, good[:1], "stopped"))
        refused = steps[:1] + [{"entry": "fix-like", "expect_error": "has changed"}]
        self.assertEqual(seq.check_steps(refused, good[:1], "invalid_input: the design has changed"), [])
        self.assertTrue(seq.check_steps(refused, good, None))
        early = [{"entry": "fix-like", "expect_error": "x"}, steps[1]]
        self.assertTrue(seq.check_steps(early, [], "x"))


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


class Package(unittest.TestCase):
    def test_package_sh_puts_every_design_of_a_case_in_the_package(self):
        # The release workflow runs `plugin test --require-cases` on package.sh's folder alone,
        # with no `plugin_ci.py memory` step, so package.sh must copy or make every design a
        # package case opens (CamCraftLabs#355 review: part-machinability_demo.sc was missing).
        crate = os.path.join(HERE, "..")
        with open(os.path.join(crate, "package.sh"), encoding="utf-8") as f:
            script = f.read()
        copied = next(line for line in script.splitlines() if line.startswith("for part in "))
        made = {f"{p}.sc" for p in copied[len("for part in "):].split(";")[0].split()}
        demo = next(line for line in script.splitlines() if line.startswith("demo="))[len("demo="):]
        self.assertIn('--save "$out/tests/part-$demo.sc"', script)
        self.assertTrue(os.path.isfile(os.path.join(crate, "..", "..", "tools", "solidcraft-parts",
                                                    f"{demo}.json")))
        made.add(f"part-{demo}.sc")
        # The parts that it puts in a moved component (CamCraftLabs#1446), made from the copied ones.
        moved = next(line for line in script.splitlines() if line.startswith("  for part in "))
        self.assertIn('--save "$out/tests/moved-$part.sc"', script)
        for part in moved[len("  for part in "):].split(";")[0].split():
            self.assertIn(f"{part}.sc", made)
            made.add(f"moved-{part}.sc")
        cases = os.path.join(crate, "package-tests")
        for name in sorted(os.listdir(cases)):
            with open(os.path.join(cases, name), encoding="utf-8") as f:
                design = json.load(f).get("design")
            if design is not None:
                self.assertIn(design, made, name)


if __name__ == "__main__":
    unittest.main()
