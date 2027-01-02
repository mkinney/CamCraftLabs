"""Tests that every Rust test of the workspace runs, once (CamCraftLabs#1125). Original tests."""

import re
import unittest
from pathlib import Path

from lanes import group_lanes
from scope import code_of, is_text
from shards import NAMES, REST, SHARDS, commands, problems

ROOT = Path(__file__).resolve().parents[2]
CI = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
JOBS = re.split(r"(?m)^  ([\w-]+):\n", CI[CI.index("\njobs:\n") + 7:])
JOBS = dict(zip(JOBS[1::2], JOBS[2::2]))


# A small workspace: the packages that the shards name, and some others.
SPACE = {"mold": ["a", "b", "c"], "machinability-web": ["a", "b", "c", "d"], "refs": ["x"], "findings": [], **{name: ["x"] for part in SHARDS.values() for name in part}}


def runs(space: dict) -> list[list[str]]:
    return [command for shard in NAMES for command in commands(shard, space)]


class Shards(unittest.TestCase):
    """`shards.py check` (in `rust_lint`) holds the real workspace to the same rules."""

    def test_everything_runs_once(self):
        self.assertEqual(problems(runs(SPACE), SPACE), [])

    def test_a_new_package_and_a_new_test_file_need_no_list(self):
        space = {**SPACE, "a-new-crate": [], "mold": ["a", "b", "b2", "c"]}
        self.assertEqual(problems(runs(space), space), [])
        self.assertIn("a-new-crate", commands(REST, space)[0])

    def test_what_is_left_out_is_found(self):
        self.assertEqual(problems(runs(SPACE), {**SPACE, "left-out": []}), ["left-out all: runs 0 times"])
        self.assertEqual(problems(runs(SPACE), {**SPACE, "mold": ["a", "b", "c", "d"]}), ["mold d: runs 0 times"])
        for what in ("--lib", "--bins", "--doc"):
            less = [[arg for arg in args if arg != what] for args in runs(SPACE)]
            self.assertIn(f"mold {what}: runs 0 times", problems(less, SPACE))

    def test_what_runs_twice_or_is_gone_is_found(self):
        self.assertEqual(problems([*runs(SPACE), ["-p", "refs"]], SPACE), ["refs all: runs 2 times"])
        self.assertEqual(problems([*runs(SPACE), ["-p", "gone"]], SPACE), ["gone all: not in the workspace"])

    def test_a_shard_without_a_package_is_found(self):
        self.assertTrue(problems([*runs(SPACE), []], SPACE))


class TheWorkflow(unittest.TestCase):
    def test_the_matrix_is_the_shards(self):
        found = re.search(r"(?m)^        shard: \[(.*)\]$", JOBS["rust_tests"])
        self.assertEqual(sorted(found.group(1).split(", ")), sorted(NAMES))
        self.assertIn("fail-fast: false", JOBS["rust_tests"])
        self.assertIn('python3 -I scripts/workflows/shards.py run "$SHARD"', JOBS["rust_tests"])
        self.assertIn("python3 -I scripts/workflows/shards.py check", JOBS["rust_lint"])

    def test_no_other_job_runs_a_whole_package_again(self):
        # What the other jobs run is one test file with its containers, tools or fresh input
        # (`--test`), or the reader's own workspace (`--manifest-path`).
        for job, body in JOBS.items():
            for line in body.splitlines():
                if "cargo test" in line and not line.lstrip().startswith("#") and job != "rust_tests":
                    self.assertRegex(line, r"cargo test .*(--test |--manifest-path |--no-run)", job)

    def test_each_lane_that_builds_rust_also_starts_the_rust_tests(self):
        # The lanes left their own `cargo test` to rust_tests, so what starts them must start it.
        code = code_of(str(ROOT))
        for key, lane in group_lanes("ci").items():
            if any("cargo " in JOBS[job] for job in lane.jobs):
                for glob in (*lane.pull_request, *lane.push):
                    path = glob.replace("**", "x").replace("*", "x")
                    self.assertFalse(is_text(path, code), (key, glob))
                    self.assertFalse(path.startswith("data/glossary/"), (key, glob))


if __name__ == "__main__":
    unittest.main()
