"""Tests of the lane registry and of the folded workflows' path lists (CamCraftLabs#860).

The folded workflows (ci.yml, nightly.yml, plugin-release.yml) start a job only
when `scripts/workflows/lanes.py` says its lane changed. These tests hold the
fold to its promise: the `paths:` lists of the workflows are exactly the unions
of the registry, so no check loses its trigger, and the decision rules behave
as the old workflows did. Original tests.
"""

import os
import re
import unittest

from lanes import LANES, decide, glob_to_regex, group_lanes, matches, union
from scope import FLAGS

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
WORKFLOWS = os.path.join(ROOT, ".github", "workflows")


def workflow_paths(name: str, trigger: str) -> list[str]:
    """The `paths:` list one trigger of a workflow file gives (empty when none)."""
    with open(os.path.join(WORKFLOWS, name), encoding="utf-8") as handle:
        text = handle.read()
    on = text[text.index("\non:\n") + len("\non:\n"):]
    mark = re.search(r"(?m)^[a-z]", on)
    if mark:
        on = on[:mark.start()]
    block = re.search(rf"(?m)^  {trigger}:\n((?:    .*\n|\n)*)", on)
    if not block:
        return []
    paths = re.search(r"(?m)^    paths:\n((?:      .*\n)*)", block.group(1))
    if not paths:
        return []
    return re.findall(r'(?m)^      - "([^"]+)"$', paths.group(1))


class Decide(unittest.TestCase):
    def test_dispatch_and_schedule_run_every_lane(self):
        for group in ("ci", "nightly", "plugin_release"):
            for event in ("workflow_dispatch", "schedule"):
                flags = decide(group, event=event, ref="refs/heads/main", changed=None)
                self.assertTrue(all(flags.values()), (group, event))
                self.assertEqual(set(flags), {k for k, v in LANES.items() if v.group == group})

    def test_a_run_by_hand_can_ask_for_one_lane(self):
        def ask(event, only):
            flags = decide("nightly", event=event, ref="", changed=None, only=only)
            return {key for key, value in flags.items() if value}
        every = set(group_lanes("nightly"))
        self.assertEqual(ask("workflow_dispatch", "windows"), {"windows"})
        self.assertEqual(ask("workflow_dispatch", "all"), every)
        self.assertEqual(ask("schedule", "windows"), every)
        with self.assertRaises(ValueError):
            ask("workflow_dispatch", "window")

    def test_windows_never_runs_on_a_pull_request_or_a_push(self):
        for event in ("pull_request", "push"):
            flags = decide("nightly", event=event, ref="refs/heads/main", changed=None)
            self.assertFalse(flags["windows"], event)

    def test_pull_request_uses_the_lane_paths(self):
        flags = decide("nightly", event="pull_request", ref="", changed=["rules/haas-ngc-mill.toml"])
        self.assertTrue(flags["nclint_lane"])
        self.assertFalse(flags["nc_sim"])
        self.assertFalse(flags["foldin"])
        self.assertFalse(flags["stale_prs"])

    def test_pull_request_without_lane_paths_runs_nothing(self):
        flags = decide("ci", event="pull_request", ref="", changed=["docs/README-typo.md"])
        self.assertFalse(any(flags.values()))

    def test_push_runs_only_the_lanes_with_a_push_trigger(self):
        flags = decide("nightly", event="push", ref="refs/heads/main", changed=["crates/camcraft-clcheck/src/lib.rs"])
        self.assertTrue(flags["foldin"])
        self.assertFalse(flags["nclint_lane"])
        self.assertFalse(flags["stale_prs"])

    def test_push_without_a_diff_runs_every_push_lane(self):
        flags = decide("nightly", event="push", ref="refs/heads/main", changed=None)
        self.assertTrue(flags["foldin"])
        self.assertFalse(flags["nclint_lane"])

    def test_tag_push_runs_the_nc_lint_build_and_nothing_else(self):
        flags = decide("plugin_release", event="push", ref="refs/tags/nc-lint-v0.5.0", changed=None)
        self.assertTrue(flags["nclint_build"])
        self.assertFalse(flags["tooling"])

    def test_a_tag_never_starts_the_plugin_tooling(self):
        flags = decide("plugin_release", event="push", ref="refs/tags/other-v1", changed=["x"])
        self.assertFalse(flags["tooling"])
        self.assertFalse(flags["nclint_build"])

    def test_an_unknown_event_runs_nothing(self):
        for group in ("ci", "nightly", "plugin_release"):
            flags = decide(group, event="release", ref="", changed=["x"])
            self.assertFalse(any(flags.values()))


