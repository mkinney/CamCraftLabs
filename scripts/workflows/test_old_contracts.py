"""The folded workflows keep every trigger of the old ones (CamCraftLabs#860, review of PR #875).

`test_lanes.py` compares the folded workflows with the registry (`lanes.py`); a path
lost from both cannot show there. This file holds the registry to the ORIGINAL
contracts instead: `OLD` is the `on:` block of each workflow file before the fold,
copied from this repository at the parent of the fold commit
(`git show 53b2c0e50^:.github/workflows/<name>`). For every old path glob, event,
branch, tag, schedule and dispatch, the lane that took the file over must still
start, and the workflow that holds the lane must still let the event through.
An old file's reference to itself (`.github/workflows/<old>.yml`) is now the
workflow that holds the lane. Original tests.
"""

import os
import re
import unittest

from lanes import LANES, decide, matches

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
WORKFLOWS = os.path.join(ROOT, ".github", "workflows")

HOLDER = {"ci": "ci.yml", "nightly": "nightly.yml", "plugin_release": "plugin-release.yml"}

# The old workflow files that were not split into lanes, and where their triggers live now.
# ci.yml and hygiene.yml ran on every pull request and push to main: ci.yml still does
# (test_lanes.py, test_ci_has_no_path_filter). labs-site.yml and support-intake.yml stayed.
WHOLE = {"ci.yml": "ci.yml", "hygiene.yml": "ci.yml",
         "labs-site.yml": "labs-site.yml", "support-intake.yml": "support-intake.yml"}

