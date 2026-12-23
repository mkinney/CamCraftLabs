"""Tests that every Rust test of the workspace runs, once (CamCraftLabs#1125). Original tests."""

import re
import unittest
from pathlib import Path

from lanes import group_lanes
from scope import code_of, is_text
from shards import REST, SHARDS, members, problems, shards

ROOT = Path(__file__).resolve().parents[2]
CI = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
JOBS = re.split(r"(?m)^  ([\w-]+):\n", CI[CI.index("\njobs:\n") + 7:])
JOBS = dict(zip(JOBS[1::2], JOBS[2::2]))


class Shards(unittest.TestCase):
    def test_every_package_is_in_one_shard(self):
        self.assertEqual(problems(shards(members()), members()), [])

    def test_a_new_package_goes_to_the_rest(self):
        parts = shards([*members(), "a-new-crate"])
        self.assertIn("a-new-crate", parts[REST])
        self.assertEqual(problems(parts, [*members(), "a-new-crate"]), [])

    def test_a_package_left_out_or_named_twice_is_found(self):
        parts = shards(members())
        self.assertEqual(problems(parts, [*members(), "left-out"]), ["left-out: in 0 shards"])
        parts[REST].append("mold")
        self.assertEqual(problems(parts, members()), ["mold: in 2 shards"])

    def test_a_package_that_is_gone_is_found(self):
        packages = [name for name in members() if name != "mold"]
        self.assertEqual(problems(shards(packages), packages), ["mold: no package of the workspace"])


class TheWorkflow(unittest.TestCase):
    def test_the_matrix_is_the_shards(self):
        found = re.search(r"(?m)^        shard: \[(.*)\]$", JOBS["rust_tests"])
        self.assertEqual(sorted(found.group(1).split(", ")), sorted([*SHARDS, REST]))
        self.assertIn("fail-fast: false", JOBS["rust_tests"])
        self.assertIn('cargo test $(python3 -I scripts/workflows/shards.py args "$SHARD")', JOBS["rust_tests"])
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
