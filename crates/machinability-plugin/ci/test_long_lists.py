"""Tests of long_lists.py. Original code."""
import io
import json
import os
import sys
import tempfile
import unittest
import zipfile
from contextlib import redirect_stdout
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drawn_rows  # noqa: E402
import long_lists  # noqa: E402
import plugin_listener as pl  # noqa: E402


class LongLists(unittest.TestCase):
    def run_all(self, note):
        """The fuel, the problems, and for each run what it was called with and the user settings then."""
        seen = []
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "plugin-user-data", "p.json")
            os.makedirs(os.path.dirname(path))
            with open(path, "w", encoding="utf-8") as f:
                json.dump({"language": "de", "listener": {}, "list_rows": [], drawn_rows.KEY: note}, f)

            def call(name, entry, params, entered, want):
                with open(path, encoding="utf-8") as f:
                    seen.append((name, entry, params, entered, want, json.load(f)))
                return 7, [f"{name}: bad"] if name == "c" else []

            used, fails = long_lists.runs(call, d, "p", [("a", "leave", False, {}), ("b", "changed", True, {})],
                                          [("c", "leave", False, {})])
        return used, fails, seen

    def test_the_list_is_long_beside_a_check_and_without_one(self):
        used, fails, seen = self.run_all("0123456789abcdef 2 0 14 9")
        self.assertEqual((used, fails), ({"a": 7, "b": 7, "c": 7}, ["c: bad"]))
        long = f"{drawn_rows.head('another-design')} 5 0 {long_lists.ROWS} 12;0123456789abcdef 2 0 14 9"
        for *_, data in seen:
            self.assertEqual(data[drawn_rows.KEY], long)
        self.assertEqual([("listener" in s[-1], s[-1]["language"]) for s in seen],
                         [(True, "de"), (True, "de"), (False, "de")])
        self.assertEqual([s[2].get("workspace") for s in seen], [None, "p", None])
        self.assertGreater(long_lists.ROWS, 1000)

    def test_each_run_has_its_limit(self):
        seen = []

        def whole_budget(_full, _design, _settings, entry, params, _want, what, limit):
            seen.append((entry, "workspace" in params, limit))
            return 600, [f"{what}: over {limit}"] if limit < 600 else []

        def runs(call, _settings, _pid, beside, alone):
            done = [call(n, e, {"workspace": 1} if w else {}, w, r) for n, e, w, r in beside + alone]
            return {}, [f for _, fails in done for f in fails]

        with mock.patch.object(long_lists, "runs", runs), redirect_stdout(io.StringIO()) as log:
            fails = long_lists.machinability(whole_budget, None, "d.sc", "s", "part", 500, 650)
        self.assertEqual(seen, [("changed", False, 500), ("intent", False, 500), ("changed", True, 650),
                                ("changed", False, 500)])
        self.assertEqual(len(fails), 3)
        self.assertIn("part, a long list entered, 1500 rows: used 600 of 650 fuel", log.getvalue())

    def test_a_check_that_noted_no_rows_is_a_problem(self):
        used, fails, seen = self.run_all("")
        self.assertEqual((used, len(fails), seen), ({}, 1, []))

    def every_language(self, costs, broken=None):
        """The problems and the log of `every_language`: a run costs `costs` in its language, and the rating
        in the language `broken` fails."""
        def sc_run(argv, settings):
            call = json.loads(argv[-1])
            data = pl.user_data(settings, "machinability")
            language = data["language"]
            if call["entry"] == "rate":
                self.assertEqual(call["params"]["language"], language)
                record = {"shown": "own", "rated": ["own"], "current": {"fingerprint": "f"}}
                with open(pl.user_data_path(settings, "machinability"), "w", encoding="utf-8") as f:
                    json.dump(dict(data, listener=record, **{drawn_rows.KEY: "0123456789abcdef 2 0 14 9"}), f)
                return (None, "exit 1") if language == broken else ({}, None)
            self.assertIn(str(long_lists.ROWS), data[drawn_rows.KEY])
            if "listener" in data:
                self.assertEqual(len(data["listener"]["rated"]), pl.KEEP_DESIGNS)
                want = {"lists": True} if call["entry"] == "intent" else {"state": "other_design"}
            else:
                want = {"rated": False, "state": "not_rated"}
            return {"result": want, "usage": {"fuel_consumed": costs[language]}}, None

        schema = {"properties": {"language": {"oneOf": [{"const": x} for x in costs]}}}
        manifest = {"runtime": {"entries": [{"name": "changed"}, {"name": "rate", "input_schema": schema}]}}
        with tempfile.TemporaryDirectory() as d, mock.patch.object(pl, "sc_run", sc_run), \
                redirect_stdout(io.StringIO()) as log:
            path = os.path.join(d, "p.zip")
            with zipfile.ZipFile(path, "w") as z:
                z.writestr("plugin.json", json.dumps(manifest))
            package = os.path.join(d, "in")
            os.makedirs(package)
            with open(os.path.join(package, "plugin.json"), "w", encoding="utf-8") as f:
                json.dump(manifest, f)
            fails = long_lists.every_language(path, (["sc"], package, "ok"), d, d)
        return fails, log.getvalue()

    def test_every_language_has_its_runs(self):
        fails, log = self.every_language({"en": 1, "ja": 400_000, "uk": 3})
        self.assertEqual(fails, [])
        self.assertIn("to a long list, intent, 1500 rows: 3 languages, the most fuel 400,000 of 500,000: ja", log)
        self.assertIn("a long list entered, 1500 rows: 3 languages, the most fuel 400,000 of 650,000: ja", log)

    def test_one_language_over_its_fuel_or_without_a_rating_is_a_problem(self):
        fails, _ = self.every_language({"en": 1, "ja": 600_000})
        self.assertEqual(len(fails), 3)
        self.assertTrue(all(f.startswith("ja, ") and "over 500000" in f for f in fails), fails)
        fails, _ = self.every_language({"en": 1, "ja": 2}, broken="ja")
        self.assertEqual(fails, ["ja, rate: exit 1"])


if __name__ == "__main__":
    unittest.main()
