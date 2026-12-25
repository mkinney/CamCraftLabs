"""Tests of the sequence parts that check an update without a restart (CamCraftLabs#462): a
sequence's `user_data` and a step's `absent` (plugin_sequences.py). Original code.
Run: python3 -I -m unittest discover -s crates/machinability-plugin/ci -p 'test_*.py'
"""
import importlib.util
import json
import os
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
CRATE = os.path.join(HERE, "..")
SPEC = importlib.util.spec_from_file_location("plugin_sequences", os.path.join(HERE, "plugin_sequences.py"))
seq = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(seq)

RATE = {"result": {"findings": [{"rule_id": "MACH-SHARP-CORNER", "row": "1|0.1"}]}}


class Update(unittest.TestCase):
    def test_an_absent_key_must_not_be_in_the_reply(self):
        steps = [{"entry": "rate", "expect": {"score": 100}, "absent": ["update_note"]}]
        self.assertEqual(seq.check_steps(steps, [{"result": {"score": 100}}], None), [])
        fails = seq.check_steps(steps, [{"result": {"score": 100, "update_note": "x"}}], None)
        self.assertEqual(len(fails), 1)
        self.assertIn("update_note", fails[0])

    def test_a_sequence_starts_with_its_user_data_in_every_run(self):
        # A sequence with a row reference runs its first steps twice, each time as after the
        # update: from the older version's data.
        old = {"settings": {"material": "aluminum-6061"}}
        ref = {"$row": {"step": 1, "rule": "MACH-SHARP-CORNER"}}
        steps = [{"entry": "rate"}, {"entry": "show", "params": {"row": ref}}]
        seen = []

        def solidcraft(argv, env, **_):
            path = os.path.join(env["SOLIDCRAFT_SETTINGS_DIR"], "plugin-user-data", "machinability.json")
            if os.path.isfile(path):
                with open(path, encoding="utf-8") as f:
                    seen.append(json.load(f))
            else:
                seen.append(None)
            return mock.Mock(returncode=0, stdout=json.dumps([RATE, {"result": {}}]), stderr="")
        for data, want in [({"user_data": old}, [old, old]), ({}, [None, None])]:
            seen.clear()
            with tempfile.TemporaryDirectory() as d, mock.patch.object(seq.subprocess, "run", solidcraft):
                fails = seq.sequence(dict(data, design="clean.sc", steps=steps), ["sc"],
                                     "/p/machinability", "HASH", d, d)
            self.assertEqual(fails, [])
            self.assertEqual(seen, want)

    def test_the_update_sequence_expects_the_plugins_own_note(self):
        with open(os.path.join(CRATE, "sequence-tests", "update-without-restart.json"), encoding="utf-8") as f:
            s = json.load(f)
        notes = [step["expect"].get("update_note") for step in s["steps"] if "entry" in step]
        self.assertEqual([n is not None for n in notes], [True, True, False, False])
        with open(os.path.join(CRATE, "src", "text", "en", "p_to_z.rs"), encoding="utf-8") as f:
            self.assertIn(f'("status.updated", {json.dumps(notes[0])}),', f.read())
        # No version in the data: 0.2.2 and older stored none.
        self.assertNotIn("update", s["user_data"])


if __name__ == "__main__":
    unittest.main()
