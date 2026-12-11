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


class Memory(unittest.TestCase):
    """CamCraftLabs#315: the memory parts are rated, and each rating keeps half the limit free."""

    def test_a_memory_case_rates_its_design_with_the_six_sides(self):
        c = ci.memory_case("many_faces")
        self.assertEqual((c["entry"], c["design"]), ("rate", "part-many_faces.sc"))
        self.assertEqual(c["params"], {"directions": "6"})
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