# The lane files before the fold: their events, and the `paths:` of pull_request and push
# (None: the file had no such trigger). Every old push had `branches: [main]`, except the
# tag push of nclint-release.yml (`tags: ["nc-lint-v*"]`, no paths).
OLD = {
    "cl-check-indexed.yml": {
        "events": ["workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/cl-check-indexed.yml", "Cargo.lock", "Cargo.toml", "crates/cl-check/**",
                         "crates/camproj-cache/**", "pilot/clcheck/**"],
        "push": None,
    },
    "clcheck-multiaxis-lane.yml": {
        "events": ["schedule", "workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/clcheck-multiaxis-lane.yml", "Cargo.*", "crates/cl-check/**",
                         "crates/camproj-cache/**", "crates/camcraft-clcheck/**", "pilot/clcheck/multiaxis/**"],
        "push": None,
    },
    "docs-i18n-pilot.yml": {
        "events": ["pull_request", "push"],
        "pull_request": ["tools/docs-i18n/**", "pilot/docs-i18n/**", "pilot/scbook/**",
                         ".github/workflows/docs-i18n-pilot.yml"],
        "push": ["tools/docs-i18n/**", "pilot/docs-i18n/**", "pilot/scbook/**", ".github/workflows/docs-i18n-pilot.yml"],
    },
    "docs-i18n.yml": {
        "events": ["pull_request", "push"],
        "pull_request": ["tools/docs-i18n/**", "scripts/glossary/**", "data/glossary/**",
                         ".github/ISSUE_TEMPLATE/docs-feedback.yml", ".github/workflows/docs-i18n.yml"],
        "push": ["tools/docs-i18n/**", "scripts/glossary/**", "data/glossary/**",
                 ".github/ISSUE_TEMPLATE/docs-feedback.yml", ".github/workflows/docs-i18n.yml"],
    },
    "foldin.yml": {
        "events": ["pull_request", "push", "schedule", "workflow_dispatch"],
        "pull_request": ["crates/camcraft-*/**", "scripts/foldin-check.sh", ".github/workflows/foldin.yml",
                         "docs/fold-in.md"],
        "push": ["crates/camcraft-*/**", "scripts/foldin-check.sh", ".github/workflows/foldin.yml"],
    },
    "gcode-rebuild-lane.yml": {
        "events": ["workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/gcode-rebuild-lane.yml", "crates/gcode-sim/**",
                         "crates/machinability-web/src/**", "tools/gcode-rebuild/**",
                         "tools/mold-make/install-solidcraft.sh"],
        "push": None,
    },
    "interpreter-isolation.yml": {
        "events": ["pull_request", "workflow_dispatch"],
        "pull_request": ["lane/**", "harness/postcheck-rs274/**", ".github/workflows/interpreter-isolation.yml"],
        "push": None,
    },
    "machinability-plugin.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/machinability-plugin.yml", "Cargo.*", "crates/machinability-plugin/**",
                         "crates/machinability-web/**", "crates/machinability/**", "crates/findings/**",
                         "crates/plugin-panel/**", "data/machinability/**", "build-support/**",
                         "tools/solidcraft-parts/**", "tools/step-reader/**"],
        "push": [".github/workflows/machinability-plugin.yml", "Cargo.*", "crates/machinability-plugin/**",
                 "crates/machinability-web/**", "crates/machinability/**", "crates/findings/**",
                 "crates/plugin-panel/**", "data/machinability/**", "build-support/**",
                 "tools/solidcraft-parts/**", "tools/step-reader/**"],
    },
    "machinability-web.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/machinability-web.yml", ".github/actions/design-reader/**",
                         "tools/mold-parts/designs/**", "data/mold/solidcraft/**", "Cargo.*",
                         "crates/machinability-web/**", "crates/machinability-sc/**", "crates/machinability/**",
                         "crates/findings/Cargo.toml", "crates/nclint-web/web/smoke-server.mjs",
                         "data/machinability/**", "build-support/**", "tools/solidcraft-parts/designs/**"],
        "push": [".github/workflows/machinability-web.yml", ".github/actions/design-reader/**",
                 "tools/mold-parts/designs/**", "data/mold/solidcraft/**", "Cargo.*",
                 "crates/machinability-web/**", "crates/machinability-sc/**", "crates/machinability/**",
                 "crates/findings/Cargo.toml", "crates/nclint-web/web/smoke-server.mjs",
                 "data/machinability/**", "build-support/**", "tools/solidcraft-parts/designs/**"],
    },
    "make-parametric-plugin.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/make-parametric-plugin.yml", "Cargo.*", "build-support/**",
                         "crates/make-parametric-plugin/**", "crates/machinability/**",
                         "crates/machinability-plugin/ci/**", "crates/machinability-plugin/wit/**",
                         "crates/plugin-panel/**", "data/machinability/counterbores.json",
                         "crates/plugin-release/**", "release/solidcraft-machinability/*.py",
                         "release/solidcraft-make-parametric/**"],
        "push": [".github/workflows/make-parametric-plugin.yml", "Cargo.*", "build-support/**",
                 "crates/make-parametric-plugin/**", "crates/machinability/**",
                 "crates/machinability-plugin/ci/**", "crates/machinability-plugin/wit/**",
                 "crates/plugin-panel/**", "data/machinability/counterbores.json",
                 "crates/plugin-release/**", "release/solidcraft-machinability/*.py",
                 "release/solidcraft-make-parametric/**"],
    },
    "mold-make-lane.yml": {
        "events": ["workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/mold-make-lane.yml", "crates/mold/**", "crates/machinability/src/reader.rs",
                         "data/mold/**", "build-support/**", "tools/mold-make/**", "tools/step-reader/**"],
        "push": None,
    },
    "moldability-plugin.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/moldability-plugin.yml", "Cargo.*", "crates/moldability-plugin/**",
                         "crates/mold/**", "crates/findings/**", "crates/machinability/**",
                         "crates/machinability-plugin/**", "crates/machinability-web/**", "crates/plugin-panel/**",
                         "crates/plugin-release/**", "data/mold/**", "build-support/**",
                         "release/solidcraft-moldability/**", "release/solidcraft-machinability/**",
                         "tools/mold-parts/**"],
        "push": [".github/workflows/moldability-plugin.yml", "Cargo.*", "crates/moldability-plugin/**",
                 "crates/mold/**", "crates/machinability-plugin/**", "crates/machinability-web/**",
                 "crates/plugin-panel/**", "data/mold/**", "build-support/**",
                 "release/solidcraft-moldability/**", "tools/mold-parts/**"],
    },
    "moldability-web.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/moldability-web.yml", ".github/actions/design-reader/**", "Cargo.*",
                         "crates/moldability-web/**", "crates/machinability-web/**", "crates/machinability-sc/**",
                         "crates/machinability/**", "crates/mold/**", "crates/nclint-web/web/smoke-server.mjs",
                         "data/mold/**", "build-support/**", "tools/mold-parts/designs/**"],
        "push": [".github/workflows/moldability-web.yml", ".github/actions/design-reader/**", "Cargo.*",
                 "crates/moldability-web/**", "crates/machinability-web/**", "crates/machinability-sc/**",
                 "crates/machinability/**", "crates/mold/**", "crates/nclint-web/web/smoke-server.mjs",
                 "data/mold/**", "build-support/**", "tools/mold-parts/designs/**"],
    },
    "nc-sim-lane.yml": {
        "events": ["schedule", "workflow_dispatch", "pull_request"],
        "pull_request": ["lane/interpreter-container.sh", "lane/extract-interpreter.py", ".github/workflows/nc-sim-lane.yml",
                         "Cargo.*", "crates/nc-sim/**", "crates/ncfacts/**", "crates/findings/**",
                         "crates/nc-lint/src/canon.rs", "crates/nc-lint/src/token.rs",
                         "data/ncfacts/tormach-pathpilot.jsonl", "lane/nc-sim*", "machines/**"],
        "push": None,
    },
    "nclint-lane.yml": {
        "events": ["schedule", "workflow_dispatch", "pull_request"],
        "pull_request": ["lane/interpreter-container.sh", "lane/extract-interpreter.py", ".github/workflows/nclint-lane.yml",
                         "Cargo.*", "crates/nc-lint/**", "data/ncfacts/**", "lane/**", "pilot/rs274-noise.toml",
                         "pilot/grbl-noise.toml", "rules/**"],
        "push": None,
    },
    "nclint-release.yml": {
        "events": ["push", "workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/nclint-release.yml", "Cargo.*", "crates/nc-lint/**", "crates/ncfacts/src/**",
                         "crates/findings/**", "rules/generated/*.toml"],
        "push": None,
        "tags": ["nc-lint-v*"],
    },
    "nclint-web.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/nclint-web.yml", "Cargo.*", "crates/nclint-web/**", "crates/camcraft-nclint/**"],
        "push": [".github/workflows/nclint-web.yml", "Cargo.*", "crates/nclint-web/**", "crates/camcraft-nclint/**"],
    },
    "never-crash.yml": {
        "events": ["schedule", "workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/never-crash.yml", "harness/never-crash/**"],
        "push": None,
    },
    "offset-check-lane.yml": {
        "events": ["schedule", "workflow_dispatch", "pull_request"],
        "pull_request": [".github/workflows/offset-check-lane.yml", "Cargo.*", "crates/offset-check/**",
                         "crates/camproj-cache/**", "lane/offset-check.toml"],
        "push": None,
    },
    "plugin-release.yml": {
        "events": ["pull_request", "push", "workflow_dispatch"],
        "pull_request": [".github/workflows/plugin-release.yml", "Cargo.*", "crates/plugin-release/**",
                         "crates/machinability-plugin/**", "docs/machinability-plugin.md",
                         "release/solidcraft-machinability/**", "release/solidcraft-moldability/**",
                         "release/solidcraft-make-parametric/**", "crates/make-parametric-plugin/locales/en.json"],
        "push": [".github/workflows/plugin-release.yml", "crates/plugin-release/**",
                 "release/solidcraft-machinability/**", "release/solidcraft-moldability/**",
                 "release/solidcraft-make-parametric/**", "crates/make-parametric-plugin/locales/en.json"],
    },
    "postcheck-lane.yml": {
        "events": ["workflow_dispatch", "pull_request"],
        "pull_request": ["lane/interpreter-container.sh", "lane/extract-interpreter.py",
                         ".github/workflows/postcheck-lane.yml", "crates/camcraft-postcheck/**",
                         "harness/postcheck-rs274/**", "lane/nc-sim-rs274.sh"],
        "push": None,
    },
    "postcheck-web.yml": {
        "events": ["pull_request", "push"],
        "pull_request": [".github/workflows/postcheck-web.yml", "Cargo.*", "crates/postcheck-web/**",
                         "crates/camcraft-postcheck/**", "crates/camcraft-nclint/**",
                         "crates/nclint-web/web/smoke-server.mjs", "crates/machinability-web/web/chrome.mjs"],
        "push": [".github/workflows/postcheck-web.yml", "Cargo.*", "crates/postcheck-web/**",
                 "crates/camcraft-postcheck/**", "crates/camcraft-nclint/**",
                 "crates/nclint-web/web/smoke-server.mjs", "crates/machinability-web/web/chrome.mjs"],
    },
    "schema-fingerprint-lane.yml": {
        "events": ["pull_request", "workflow_dispatch"],
        "pull_request": [".github/workflows/schema-fingerprint-lane.yml", "Cargo.lock", "Cargo.toml",
                         "crates/schema-fingerprint/**", "lane/schema-fingerprint.toml"],
        "push": None,
    },
    "stale-prs.yml": {
        "events": ["schedule", "workflow_dispatch"],
        "pull_request": None,
        "push": None,
    },
}


