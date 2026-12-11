"""Tests of plugin_listener.py (CamCraftLabs#384): the listener's fuel check in CI.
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
            self.assertIsNone(lis.user_data(d))
            os.makedirs(os.path.join(d, "plugin-user-data"))
            with open(os.path.join(d, "plugin-user-data", "machinability.json"), "w") as f:
                json.dump({"shown": "doc-1"}, f)
            self.assertEqual(lis.user_data(d), {"shown": "doc-1"})

    def test_the_reply_must_say_the_rating_is_current(self):
        self.assertEqual(ci.contains({"rated": True, "stale": False}, lis.EXPECT), [])
        for other in [{"rated": True, "stale": True}, {"rated": False, "state": "not_rated"},
                      {"rated": True, "state": "other_design"}]:
            self.assertTrue(ci.contains(other, lis.EXPECT), other)

    def test_the_main_program_takes_the_listener_command(self):
        with self.assertRaises(SystemExit):
            ci.main(["plugin_ci.py", "listener", "--zip", "z"])


if __name__ == "__main__":
    unittest.main()
