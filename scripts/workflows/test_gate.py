"""Tests of the last job of ci.yml, of the runs that are cancelled, and of the build profile (CamCraftLabs#1125).

Original tests; they read ci.yml as text (no YAML parser in the standard library).
"""

import re
import tomllib
import unittest
from pathlib import Path

from gate import SCOPE_JOBS, flag_of_job, problems
from lanes import group_lanes
from scope import FLAGS

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"
CI = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")


def jobs() -> dict[str, str]:
    """The jobs of ci.yml and their text."""
    parts = re.split(r"(?m)^  ([\w-]+):\n", CI[CI.index("\njobs:\n") + 7:])
    return dict(zip(parts[1::2], parts[2::2]))


def green(**flags: str) -> dict:
    """The needs of a run where each job did what its flag says; every flag is `true` but those given."""
    gated = flag_of_job()
    outputs = {key: flags.get(key, "true") for key in set(gated.values())}
    needs = {job: {"result": "success", "outputs": {}} for job in jobs() if job != "rust"}
    for job, key in gated.items():
        needs[job]["result"] = "success" if outputs[key] == "true" else "skipped"
    needs["changes"]["outputs"] = outputs
    return needs


class Gate(unittest.TestCase):
    def test_all_green_passes(self):
        self.assertEqual(problems(green()), [])

    def test_a_job_that_its_lane_did_not_start_may_be_skipped(self):
        self.assertEqual(problems(green(rust="false", glossary_terms="false", mold_make="false")), [])

    def test_a_needed_job_that_was_skipped_is_an_error(self):
        for job in jobs():
            if job not in ("rust", "changes"):
                needs = green()
                needs[job]["result"] = "skipped"
                self.assertEqual(problems(needs), [f"{job}: skipped"])

    def test_a_job_that_failed_or_was_cancelled_is_an_error_whatever_its_lane_says(self):
        for result in ("failure", "cancelled"):
            for flag in ("true", "false"):
                needs = green(rust=flag)
                needs["rust_tests"]["result"] = result
                self.assertEqual(problems(needs), [f"rust_tests: {result}"])

    def test_nothing_passes_when_the_lanes_are_not_known(self):
        for result in ("failure", "cancelled", "skipped"):
            needs = green()
            needs["changes"]["result"] = result
            self.assertTrue(problems(needs))
        self.assertTrue(problems({}))

    def test_a_missing_or_strange_flag_is_an_error(self):
        for value in ("", "True", None):
            needs = green(rust="false")
            needs["changes"]["outputs"]["rust"] = value
            self.assertTrue(any("rust_tests" in line for line in problems(needs)), value)
        needs = green(rust="false")
        del needs["changes"]["outputs"]["rust"]
        self.assertTrue(problems(needs))

    def test_a_job_that_the_gate_does_not_need_is_an_error(self):
        needs = green()
        del needs["mold_make"]
        self.assertEqual(problems(needs), ["mold_make: not in the needs of this job"])


class TheWorkflow(unittest.TestCase):
    def test_the_required_check_needs_every_other_job_and_always_runs(self):
        body = jobs()["rust"]
        block = re.search(r"(?m)^    needs:\n((?:      - .*\n)+)", body)
        self.assertEqual(sorted(re.findall(r"- (.+)", block.group(1))), sorted(set(jobs()) - {"rust"}))
        self.assertRegex(body, r"(?m)^    if: always\(\)$")
        self.assertIn("python3 -I scripts/workflows/gate.py", body)
        self.assertIn("NEEDS: ${{ toJSON(needs) }}", body)

    def test_no_job_hides_its_failure(self):
        # `continue-on-error` on a job gives `success` to the gate. (A step may have it.)
        self.assertNotRegex(CI, r"(?m)^    continue-on-error:")

    def test_each_job_starts_on_the_flag_that_the_gate_reads(self):
        gated = flag_of_job()
        for job, body in jobs().items():
            if job == "rust":
                continue
            found = re.search(r"(?m)^    if: (.*)$", body)
            want = f"needs.changes.outputs.{gated[job]} == 'true'" if job in gated else None
            self.assertEqual(found and found.group(1), want, job)

    def test_the_flags_of_the_scope_are_not_lanes(self):
        self.assertEqual(set(SCOPE_JOBS), set(FLAGS))
        self.assertFalse(set(SCOPE_JOBS) & set(group_lanes("ci")))

    def test_only_the_run_of_an_older_head_of_a_pull_request_is_cancelled(self):
        for name in ("ci.yml", "nightly.yml", "plugin-release.yml"):
            text = (WORKFLOWS / name).read_text(encoding="utf-8")
            block = re.search(r"(?m)^concurrency:\n((?:  .*\n)+)", text)
            self.assertIsNotNone(block, name)
            # A run without a pull request has its run id: no other run is in its group.
            self.assertRegex(block.group(1), r"  group: [a-z-]+-\$\{\{ github\.event\.pull_request\.number "
                                             r"\|\| github\.run_id \}\}\n", name)
            self.assertIn("  cancel-in-progress: ${{ github.event_name == 'pull_request' }}\n", block.group(1), name)
        groups = re.findall(r"(?m)^  group: ([a-z-]+)-\$",
                            "".join((WORKFLOWS / n).read_text(encoding="utf-8")
                                    for n in ("ci.yml", "nightly.yml", "plugin-release.yml")))
        self.assertEqual(len(set(groups)), 3, "two workflows of one pull request must not cancel each other")

    def test_only_main_saves_the_rust_cache_and_in_one_job(self):
        action = (ROOT / ".github/actions/rust-cache/action.yml").read_text(encoding="utf-8")
        self.assertEqual(re.findall(r"uses: (actions/cache\S*)@", action), ["actions/cache/restore"])
        saves = [(job, body) for job, body in jobs().items() if "actions/cache/save@" in body]
        self.assertEqual([job for job, _ in saves], ["rust_tests"])
        for step in re.split(r"(?m)^      - ", saves[0][1]):
            if "actions/cache/save@" in step:
                self.assertTrue(step.startswith("if: github.ref == 'refs/heads/main' &&"), step)


class Profile(unittest.TestCase):
    def test_the_test_builds_keep_their_checks(self):
        profile = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["profile"]
        self.assertEqual(set(profile), {"dev"}, "`test` inherits `dev`; `release` is what ships")
        own = profile["dev"]
        for table in [own, *own.get("package", {}).values()]:
            self.assertFalse({"debug-assertions", "overflow-checks", "panic"} & set(table), table)
        # At the top level an opt-level would not turn the checks off either, but only the geometry
        # crates gain more than the longer build costs.
        self.assertNotIn("opt-level", own)
        for name in ("mold", "machinability"):
            self.assertEqual(own["package"][name], {"opt-level": 2})


if __name__ == "__main__":
    unittest.main()