def lane_of(old: str) -> tuple[str, str]:
    """The registry key and group of the lane that took over an old file."""
    (found,) = [(key, lane.group) for key, lane in LANES.items() if lane.source == old]
    return found


def example(glob: str) -> str:
    """One file path that the glob matches (`**` and `*` filled in)."""
    return glob.replace("**", "x/y.z").replace("*", "x")


def on_block(name: str) -> str:
    with open(os.path.join(WORKFLOWS, name), encoding="utf-8") as handle:
        text = handle.read()
    on = text[text.index("\non:\n") + len("\non:\n"):]
    mark = re.search(r"(?m)^[a-z]", on)
    return on[:mark.start()] if mark else on


def trigger_block(name: str, trigger: str) -> str | None:
    block = re.search(rf"(?m)^  {trigger}:\n((?:    .*\n|\n)*)", on_block(name))
    return None if block is None else block.group(1)


def trigger_paths(name: str, trigger: str) -> list[str] | None:
    """The `paths:` of one trigger of a workflow (None: no filter, every path passes)."""
    block = trigger_block(name, trigger) or ""
    paths = re.search(r"(?m)^    paths:\n((?:      .*\n)*)", block)
    return None if paths is None else re.findall(r'(?m)^      - "([^"]+)"', paths.group(1))


