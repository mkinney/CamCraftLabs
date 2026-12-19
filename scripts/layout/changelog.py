#!/usr/bin/env python3
"""The changelog of a plugin from its fragments (CamCraftLabs#695).

    python3 scripts/layout/changelog.py crates/moldability-plugin
        print the entries that wait for the next release
    python3 scripts/layout/changelog.py crates/moldability-plugin --release 0.2.0 --date 2026-12-20
        write them as the section of 0.2.0 in CHANGELOG.md and delete the fragments
    python3 scripts/layout/changelog.py --check
        fail on a fragment or a CHANGELOG.md that breaks the rules below

A pull request adds one file changelog.d/<issue>-<slug>.md beside CHANGELOG.md. It holds one or
more list entries ("- ..."). Nobody adds an entry under [Unreleased] by hand.

Provenance: our own code.
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PLUGINS = ("crates/machinability-plugin", "crates/moldability-plugin")
NAME = re.compile(r"^\d+-[a-z0-9][a-z0-9.-]*\.md$")
VERSION = re.compile(r"^\d+\.\d+\.\d+$")
DATE = re.compile(r"^\d{4}-\d\d-\d\d$")
UNRELEASED = "## [Unreleased]\n"


def fragments(plugin: Path) -> tuple[list[Path], list[str]]:
    """The fragments, newest issue first, and the problems."""
    found, problems = [], []
    folder = plugin / "changelog.d"
    for path in sorted(folder.iterdir()) if folder.is_dir() else []:
        text = path.read_text(encoding="utf-8")
        if not NAME.match(path.name):
            problems.append(f"{path.name}: the name must be <issue>-<slug>.md")
        elif not text.startswith("- ") or any(not l.strip() or l.startswith("#") for l in text.splitlines()):
            problems.append(f"{path.name}: only list entries (\"- ...\"), no heading and no empty line")
        else:
            found.append(path)
    found.sort(key=lambda p: (-int(p.name.split("-")[0]), p.name))
    log = (plugin / "CHANGELOG.md").read_text(encoding="utf-8")
    before, mark, after = log.partition(UNRELEASED)
    if not mark:
        problems.append("CHANGELOG.md: no [Unreleased] heading")
    elif after.split("\n## ")[0].strip():
        problems.append("CHANGELOG.md: an entry under [Unreleased]; write it as a file in changelog.d/")
    return found, problems


def notes(found: list[Path]) -> str:
    """Keep each accepted fragment on its own lines, including at EOF."""
    return "".join(p.read_text(encoding="utf-8").rstrip("\n") + "\n" for p in found)


def release(plugin: Path, version: str, date: str) -> int:
    """Writes the section of `version` and deletes the fragments; the number of fragments."""
    found, problems = fragments(plugin)
    log = plugin / "CHANGELOG.md"
    text = log.read_text(encoding="utf-8")
    if problems:
        raise ValueError("; ".join(problems))
    if not found:
        raise ValueError("no fragment: a release says what changed")
    if f"\n## [{version}]" in text:
        raise ValueError(f"CHANGELOG.md already has a section for {version}")
    entries = notes(found)
    before, mark, after = text.partition(UNRELEASED)
    tail = "\n" + after.lstrip("\n") if after else ""
    log.write_text(f"{before}{mark}\n## [{version}] - {date}\n\n{entries}{tail}", encoding="utf-8")
    for p in found:
        p.unlink()
    return len(found)


def main() -> int:
    p = argparse.ArgumentParser(description="The changelog of a plugin from its fragments.")
    p.add_argument("plugin", nargs="?", type=Path, help="the folder of the plugin crate")
    p.add_argument("--check", action="store_true", help="check every plugin; exit 1 on a problem")
    p.add_argument("--release", metavar="X.Y.Z", help="write the section of this version")
    p.add_argument("--date", metavar="YYYY-MM-DD", help="the date of the release")
    a = p.parse_args()
    if a.check:
        bad = [f"{name}/{x}" for name in PLUGINS for x in fragments(ROOT / name)[1]]
        print("\n".join(bad) or "changelog fragments: no problem")
        return 1 if bad else 0
    if not a.plugin:
        p.error("give the folder of the plugin crate")
    if a.release:
        if not VERSION.match(a.release) or not DATE.match(a.date or ""):
            p.error("--release takes X.Y.Z and needs --date YYYY-MM-DD")
        try:
            print(f"{release(a.plugin, a.release, a.date)} fragments in the section of {a.release}")
        except ValueError as e:
            print(e, file=sys.stderr)
            return 1
        return 0
    found, problems = fragments(a.plugin)
    print(notes(found), end="")
    for x in problems:
        print(x, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
