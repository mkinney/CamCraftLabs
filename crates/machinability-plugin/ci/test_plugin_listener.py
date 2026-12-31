"""Tests of plugin_listener.py (CamCraftLabs#384): the listener's fuel check in CI.
Run: python3 -I -m unittest discover -s crates/machinability-plugin/ci -p 'test_*.py'
"""
import importlib.util
import json
import os
import sys
import tempfile
import types
import unittest
import zipfile
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


ci = load("plugin_ci", os.path.join(HERE, "plugin_ci.py"))
lis = load("plugin_listener", os.path.join(HERE, "plugin_listener.py"))


class Listener(unittest.TestCase):
    def test_the_copy_asks_for_half_the_listener_fuel_and_its_memory_and_nothing_else(self):
        with tempfile.TemporaryDirectory() as d:
            manifest = {"id": "machinability", "version": "0.2.1", "runtime": {
                "module": "m.wasm", "limits": {"fuel": 100_000_000_000, "memory_mib": 512, "deadline_ms": 30000}}}
            src = os.path.join(d, "machinability-0.2.1.zip")
            with zipfile.ZipFile(src, "w") as z:
                z.writestr("plugin.json", json.dumps(manifest))
                z.writestr("m.wasm", b"\0asm")
            path = lis.capped_zip(src, os.path.join(d, "out"), lis.LISTENER_FUEL // 2, lis.LISTENER_MEMORY_MIB)
            self.assertTrue(path.endswith("machinability-0.2.1-listener.zip"))
            with zipfile.ZipFile(path) as z:
                self.assertEqual(z.namelist(), ["plugin.json", "m.wasm"])
                got = json.loads(z.read("plugin.json"))
                self.assertEqual(z.read("m.wasm"), b"\0asm")
            self.assertEqual(got["runtime"]["limits"], {"fuel": 500_000, "memory_mib": 16, "deadline_ms": 30000})
            got["runtime"]["limits"] = manifest["runtime"]["limits"]
            self.assertEqual(got, manifest)

    def test_the_event_names_a_new_revision_of_the_rated_design(self):
        record = {"shown": "doc-1", "rated": ["doc-1"],
                  "current": {"revision": "r:3", "fingerprint": "\"Body1\":1,2,;", "status": "Rated."}}
        params, why = lis.event({"settings": {}, "listener": record})
        self.assertIsNone(why)
        self.assertEqual(params, {"design": {"document_id": "doc-1", "revision": lis.REVISION}})
        self.assertNotEqual(lis.REVISION, "r:3")
        # No record, no shown design or no fingerprint: the run says why instead of passing.
        for data in [None, {}, {"listener": {"shown": None}},
                     {"listener": dict(record, current={"revision": "r:3", "status": "x"})}]:
            params, why = lis.event(data)
            self.assertIsNone(params)
            self.assertTrue(why, data)

    def test_the_user_settings_are_read_where_solidcraft_keeps_them(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIsNone(lis.user_data(d, "machinability"))
            os.makedirs(os.path.join(d, "plugin-user-data"))
            with open(os.path.join(d, "plugin-user-data", "machinability.json"), "w") as f:
                json.dump({"shown": "doc-1"}, f)
            self.assertEqual(lis.user_data(d, "machinability"), {"shown": "doc-1"})
            self.assertIsNone(lis.user_data(d, "other"))

    def test_the_saved_settings_are_fields_of_the_dialog_and_not_the_default(self):
        with open(os.path.join(HERE, "..", "src", "options.rs"), encoding="utf-8") as f:
            fields = f.read().split("pub const FIELDS")[1].split("];")[0]
        for key in lis.SAVED:
            self.assertIn(f'"{key}",', fields)
        with tempfile.TemporaryDirectory() as d:
            lis.speak(d, "machinability", "hu")
            self.assertEqual(lis.user_data(d, "machinability"), {"language": "hu"})
            lis.speak(d, "machinability", "hu", lis.SAVED)
            data = lis.user_data(d, "machinability")
        self.assertEqual(data, {"language": "hu", "settings": dict(lis.SAVED, language="hu")})
        self.assertNotEqual(data["settings"]["material"], "aluminum-6061")

    def test_the_first_page_gives_its_fuel_or_why_it_failed(self):
        good = {"result": {"rated": False}, "usage": {"fuel_consumed": 7, "fuel_limit": 10}}
        for answer, want in [((good, None), (7, None)), ((None, "exit 1"), (None, "exit 1")),
                             (({"result": {"rated": False}}, None), (None, "no fuel usage")),
                             ((dict(good, result={"rated": True}), None), (7, "rated"))]:
            with tempfile.TemporaryDirectory() as d, mock.patch.object(lis, "sc_run", return_value=answer):
                used, why = lis.first_page(["sc"], "in", "ok", 10, "a.sc", d, {"rated": False})
                fails = lis.unchecked(["sc"], "in", "ok", 10, "a.sc", d, {"rated": False}, "hu, saved")
            self.assertEqual(used, want[0])
            self.assertEqual(len(fails), 0 if want[1] is None else 1)
            if want[1]:
                self.assertIn(want[1], why)
                self.assertTrue(fails[0].startswith("hu, saved: "), fails)

    def test_the_plugin_folder_and_settings_file_are_named_by_the_manifest_id(self):
        with tempfile.TemporaryDirectory() as d:
            src = os.path.join(d, "p.zip")
            with zipfile.ZipFile(src, "w") as z:
                z.writestr("plugin.json", json.dumps({"id": "machinability-next", "version": "9"}))
            self.assertEqual(lis.plugin_id(src), "machinability-next")

    def test_the_record_lists_the_most_designs_the_plugin_keeps(self):
        data = {"settings": {}, "listener": {"shown": "doc-1", "rated": ["doc-1"], "current": {"fingerprint": "f"}}}
        got = lis.most_designs(data)["listener"]
        self.assertEqual(len(got["rated"]), lis.KEEP_DESIGNS)
        self.assertEqual(len(set(got["rated"])), lis.KEEP_DESIGNS)
        self.assertEqual(got["rated"][-1], "doc-1")
        self.assertEqual(got["shown"], "doc-1")
        self.assertEqual(got["current"], {"fingerprint": "f"})
        # The event still names the shown design, so the listener takes the measuring path.
        params, why = lis.event(data)
        self.assertIsNone(why)
        self.assertEqual(params["design"]["document_id"], "doc-1")

    def test_keep_designs_is_the_plugins(self):
        src = os.path.join(HERE, "..", "src", "rated.rs")
        with open(src, encoding="utf-8") as f:
            self.assertIn(f"pub const KEEP_DESIGNS: usize = {lis.KEEP_DESIGNS};", f.read())

    def test_the_longest_list_has_the_rows_that_the_plugin_keeps(self):
        path = os.path.join(HERE, "..", "..", "plugin-panel", "src", "kept_rows.rs")
        with open(path, encoding="utf-8") as f:
            self.assertIn(f"pub const MOST: usize = {lis.MOST_ROWS};", f.read())
        with tempfile.TemporaryDirectory() as d:
            lis.speak(d, "p", "en")
            data = {"list_rows": [["step", [], "a"], ["findings", [["1|", 0]], "b"]],
                    "list_counts": [["step", 1], ["findings", 1]]}
            with open(lis.user_data_path(d, "p"), "w", encoding="utf-8") as f:
                json.dump(data, f)
            lis.longest_list(d, "p")
            after = lis.user_data(d, "p")
        rows = {name: (heads, texts.split(lis.NEXT)) for name, heads, texts in after["list_rows"]}
        self.assertEqual(rows["step"], ([], ["a"]))
        self.assertEqual((rows["findings"][0], len(rows["findings"][1])), ([["1|", 0]], lis.MOST_ROWS - 1))
        self.assertEqual(after["list_counts"], [["step", 1], ["findings", lis.MOST_ROWS - 1]])

    def test_both_listeners_run_there_and_back(self):
        seen = []

        def sc_run(argv, _settings):
            call = json.loads(argv[-1])
            seen.append((call["path"], call["entry"], call["params"]["design"]["document_id"]))
            own = call["params"]["design"]["document_id"] == "own"
            result = {"lists": True} if call["entry"] == "intent" else (lis.EXPECT if own else {"state": "other_design"})
            limit = 500_000 if call["path"] == "capped" else 100_000_000_000
            return {"result": result, "usage": {"fuel_consumed": spend, "fuel_limit": limit}}, None

        now = {"design": {"document_id": "own", "revision": lis.REVISION}}
        for spend, problems in ((400_000, 0), (600_000, 6), (700_000, 9)):
            seen.clear()
            with mock.patch.object(lis, "sc_run", sc_run), mock.patch.object(lis, "longest_list"), \
                    mock.patch.object(lis.drawn_rows, "checked_before", return_value=[]), \
                    mock.patch.object(lis.long_lists, "machinability", return_value=["long"]):
                fails = lis.there_and_back((["sc"], "full", "ok"), (["sc"], "capped", "ok"), 500_000, "d.sc", "s", now, "p")
            self.assertEqual((len(fails), fails[-1]), (problems + 1, "long"), fails)
            self.assertEqual([(p, i) for p, _, i in seen], [("capped", "another-design")] * 2 + [("capped", "own")] * 2
                             + [("full", "another-design"), ("full", "own")] * 2 + [("full", "another-design")])

    def test_each_listener_part_has_its_script(self):
        self.assertTrue(lis.LISTENER_PARTS)
        for name in lis.LISTENER_PARTS:
            bodies = lis.script_bodies(name)
            self.assertEqual(len(bodies), 8, name)
            self.assertEqual(len(set(bodies)), 8, name)

    def test_the_fingerprint_lists_its_bodies(self):
        self.assertEqual(lis.fingerprint_bodies('"Cube1":1,2,-,;"a;\\"b":3,;null:;'),
                         ["Cube1", 'a;"b', None])
        self.assertEqual(lis.fingerprint_bodies(""), [])
        for bad in ['"Cube1":1,2', 'x"Cube1":1,;', '"Cube1":1,;junk', '"Cube1":1.5,;']:
            self.assertIsNone(lis.fingerprint_bodies(bad), bad)

    def test_a_listener_part_rated_as_fewer_bodies_fails(self):
        names = lis.script_bodies("eight_bodies")
        self.assertEqual(names, [f"Cube{i}" for i in range(1, 9)])

        def data(bodies):
            fp = "".join(f'"{b}":80000000000,24000000,0,0,0,200000,200000,200000,;' for b in bodies)
            return {"listener": {"current": {"fingerprint": fp}}}
        self.assertIsNone(lis.body_problem("eight_bodies", data(reversed(names))))
        for wrong in [names[:1], names[:7], names + ["Cube9"], ["Body1"] * 8]:
            self.assertIn("the script makes", lis.body_problem("eight_bodies", data(wrong)), wrong)
        self.assertTrue(lis.body_problem("eight_bodies", {"listener": {"current": {}}}))
        self.assertTrue(lis.body_problem("eight_bodies", {}))

    def test_the_listener_run_reports_its_fuel_within_the_capped_budget(self):
        reply = {"result": {"rated": True, "stale": False},
                 "usage": {"fuel_consumed": 312345, "fuel_limit": 500000, "host_calls": 2}}
        self.assertEqual(lis.usage_problem(reply, 500000), ("used 312,345 of 500,000 fuel", None))
        line, why = lis.usage_problem(dict(reply, usage={"fuel_consumed": 1, "fuel_limit": 100_000_000_000}), 500000)
        self.assertEqual(line, "used 1 of 100,000,000,000 fuel")
        self.assertIn("not the capped copy's 500000", why)
        line, why = lis.usage_problem(dict(reply, usage={"fuel_consumed": 500001, "fuel_limit": 500000}), 500000)
        self.assertIn("over 500000", why)
        for bad in [{"result": {}}, {"usage": {}}, {"usage": {"fuel_consumed": "1"}}, None, []]:
            line, why = lis.usage_problem(bad, 500000)
            self.assertIsNone(line, bad)
            self.assertIn("no fuel usage", why, bad)

    def test_the_reply_must_say_the_rating_is_current(self):
        self.assertEqual(ci.contains({"rated": True, "stale": False}, lis.EXPECT), [])
        for other in [{"rated": True, "stale": True}, {"rated": False, "state": "not_rated"},
                      {"rated": True, "state": "other_design"}]:
            self.assertTrue(ci.contains(other, lis.EXPECT), other)

    def test_the_main_program_takes_the_listener_command(self):
        with self.assertRaises(SystemExit):
            ci.main(["plugin_ci.py", "listener", "--zip", "z"])
        # With every flag it runs plugin_listener.listener with them (a stand-in here), and
        # its problems fail the run.
        calls = []
        fake = types.ModuleType("plugin_listener")
        fake.listener = lambda *a: calls.append(a) or ["a problem"]
        argv = ["plugin_ci.py", "listener", "--zip", "z", "--designs", "d",
                "--solidcraft", "s", "--scratch", "t"]
        with mock.patch.dict(sys.modules, {"plugin_listener": fake}):
            code = ci.main(argv)
        self.assertEqual(calls, [("z", "d", "s", "t")])
        self.assertNotEqual(code, 0)
        calls.clear()
        fake.listener = lambda *a: calls.append(a) or []
        with mock.patch.dict(sys.modules, {"plugin_listener": fake}):
            self.assertEqual(ci.main(argv), 0)
        self.assertEqual(len(calls), 1)


if __name__ == "__main__":
    unittest.main()