class Globs(unittest.TestCase):
    def test_star_stays_within_a_path_part(self):
        self.assertTrue(glob_to_regex("crates/nc-lint/**").match("crates/nc-lint/src/main.rs"))
        self.assertFalse(glob_to_regex("crates/nc-lint/**").match("crates/nc-lint-x/src/main.rs"))
        self.assertTrue(glob_to_regex("Cargo.*").match("Cargo.lock"))
        self.assertFalse(glob_to_regex("Cargo.*").match("other/Cargo.lock"))
        self.assertTrue(glob_to_regex("lane/nc-sim*").match("lane/nc-sim-rs274.sh"))
        self.assertTrue(glob_to_regex("crates/camcraft-*/**").match("crates/camcraft-clcheck/x.rs"))

    def test_matches_lists_every_matching_glob_once(self):
        found = matches(["rules/a.toml", "rules/b.toml"], ("rules/**", "lane/**"))
        self.assertEqual(found, ["rules/**"])


class UnionsMatchTheWorkflows(unittest.TestCase):
    """The folded workflows' `paths:` lists are exactly the registry's unions."""

    def test_nightly_pull_request(self):
        self.assertEqual(set(workflow_paths("nightly.yml", "pull_request")),
                         set(union("nightly", "pull_request")))

    def test_nightly_push(self):
        self.assertEqual(set(workflow_paths("nightly.yml", "push")),
                         set(union("nightly", "push")))

    def test_plugin_release_pull_request(self):
        self.assertEqual(set(workflow_paths("plugin-release.yml", "pull_request")),
                         set(union("plugin_release", "pull_request")))

    def test_plugin_release_push(self):
        self.assertEqual(set(workflow_paths("plugin-release.yml", "push")),
                         set(union("plugin_release", "push")))

    def test_ci_has_no_path_filter(self):
        # ci.yml runs on every pull request and push (its `rust` job is the
        # required check); the lanes gate themselves, the workflow does not.
        for trigger in ("pull_request", "push"):
            block = re.search(rf"(?m)^  {trigger}:\n((?:    .*\n|\n)*)",
                              open(os.path.join(WORKFLOWS, "ci.yml"), encoding="utf-8").read())
            self.assertIsNotNone(block, trigger)
            self.assertNotIn("paths:", block.group(1))

    def test_every_lane_of_a_group_is_in_the_groups_union(self):
        for group in ("nightly", "plugin_release"):
            merged = set(union(group, "pull_request")) | set(union(group, "push"))
            for key, lane in group_lanes(group).items():
                for path in lane.pull_request + lane.push:
                    self.assertIn(path, merged, (key, path))


class ChangesJobCoversTheLanes(unittest.TestCase):
    """Every lane of a group is an output of that workflow's `changes` job, and
    every `needs.changes.outputs` reference of the workflow is a lane of it."""

    def test_outputs_and_references(self):
        for group, name in (("ci", "ci.yml"), ("nightly", "nightly.yml"),
                            ("plugin_release", "plugin-release.yml")):
            with open(os.path.join(WORKFLOWS, name), encoding="utf-8") as handle:
                text = handle.read()
            keys = set(group_lanes(group))
            for key in keys:
                self.assertIn(f"      {key}: ${{{{ steps.lanes.outputs.{key} }}}}", text, (name, key))
            if group == "ci":  # the two flags of scope.py (CamCraftLabs#1125)
                for key in FLAGS:
                    self.assertIn(f"      {key}: ${{{{ steps.scope.outputs.{key} }}}}", text, key)
                keys |= set(FLAGS)
            used = set(re.findall(r"needs\.changes\.outputs\.([a-z0-9_]+)", text))
            self.assertEqual(used, keys, name)

    def test_every_gated_job_has_its_gate(self):
        # Each job of a folded workflow starts with the gate of its lane; the
        # job names are in the registry (lanes.py) of the fold.
        for group, name in (("ci", "ci.yml"), ("nightly", "nightly.yml"),
                            ("plugin_release", "plugin-release.yml")):
            with open(os.path.join(WORKFLOWS, name), encoding="utf-8") as handle:
                text = handle.read()
            for key, lane in group_lanes(group).items():
                for job in lane.jobs:
                    self.assertRegex(text, rf"(?m)^  {re.escape(job)}:\n(?:    .*\n)*?    if: needs\.changes\.outputs\.{key} ==")


if __name__ == "__main__":
    unittest.main()
