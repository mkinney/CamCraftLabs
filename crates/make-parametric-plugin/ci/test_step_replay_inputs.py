"""Malformed STEP replay inputs stay local to their pair (CamCraftLabs#979). Original code."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import step_replay_check as rc  # noqa: E402


class ScriptInputs(unittest.TestCase):
    def test_non_object_roots_name_the_file(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "bad.json"
            for value in ([], [1], None, True, 42, "script"):
                with self.subTest(value=value):
                    path.write_text(json.dumps(value), encoding="utf-8")
                    with self.assertRaises(rc.CheckError) as caught:
                        rc.commands_of(str(path))
                    self.assertIn(str(path), str(caught.exception))
                    self.assertIn("object", str(caught.exception))

    def test_both_command_lists_require_objects(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "bad.json"
            for key in ("commands", "design"):
                for value in (None, {}, "commands", [], [None], [1], [[]],
                              [{"command": "solid.box"}, "bad"]):
                    with self.subTest(key=key, value=value):
                        path.write_text(json.dumps({key: value}), encoding="utf-8")
                        with self.assertRaises(rc.CheckError) as caught:
                            rc.commands_of(str(path))
                        self.assertIn(str(path), str(caught.exception))

    def test_bad_first_pair_does_not_stop_valid_second_pair_or_summary(self):
        # The subprocess stub supplies geometry replies; all checker logic and file I/O run.
        stub = '''#!/usr/bin/env python3
import json
import pathlib
import sys
args = sys.argv[1:]
if "--json-out" in args:
    out = pathlib.Path(args[args.index("--json-out") + 1])
    if args[0] == "eval":
        names = ["replay__Part", "Part"] if "imported" in args[1] else ["Part"]
        payload = {"bodies": [{"name": n} for n in names]}
    else:
        payload = [{"a": {"name": "replay__Part", "volume_mm3": 1},
                    "b": {"name": "Part", "volume_mm3": 1},
                    "difference": {"volume_mm3": 0, "volume_percent": 0,
                                   "bbox_min": [0, 0, 0], "bbox_max": [0, 0, 0]},
                    "identical": True, "verdict": "identical within 0.01 mm"}]
    out.write_text(json.dumps(payload), encoding="utf-8")
'''
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            sc = root / "solidcraft-stub"
            sc.write_text(stub, encoding="utf-8")
            sc.chmod(0o700)
            (root / "part.step").write_text("", encoding="utf-8")
            (root / "good.json").write_text(json.dumps({
                "commands": [{"command": "solid.box", "params": {}}]
            }), encoding="utf-8")
            pairs = [{"step": "part.step", "script": name}
                     for name in ("bad.json", "good.json")]
            (root / "pairs.json").write_text(json.dumps(pairs), encoding="utf-8")
            for bad in ([], {"design": [None]}):
                with self.subTest(bad=bad):
                    (root / "bad.json").write_text(json.dumps(bad), encoding="utf-8")
                    summary = root / "summary.md"
                    summary.unlink(missing_ok=True)
                    run = subprocess.run([
                        sys.executable, "-I", rc.__file__, "--pairs", str(root / "pairs.json"),
                        "--solidcraft", str(sc), "--scratch", str(root / "scratch")
                    ], env={**os.environ, "GITHUB_STEP_SUMMARY": str(summary)},
                        capture_output=True, text=True, check=False)
                    self.assertEqual(run.returncode, 1, run.stderr)
                    self.assertIn("00-bad: FAILED", run.stdout)
                    self.assertIn(str(root / "bad.json"), run.stdout)
                    self.assertIn("01-good: ok", run.stdout)
                    self.assertIn("Part: volume", run.stdout)
                    self.assertNotIn("Traceback", run.stderr)
                    text = summary.read_text(encoding="utf-8")
                    self.assertIn("STEP fixtures, replay and compare", text)
                    self.assertIn("00-bad:", text)
                    self.assertNotIn("01-good:", text)


if __name__ == "__main__":
    unittest.main()
