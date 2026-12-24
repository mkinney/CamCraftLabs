#!/usr/bin/env python3
"""Did the commits after this one change a site input? (CamCraftLabs#860, review of PR #875.)

The `pages` job of labs-site.yml deploys only the commit at the head of main
(CamCraftLabs#540), so an older run never goes over a newer build. But
labs-site.yml starts only on a push that changes one of its `paths:`. If main
moved on with pushes that change no such path, no newer run of the workflow
exists, and a plain "skip when not the head" would leave the site update of
this commit undeployed.

    python3 -I scripts/site/site_newer.py <labs-site.yml> <compare.json> [<this-tree.json> <head-tree.json>]

`compare.json` is GitHub's answer to `repos/<repo>/compare/<this>...<head>`.
Prints `newer` when a file of the range matches a push path of the workflow
(a newer run exists, it deploys; this run skips), or `same` when none does
(the head builds the same site, this run deploys it). Prints `cut` when the
answer needs more: GitHub lists at most 300 files of a comparison, the list is
full, and no listed file is a site input (CamCraftLabs#1148). The caller then
adds GitHub's answers to `repos/<repo>/git/trees/<commit>?recursive=1` for this
commit and for the head, and the changed files come from the two trees.
Anything it cannot be sure of (an error, head not ahead of this commit, a tree
that GitHub cut) stops with exit 1: nothing is deployed on a guess.
Provenance: our own code; GitHub's published documentation of path filters
and of the compare and git trees endpoints.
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


def tree_entries(tree: object) -> dict[str, tuple[object, object]]:
    """Path to (mode, object) of every file in one recursive git tree answer."""
    if not isinstance(tree, dict) or not isinstance(tree.get("tree"), list):
        raise Unsure("the tree answer has no file list")
    if tree.get("truncated") is not False:
        raise Unsure("GitHub cut the tree list")
    entries = {}
    for entry in tree["tree"]:
        if not isinstance(entry, dict) or not all(isinstance(entry.get(k), str) for k in ("path", "mode", "type", "sha")):
            raise Unsure("a tree entry is not complete")
        if entry["type"] != "tree":
            entries[entry["path"]] = (entry["mode"], entry["sha"])
    if not entries:
        raise Unsure("the tree lists no file")
    return entries


def changed_files(this: object, head: object) -> list[str]:
    """The files that differ between two trees; a rename gives its old and its new path."""
    old, new = tree_entries(this), tree_entries(head)
    return sorted(p for p in old.keys() | new.keys() if old.get(p) != new.get(p))


def decide(globs: list[str], compare: object, trees: tuple[object, object] | None = None) -> str:
    """`newer`, `same` or `cut` for one compare answer (see the module text)."""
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
    if len(files) < FILE_LIMIT:
        return "same"
    if trees is None:
        return "cut"
    return "newer" if any(p.match(name) for name in changed_files(*trees) for p in patterns) else "same"


def main(argv: list[str]) -> int:
    if len(argv) not in (2, 4):
        print("usage: site_newer.py <workflow.yml> <compare.json> [<this-tree.json> <head-tree.json>]", file=sys.stderr)
        return 1
    try:
        globs = push_paths(Path(argv[0]).read_text(encoding="utf-8"))
        compare, *trees = [json.loads(Path(a).read_text(encoding="utf-8")) for a in argv[1:]]
        print(decide(globs, compare, (trees[0], trees[1]) if trees else None))
    except (OSError, ValueError, Unsure) as err:
        print(f"site_newer: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
