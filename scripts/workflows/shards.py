#!/usr/bin/env python3
"""The parallel parts of the Rust tests of ci.yml (CamCraftLabs#1125).

`rust_tests` of ci.yml is a matrix with one job per shard. A shard is a list of packages;
the shard `rest` is every other package of the workspace, so a new crate is tested with no
list to edit. `check` proves it against cargo's own list of the workspace: each package is
in exactly one shard. Provenance: our own code.

    python3 -I scripts/workflows/shards.py args mold     # -p mold
    python3 -I scripts/workflows/shards.py check         # what CI runs; needs cargo
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

REST = "rest"

# The packages that do geometry take most of the time. Split a shard here when it nears 15 minutes.
SHARDS: dict[str, tuple[str, ...]] = {
    "mold": ("mold",),
    "machinability": (
        "machinability",
        "machinability-plugin",
        "machinability-web",
        "make-parametric-plugin",
        "moldability-plugin",
        "moldability-web",
    ),
}


def members(root: Path = ROOT) -> list[str]:
    """The package names of the workspace, from its manifests."""
    workspace = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    out = []
    for folder in workspace["members"]:
        manifest = tomllib.loads((root / folder / "Cargo.toml").read_text(encoding="utf-8"))
        out.append(manifest["package"]["name"])
    return sorted(out)


def shards(packages: list[str]) -> dict[str, list[str]]:
    """Every shard with its packages; `rest` has those that no other shard names."""
    named = {name for part in SHARDS.values() for name in part}
    return {**{key: list(part) for key, part in SHARDS.items()},
            REST: [name for name in packages if name not in named]}


def problems(parts: dict[str, list[str]], packages: list[str]) -> list[str]:
    """One line per package that is not in exactly one shard, or that is not in the workspace."""
    placed = [name for part in parts.values() for name in part]
    out = [f"{name}: in {placed.count(name)} shards" for name in packages if placed.count(name) != 1]
    out += [f"{name}: no package of the workspace" for name in sorted(set(placed) - set(packages))]
    out += [f"shard {key}: empty" for key, part in parts.items() if not part]
    return out


def cargo_members(root: Path = ROOT) -> list[str]:
    """The package names of the workspace, from cargo."""
    text = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=root,
                          check=True, capture_output=True, text=True).stdout
    return sorted(package["name"] for package in json.loads(text)["packages"])


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("args").add_argument("shard", choices=[*SHARDS, REST])
    commands.add_parser("check")
    args = parser.parse_args(argv)
    parts = shards(members())
    if args.command == "args":
        print(" ".join(f"-p {name}" for name in parts[args.shard]))
        return 0
    packages = cargo_members()
    found = problems(parts, packages)
    for line in found:
        print(f"::error::{line}")
    print(f"{len(packages)} packages in {len(parts)} shards, {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
