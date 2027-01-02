#!/usr/bin/env python3
"""The parallel parts of the Rust tests of ci.yml (CamCraftLabs#1125).

`rust_tests` of ci.yml is a matrix with one job per shard. A shard tests whole packages, or
one part of a package that is too long for one job (SPLIT): its test files in turn, so a new
test file needs no list; the first part also has the unit tests and the documentation tests.
The shard `rest` is every package that no other shard names, so a new crate needs no list
either. `check` proves it against cargo's own list of the workspace: each package, and each
test file of a split package, is in exactly one shard. Provenance: our own code.

    python3 -I scripts/workflows/shards.py run mold-1    # the tests of one shard (--jobs N: at most N at once)
    python3 -I scripts/workflows/shards.py check         # what CI runs; needs cargo
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

REST = "rest"

# Packages whose tests are too long for one job, with the number of parts. Raise it when a part
# nears 15 minutes. A test file is never divided: `hole_walls_random` of machinability-web takes 14
# minutes alone, and three parts keep the next longest files out of its part.
SPLIT = {"mold": 2, "machinability-web": 3}

# The other packages that do geometry, in two shards.
SHARDS: dict[str, tuple[str, ...]] = {
    "machinability": (
        "machinability",
        "machinability-plugin",
        "make-parametric-plugin",
    ),
    "pages-and-moldability": (
        "moldability-plugin",
        "moldability-web",
    ),
}

NAMES = (*(f"{name}-{part + 1}" for name, parts in SPLIT.items() for part in range(parts)), *SHARDS, REST)

# A workspace: each package with its test files (cargo's names, without `.rs`).
Workspace = dict[str, list[str]]


def workspace(root: Path = ROOT) -> Workspace:
    """The packages of the workspace and their test files, from cargo."""
    text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=root,
                          check=True, capture_output=True, text=True).stdout
    return {package["name"]: sorted(target["name"] for target in package["targets"] if "test" in target["kind"])
            for package in json.loads(text)["packages"]}


def commands(shard: str, space: Workspace) -> list[list[str]]:
    """The arguments of each `cargo test` of one shard."""
    for name, parts in SPLIT.items():
        for part in range(parts):
            if shard == f"{name}-{part + 1}":
                files = [arg for file in space[name][part::parts] for arg in ("--test", file)]
                if part == 0:
                    return [["-p", name, "--lib", "--bins", *files], ["-p", name, "--doc"]]
                return [["-p", name, *files]]
    named = {*SPLIT, *(name for part in SHARDS.values() for name in part)}
    packages = SHARDS[shard] if shard != REST else sorted(set(space) - named)
    return [[arg for name in packages for arg in ("-p", name)]]


def units(args: list[str]) -> list[tuple[str, str]]:
    """What one `cargo test` runs: (package, `all`), or (package, one kind or test file)."""
    pairs = list(zip(args, args[1:]))
    packages = [value for flag, value in pairs if flag == "-p"]
    chosen = [value for flag, value in pairs if flag == "--test"]
    chosen += [arg for arg in args if arg in ("--lib", "--bins", "--doc")]
    return [(name, what) for name in packages for what in (chosen or ["all"])]


def wanted(space: Workspace) -> list[tuple[str, str]]:
    """What the shards together must run, each once."""
    return [(name, what) for name, files in space.items()
            for what in (["--lib", "--bins", "--doc", *files] if name in SPLIT else ["all"])]


def problems(runs: list[list[str]], space: Workspace) -> list[str]:
    """One line per package or test file that does not run exactly once."""
    count = Counter(unit for args in runs for unit in units(args))
    want = wanted(space)
    out = [f"{name} {what}: runs {count[(name, what)]} times" for name, what in want if count[(name, what)] != 1]
    out += [f"{name} {what}: not in the workspace" for name, what in sorted(set(count) - set(want))]
    out += ["a shard without a package runs everything" for args in runs if "-p" not in args]
    return out


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("run")
    run.add_argument("shard", choices=NAMES)
    run.add_argument("--jobs", type=int, help="build jobs and test threads (default: cargo's)")
    sub.add_parser("check")
    args = parser.parse_args(argv)
    space = workspace()
    if args.command == "run":
        results = []
        for command in commands(args.shard, space):
            if args.jobs:
                command = [*command, "--jobs", str(args.jobs), "--", f"--test-threads={args.jobs}"]
            print("cargo test", *command, flush=True)
            results.append(subprocess.run(["cargo", "test", *command], cwd=ROOT).returncode)
        return 1 if any(results) else 0
    found = problems([command for shard in NAMES for command in commands(shard, space)], space)
    for line in found:
        print(f"::error::{line}")
    print(f"{len(space)} packages in {len(NAMES)} shards, {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