def passes(name: str, trigger: str, path: str) -> bool:
    """GitHub starts workflow `name` on `trigger` for a change of `path`."""
    if trigger_block(name, trigger) is None:
        return False
    globs = trigger_paths(name, trigger)
    return globs is None or bool(matches([path], tuple(globs)))


class EveryOldFileHasAHome(unittest.TestCase):
    def test_every_old_file_is_a_lane_or_kept_whole(self):
        sources = {lane.source for lane in LANES.values()}
        self.assertEqual(sources, set(OLD))
        for old, new in WHOLE.items():
            self.assertTrue(os.path.exists(os.path.join(WORKFLOWS, new)), old)


class OldPathsStillStartTheirLane(unittest.TestCase):
    """For each old `paths:` glob of each event, a change of one matching file starts the lane."""

    def check(self, trigger: str, ref: str):
        for old, contract in OLD.items():
            globs = contract[trigger]
            if globs is None:
                continue
            key, group = lane_of(old)
            holder = HOLDER[group]
            for glob in globs:
                path = f".github/workflows/{holder}" if glob == f".github/workflows/{old}" else example(glob)
                with self.subTest(old=old, trigger=trigger, glob=glob):
                    self.assertTrue(decide(group, event=trigger, ref=ref, changed=[path])[key],
                                    f"{old}: {trigger} of {path} no longer starts lane {key}")
                    self.assertTrue(passes(holder, trigger, path),
                                    f"{old}: {holder} no longer starts on {trigger} of {path}")

    def test_pull_request(self):
        self.check("pull_request", "refs/pull/1/merge")

    def test_push_to_main(self):
        self.check("push", "refs/heads/main")
        for old, contract in OLD.items():
            if contract["push"] is not None:
                holder = HOLDER[lane_of(old)[1]]
                self.assertRegex(trigger_block(holder, "push") or "", r"(?m)^    branches: \[main\]$", old)


class OldTriggersStillStartTheirLane(unittest.TestCase):
    def test_schedule(self):
        for old, contract in OLD.items():
            if "schedule" in contract["events"]:
                key, group = lane_of(old)
                self.assertIsNotNone(trigger_block(HOLDER[group], "schedule"), old)
                self.assertTrue(decide(group, event="schedule", ref="refs/heads/main", changed=None)[key], old)

    def test_workflow_dispatch(self):
        for old, contract in OLD.items():
            if "workflow_dispatch" in contract["events"]:
                key, group = lane_of(old)
                self.assertIsNotNone(trigger_block(HOLDER[group], "workflow_dispatch"), old)
                self.assertTrue(decide(group, event="workflow_dispatch", ref="refs/heads/main", changed=None)[key], old)

    def test_tags(self):
        for old, contract in OLD.items():
            for tag in contract.get("tags", []):
                key, group = lane_of(old)
                holder = HOLDER[group]
                self.assertIn(f'      - "{tag}"', trigger_block(holder, "push") or "", old)
                ref = "refs/tags/" + example(tag)
                self.assertTrue(decide(group, event="push", ref=ref, changed=None)[key], (old, ref))


class TheReviewedOmissions(unittest.TestCase):
    """The three cases of the review of PR #875, each change on its own."""

    def test_gcode_rebuild_reads_the_step_files(self):
        self.assertTrue(decide("ci", event="pull_request", ref="",
                               changed=["crates/machinability-web/src/step.rs"])["gcode_rebuild"])

    def test_machinability_plugin_reads_the_text_catalogs(self):
        for event, ref in (("pull_request", ""), ("push", "refs/heads/main")):
            self.assertTrue(decide("ci", event=event, ref=ref,
                                   changed=["crates/findings/src/lib.rs"])["machinability_plugin"], event)


if __name__ == "__main__":
    unittest.main()
