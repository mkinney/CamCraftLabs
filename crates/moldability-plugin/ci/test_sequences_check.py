"""Tests of sequences_check.py's wiring (CamCraftLabs#1305). Original tests."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sequences_check  # noqa: E402

plugin_sequences = sequences_check.plugin_sequences

ARGS = ["--zip", "m.zip", "--sequences", "seq", "--designs", "designs",
        "--solidcraft", "solidcraft-cli", "--scratch", "scratch"]


class SequencesCheckTest(unittest.TestCase):
    def run_main(self, fails):
        got = {}
        real = plugin_sequences.sequences

        def fake(zip_path, folder, designs, solidcraft, scratch, plugin_id):
            got.update(zip=zip_path, sequences=folder, designs=designs, solidcraft=solidcraft,
                       scratch=scratch, plugin_id=plugin_id)
            return fails

        plugin_sequences.sequences = fake
        try:
            rc = sequences_check.main(ARGS)
        finally:
            plugin_sequences.sequences = real
        return rc, got

    def test_the_sequences_run_with_the_moldability_plugin_id(self):
        rc, got = self.run_main([])
        self.assertEqual(rc, 0)
        self.assertEqual(got["plugin_id"], "moldability")
        self.assertEqual(got["sequences"], "seq")
        self.assertEqual(got["zip"], "m.zip")
        self.assertEqual(got["designs"], "designs")

    def test_a_failing_sequence_fails_the_step(self):
        rc, _ = self.run_main(["fix-corners-with-fixture-jaw.json: no"])
        self.assertEqual(rc, 1)

    def test_every_flag_is_needed(self):
        with self.assertRaises(SystemExit):
            sequences_check.main(ARGS[:-2])


if __name__ == "__main__":
    unittest.main()
