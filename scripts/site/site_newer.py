#!/usr/bin/env python3
"""Did the commits after this one change a site input? (CamCraftLabs#860, review of PR #875.)

The `pages` job of labs-site.yml deploys only the commit at the head of main
(CamCraftLabs#540), so an older run never goes over a newer build. But
labs-site.yml starts only on a push that changes one of its `paths:`. If main
moved on with pushes that change no such path, no newer run of the workflow
exists, and a plain "skip when not the head" would leave the site update of
this commit undeployed.

    python3 -I scripts/site/site_newer.py <labs-site.yml> <compare.json>

`compare.json` is GitHub's answer to `repos/<repo>/compare/<this>...<head>`.
Prints `newer` when a file of the range matches a push path of the workflow
(a newer run exists, it deploys; this run skips), or `same` when none does
(the head builds the same site, this run deploys it). Anything it cannot be
sure of (an error, head not ahead of this commit, a file list that GitHub
cut at 300) stops with exit 1: nothing is deployed on a guess.
Provenance: our own code; GitHub's published documentation of path filters
and of the compare endpoint.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "workflows"))  # `python3 -I` drops the script folder

from lanes import glob_to_regex  # noqa: E402

# GitHub lists at most 300 files of a comparison; a list this long may be cut.
FILE_LIMIT = 300


class Unsure(Exception):
    """The answer cannot be known from the input."""


def push_paths(workflow_text: str) -> list[str]:
    """The `paths:` of the `push` trigger of a workflow file."""
    on = re.search(r"(?m)^on:\n((?:[ #].*\n|\n)*)", workflow_text)
    if not on:
        raise Unsure("the workflow has no on: block")
    push = re.search(r"(?m)^  push:\n((?:    .*\n|\n)*)", on.group(1))
    if not push:
        raise Unsure("the workflow has no push trigger")
    paths = re.search(r"(?m)^    paths:\n((?:      .*\n)*)", push.group(1))
    found = re.findall(r'(?m)^      - "([^"]+)"', paths.group(1)) if paths else []
    if not found:
        raise Unsure("the push trigger has no paths list")
    return found


def decide(globs: list[str], compare: object) -> str:
    """`newer` or `same` for one compare answer (see the module text)."""
    if not isinstance(compare, dict):
        raise Unsure("the compare answer is not an object")
    if compare.get("status") != "ahead":
        raise Unsure(f"the head is not ahead of this commit (status {compare.get('status')!r})")
    files = compare.get("files")
    if not isinstance(files, list):
        raise Unsure("the compare answer has no file list")
    patterns = [glob_to_regex(g) for g in globs]
    for entry in files:
        if not isinstance(entry, dict):
            raise Unsure("a file entry is not an object")
        names = [entry.get("filename"), entry.get("previous_filename")]
        for name in names:
            if isinstance(name, str) and any(p.match(name) for p in patterns):
                return "newer"
    if len(files) >= FILE_LIMIT:
        raise Unsure(f"the comparison lists {len(files)} files; GitHub may have cut it")
    return "same"


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: site_newer.py <workflow.yml> <compare.json>", file=sys.stderr)
        return 1
    try:
        globs = push_paths(Path(argv[0]).read_text(encoding="utf-8"))
        compare = json.loads(Path(argv[1]).read_text(encoding="utf-8"))
        print(decide(globs, compare))
    except (OSError, ValueError, Unsure) as err:
        print(f"site_newer: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
