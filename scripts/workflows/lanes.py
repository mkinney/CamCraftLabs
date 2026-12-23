#!/usr/bin/env python3
"""Which lanes run on which events, and with which paths (CamCraftLabs#860).

The workflows were folded from 29 files into a few (ci.yml, nightly.yml,
plugin-release.yml, labs-site.yml, support-intake.yml). GitHub filters a whole
workflow by path, not a single job, so the `changes` job of each folded
workflow runs this script: it lists the files a pull request or a push changed
and prints one `key=true|false` per lane of the group. Each job of the workflow
then starts with `if: needs.changes.outputs.<key> == 'true'`.

The path lists live beside this file, one module per folded workflow:
`lanes_ci.py`, `lanes_nightly.py` and `lanes_release.py` (the lists are the
ones the lane's own workflow file had before the fold; the mapping is in
docs/decisions/860-ci-workflow-fold.md, and a lane's reference to its own old
workflow file now names the workflow that holds it). `test_lanes.py` checks
that the `paths:` lists of the folded workflows are still exactly the unions
of these lists, so a check cannot be lost by drift.

The trigger `schedule` starts every lane of its group; `workflow_dispatch`
starts every lane of the workflow it is run on, or the one lane that the input
`lane` of nightly.yml names (CamCraftLabs#1132). Provenance: our own code, the
rules follow GitHub's published documentation of workflow triggers.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

from lane_types import Lane  # noqa: E402
from lanes_ci import LANES as CI_LANES  # noqa: E402
from lanes_nightly import LANES as NIGHTLY_LANES  # noqa: E402
from lanes_release import LANES as RELEASE_LANES  # noqa: E402

LANES: dict[str, Lane] = {**CI_LANES, **NIGHTLY_LANES, **RELEASE_LANES}


def glob_to_regex(glob: str) -> re.Pattern[str]:
    """A git path glob (`*` within a path part, `**` across parts) as a regex."""
    out = ["^"]
    i = 0
    while i < len(glob):
        char = glob[i]
        if glob.startswith("**", i):
            out.append(".*")
            i += 2
        elif char == "*":
            out.append("[^/]*")
            i += 1
        elif char == "?":
            out.append("[^/]")
            i += 1
        else:
            out.append(re.escape(char))
            i += 1
    out.append("$")
    return re.compile("".join(out))


def matches(paths: list[str], globs: tuple[str, ...]) -> list[str]:
    """The globs of `globs` that any of `paths` matches."""
    found = set()
    for path in paths:
        for glob in globs:
            if glob not in found and glob_to_regex(glob).match(path):
                found.add(glob)
    return sorted(found)


def group_lanes(group: str) -> dict[str, Lane]:
    return {k: v for k, v in LANES.items() if v.group == group}


def union(group: str, trigger: str) -> list[str]:
    """The union of the path lists of a group's lanes, lanes by name, first seen."""
    out: list[str] = []
    for key in sorted(group_lanes(group)):
        for path in getattr(group_lanes(group)[key], trigger):
            if path not in out:
                out.append(path)
    return out


def decide(group: str, *, event: str, ref: str, changed: list[str] | None,
           only: str = "") -> dict[str, bool]:
    """One boolean per lane of `group` for one event.

    `changed` is the list of files the event changed (None when the event has
    no diff, e.g. a new branch). A lane runs when its own workflow ran it:
    schedule and dispatch start every lane of the group; a pull request or a
    push starts only the lanes whose triggers include it and whose paths the
    event changed. A push to main starts every lane of ci.yml (CamCraftLabs#1125):
    pull requests skip what they cannot affect, so main is where all of it runs.
    `only` is the lane that a run by hand asks for ("" or "all": every lane); a
    name that is no lane of the group is an error, not an empty run.
    """
    if event == "workflow_dispatch" and only not in ("", "all"):
        keys = group_lanes(group)
        if only not in keys:
            raise ValueError(f"no lane {only!r} in {group}, only: all, {', '.join(sorted(keys))}")
        return {key: key == only for key in keys}
    if group == "ci" and event == "push" and ref == "refs/heads/main":
        return {key: True for key in group_lanes(group)}
    result: dict[str, bool] = {}
    for key, lane in group_lanes(group).items():
        if event == "workflow_dispatch" or event == "schedule":
            result[key] = True
        elif event == "pull_request":
            result[key] = (
                "pull_request" in lane.events
                and (changed is None or bool(matches(changed, lane.pull_request)))
            )
        elif event == "push":
            # The only tag trigger in the repository is the nc-lint one: a push
            # of `nc-lint-v*` (the old nclint-release.yml filter). A tag push
            # starts no branch lane.
            if ref.startswith("refs/tags/"):
                result[key] = ref.startswith("refs/tags/nc-lint-v") and "tag" in lane.events
            elif "push" in lane.events:
                result[key] = changed is None or bool(matches(changed, lane.push))
            else:
                result[key] = False
        else:
            result[key] = False
    return result


def git_diff(root: str, base: str, head: str, dots: int) -> list[str]:
    """The names of the files `base` and `head` differ in (1 or 2 or 3 dots), a moved file
    with its old name too: a crate file moved to a text folder is a change of the crate."""
    rev = "." * dots
    proc = subprocess.run(
        ["git", "-C", root, "diff", "--no-renames", "--name-only", f"{base}{rev}{head}"],
        check=True, capture_output=True, text=True,
    )
    return [line for line in proc.stdout.splitlines() if line]


def changed_files(*, event: str, ref: str, base: str, head: str, root: str) -> list[str] | None:
    """The files one event changed; None when there is no diff to read and so
    every lane of the event runs (a new branch or a forced update)."""
    if event == "workflow_dispatch" or event == "schedule":
        return None
    if not base or set(base) == {"0"}:
        return None
    if event == "pull_request":
        return git_diff(root, base, head, 3)
    if event == "push":
        return git_diff(root, base, head, 2)
    return []


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=["decide", "union"])
    parser.add_argument("--group", required=True, choices=["ci", "nightly", "plugin_release"])
    parser.add_argument("--trigger", choices=["pull_request", "push"])
    parser.add_argument("--out", help="write the key=value lines to this file ($GITHUB_OUTPUT)")
    args = parser.parse_args(argv)

    if args.command == "union":
        if not args.trigger:
            parser.error("union needs --trigger")
        for path in union(args.group, args.trigger):
            print(f'      - "{path}"')
        return 0

    event = os.environ.get("EVENT_NAME", "")
    ref = os.environ.get("REF", "")
    base = os.environ.get("BASE_SHA", "")
    head = os.environ.get("HEAD_SHA", "")
    root = os.environ.get("REPO_ROOT", ".")
    files = changed_files(event=event, ref=ref, base=base, head=head, root=root)
    try:
        flags = decide(args.group, event=event, ref=ref, changed=files,
                       only=os.environ.get("ONLY_LANE", ""))
    except ValueError as err:
        print(err, file=sys.stderr)
        return 1
    lines = [f"{key}={'true' if value else 'false'}" for key, value in sorted(flags.items())]
    text = "\n".join(lines) + "\n"
    if args.out:
        with open(args.out, "a", encoding="utf-8") as handle:
            handle.write(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
