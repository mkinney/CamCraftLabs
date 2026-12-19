#!/usr/bin/env python3
"""The changelog of a plugin from its fragments (CamCraftLabs#695).

    python3 scripts/layout/changelog.py crates/moldability-plugin
        print the entries that wait for the next release
    python3 scripts/layout/changelog.py crates/moldability-plugin --release 0.2.0 --date 2026-12-20
        write them as the section of 0.2.0 in CHANGELOG.md and delete the fragments
    python3 scripts/layout/changelog.py --check
        fail on a fragment or a CHANGELOG.md that breaks the rules below, in every crate

A pull request adds one file changelog.d/<issue>-<slug>.md beside CHANGELOG.md. It holds one or
more list entries ("- ..."). Nobody adds an entry under [Unreleased] by hand.

A crate has a changelog when it has CHANGELOG.md or changelog.d/; there is no list of plugins to
edit. A new plugin starts with changelog.d/ only: its first release writes CHANGELOG.md, so two
pull requests of a new plugin never both create that file.

Provenance: our own code.
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = "# Changelog\n\n"
NAME = re.compile(r"^\d+-[a-z0-9][a-z0-9.-]*\.md$")
VERSION = re.compile(r"^\d+\.\d+\.\d+$")
DATE = re.compile(r"^\d{4}-\d\d-\d\d$")
UNRELEASED = "## [Unreleased]\n"
SECTION = re.compile(r"^## (\[?)(\d+\.\d+\.\d+)(\]?)", re.M)


def versions(log: str) -> set[str]:
    """The versions with a section, written `## [X.Y.Z]` or `## X.Y.Z`."""
    return {m.group(2) for m in SECTION.finditer(log)}


def plugins(root: Path = ROOT) -> list[Path]:
    """Every crate with a changelog: CHANGELOG.md or changelog.d/."""
    crates = root / "crates"
    found = crates.iterdir() if crates.is_dir() else []
    return sorted(c for c in found if (c / "CHANGELOG.md").is_file() or (c / "changelog.d").is_dir())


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
    path = plugin / "CHANGELOG.md"
    log = path.read_text(encoding="utf-8") if path.is_file() else HEADER + UNRELEASED
    before, mark, after = log.partition(UNRELEASED)
    if not mark:
        problems.append("CHANGELOG.md: no [Unreleased] heading")
    elif after.split("\n## ")[0].strip():
        problems.append("CHANGELOG.md: an entry under [Unreleased]; write it as a file in changelog.d/")
    for m in SECTION.finditer(log):
        if not (m.group(1) and m.group(3)):
            problems.append(f"CHANGELOG.md: write the heading of {m.group(2)} as ## [{m.group(2)}]")
    return found, problems


def notes(found: list[Path]) -> str:
    """Keep each accepted fragment on its own lines, including at EOF."""
    return "".join(p.read_text(encoding="utf-8").rstrip("\n") + "\n" for p in found)


def release(plugin: Path, version: str, date: str) -> int:
    """Writes the section of `version` and deletes the fragments; the number of fragments."""
    found, problems = fragments(plugin)
    log = plugin / "CHANGELOG.md"
    text = log.read_text(encoding="utf-8") if log.is_file() else HEADER + UNRELEASED
    if problems:
        raise ValueError("; ".join(problems))
    if not found:
        raise ValueError("no fragment: a release says what changed")
    if version in versions(text):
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
        bad = [f"{c.relative_to(ROOT)}/{x}" for c in plugins() for x in fragments(c)[1]]
        print("\n".join(bad) or "changelog fragments: no problem")
        return 1 if bad else 0
    if not a.plugin:
        p.error("give the folder of the plugin crate")
    if not (a.plugin / "CHANGELOG.md").is_file() and not (a.plugin / "changelog.d").is_dir():
        p.error(f"{a.plugin}: no CHANGELOG.md and no changelog.d/ (is the folder right?)")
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
