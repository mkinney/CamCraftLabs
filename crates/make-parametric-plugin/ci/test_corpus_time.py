"""Tests of the corpus run's time limits with a simulated clock and SolidCraft (CamCraftLabs#1508).
Original code."""
import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import types
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import corpus_check as cc  # noqa: E402

# The slowest of the 36 pieces in six runs of main (2026-12-28): 230 s before its changes, in three
# calls, and 435 s for each run with the 26 changes of 13 groups. Rounded up.
OPEN, CHANGE = 77, 14
GROUPS = [{"id": f"g{k}", "name": f"p{k}", "expression": "2", "unit": "mm", "value": 2.0, "display": "2 mm",
           "ticked": False, "members": [{"param": f"d{k}", "expression": "2", "owner": "Sketch1",
                                         "field": "Width", "sketch": False}]} for k in range(26)]


class SlowSolidCraft:
    """Answers a command script as SolidCraft does, and moves the clock instead of working."""

    def __init__(self, slower):
        self.slower, self.now, self.cut_off = slower, 0.0, 0

    def monotonic(self):
        return self.now

    def run(self, args, timeout, **_):
        steps = []
        if "--results" in args:
            with open(args[args.index("run") + 1], encoding="utf-8") as f:
                steps = json.load(f)["commands"]
        changes = sum(s["command"] == "parameters.change" for s in steps)
        seconds = (OPEN + CHANGE * changes) * self.slower
        self.now += min(seconds, timeout)
        if seconds > timeout:
            self.cut_off += 1
            raise subprocess.TimeoutExpired(args, timeout)
        if steps:
            with open(args[args.index("--json-out") + 1], "w", encoding="utf-8") as f:
                json.dump({"results": self.replies(steps)}, f)
        return types.SimpleNamespace(returncode=0, stderr="")

    @staticmethod
    def replies(steps):
        up, out = False, []
        for step in steps:
            up ^= step["command"] == "parameters.change"  # Each group goes up, then back.
            volume = 110.0 if up else 100.0
            scan = {"groups": GROUPS, "inputs": len(GROUPS), "ticked": 0}
            out.append({"document.inspect": {"timeline": [], "sketches": []},
                        "inspect.measure": {"body_count": 1, "bodies": [],
                                            "total": {"volume_mm3": volume, "area_mm2": volume}},
                        "plugin.run": scan if step["params"].get("entry") == "scan" else {}}
                       .get(step["command"], {}))
        return out


class ASlowMachine(unittest.TestCase):
    def piece(self, slower):
        """Runs one piece of 13 groups with the limits of corpus.json; (exit code, its row, SolidCraft)."""
        with open(os.path.join(HERE, "corpus.json"), encoding="utf-8") as f:
            config = json.load(f)
        config.update(designs=["*.sc"], expected_count=1, one_at_a_time=[], in_pieces={"big.sc": [13, 13]},
                      expected=[{"design": "big.sc", "result": "incomplete", "because": "groups not run"}])
        sc = SlowSolidCraft(slower)
        with tempfile.TemporaryDirectory() as d:
            repo, out, path = (os.path.join(d, n) for n in ("repo", "out", "config.json"))
            os.makedirs(repo)
            with open(os.path.join(repo, "big.sc"), "w", encoding="utf-8"):
                pass
            with open(path, "w", encoding="utf-8") as f:
                json.dump(config, f)
            fake = types.SimpleNamespace(run=sc.run, TimeoutExpired=subprocess.TimeoutExpired)
            with mock.patch.object(cc, "time", sc), mock.patch.object(cc, "subprocess", fake), \
                    mock.patch.object(cc.sequence_check, "make_zip", return_value="z"), \
                    mock.patch.object(cc.sequence_check, "install", return_value=(["s"], "p", "a", [])), \
                    mock.patch.object(cc.plugin_ci, "run", return_value="cli"), \
                    contextlib.redirect_stdout(io.StringIO()):
                code = cc.main(["x", "--config", path, "--solidcraft-repo", repo, "--package", d,
                                "--solidcraft", "s", "--scratch", os.path.join(d, "s"), "--out", out,
                                "--shard", "1/2"])
            with open(os.path.join(out, "corpus.json"), encoding="utf-8") as f:
                return code, json.load(f)["designs"][0], sc

    def test_a_piece_changes_all_its_groups_on_a_machine_two_and_a_half_times_slower(self):
        for slower in (1, 2.5):
            with self.subTest(slower=slower):
                code, row, sc = self.piece(slower)
                self.assertEqual((len(row["tried"]), row["changed"]["ok"], sc.cut_off), (13, 13, 0))
                self.assertEqual((code, row["failures"], "out_of_time" in row), (0, [], False))


if __name__ == "__main__":
    unittest.main()
