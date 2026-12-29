"""Tests of listener_check.py (CamCraftLabs#1515): the first page runs with every saved material,
process and language, over a stand-in for SolidCraft. Original tests."""

import io
import json
import os
import sys
import tempfile
import threading
import unittest
import zipfile
from contextlib import redirect_stdout
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import listener_check as lc  # noqa: E402

LISTS = {"language": ["en", "de", "hu"], "material": ["pp", "aluminium-a356", "rubber"],
         "process": ["injection", "gravity-permanent", "zamak-gravity"]}
# What each choice costs in the stand-in, over a page of 300,000.
COST = {"hu": 50_000, "de": 20_000, "rubber": 9_000, "aluminium-a356": 5_000, "zamak-gravity": 7_000, "xyz": 1_000}


def release(folder):
    """A release zip whose manifest offers [`LISTS`]."""
    fields = {k: {"oneOf": [{"const": c, "title": c} for c in v]} for k, v in LISTS.items()}
    fields["pull_xyz"] = {"type": "string"}
    entries = [{"name": "show"}, {"name": "check", "input_schema": {"properties": fields}}]
    path = os.path.join(folder, "p.zip")
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("plugin.json", json.dumps({"id": "moldability", "runtime": {"entries": entries}}))
    return path


class SavedSettings(unittest.TestCase):
    def run_all(self, bad=None):
        """The problems, the log and the saved settings of each run; the run `bad` accepts fails."""
        seen = []
        lock = threading.Lock()

        def page(_sc, _installed, _approval, fuel, _design, settings, want):
            self.assertEqual((fuel, want), (500_000, {"checked": False}))
            data = lc.pl.user_data(settings, "moldability")
            self.assertEqual(data["language"], data["settings"]["language"])
            folder = os.path.relpath(settings, root)
            with lock:
                seen.append((folder, data["settings"], data.get("failed")))
            if bad and bad(data["settings"]):
                return None, "out of fuel"
            return 300_000 + sum(COST.get(v, 0) for v in data["settings"].values()), None

        with tempfile.TemporaryDirectory() as d, mock.patch.object(lc.pl, "first_page", page):
            root, log = os.path.join(d, "s"), io.StringIO()
            with redirect_stdout(log):
                fails = lc.saved_settings(release(d), ("sc", "in", "ok"), "draft.sc", root)
        return fails, log.getvalue(), seen

    def test_every_material_and_process_runs_in_every_language(self):
        fails, log, seen = self.run_all()
        self.assertEqual(fails, [])
        for field in ("material", "process"):
            pairs = {(s["language"], s[field]) for _, s, _ in seen}
            self.assertEqual(pairs, {(x, y) for x in LISTS["language"] for y in LISTS[field]}, field)
        # The runs go side by side, so no two share a settings folder.
        self.assertEqual(len({f for f, _, _ in seen}), len(seen))
        self.assertIn(dict(lc.REVIEW, language="en"), [s for _, s, _ in seen])
        # The slowest with a free direction, once alone and once after a failed check of another design.
        slowest = dict({"language": "hu", "material": "rubber", "process": "zamak-gravity"}, **lc.FREE)
        last = [f and f["design"] for _, s, f in seen if s == slowest]
        self.assertEqual(sorted(last, key=str), [None, "another-design"])
        self.assertIn("the most fuel 367,000 of 500,000: hu", log)

    def test_one_run_out_of_fuel_fails_the_check(self):
        fails, _, _ = self.run_all(lambda s: s["language"] == "de" and s["material"] == "rubber")
        self.assertTrue(fails)
        self.assertTrue(all("out of fuel" in f and "de" in f and "rubber" in f for f in fails), fails)

    def test_a_failed_check_has_a_shape_only_when_one_is_compared(self):
        plain = lc.failed("en", "never-checked")
        self.assertNotIn("shape", plain)
        self.assertEqual(lc.failed("en", "never-checked", "s"), dict(plain, shape="s", first=lc.FIRST))

    def test_the_lists_are_those_of_the_check_dialog(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(lc.dialog(release(d)), LISTS)
        with self.assertRaises(ValueError):
            lc.lists_of({"runtime": {"entries": [{"name": "show"}]}})


if __name__ == "__main__":
    unittest.main()
