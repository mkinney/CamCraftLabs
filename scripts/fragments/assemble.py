#!/usr/bin/env python3
"""Provenance: our own changelog fragment assembly, CamCraftLabs#695."""
import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
PLUGINS = ("machinability", "moldability")


def assemble(base: str, directory: Path) -> str:
    """Insert fragments into Unreleased without changing historical releases."""
    marker = "## [Unreleased]\n"
    if base.count(marker) != 1:
        raise ValueError("changelog must have exactly one Unreleased heading")
    entries = []
    for path in sorted(directory.glob("*.md")):
        if not re.fullmatch(r"[0-9]+-[a-z0-9]+(?:-[a-z0-9]+)*\.md", path.name):
            raise ValueError("fragment needs an issue number and lowercase slug")
        entry = path.read_text(encoding="utf-8").strip()
        if not entry.startswith("- ") or any(
            line.startswith("#") for line in entry.splitlines()
        ):
            raise ValueError("fragment must contain changelog bullets, without headings")
        entries.append(entry)
    if not entries:
        return base
    before, after = base.split(marker)
    return before + marker + "\n" + "\n".join(entries) + "\n" + after


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plugin", choices=PLUGINS)
    parser.add_argument("--out", type=Path, required=True,
                        help="write an assembled release input outside the source changelog")
    args = parser.parse_args()
    source = ROOT / "crates" / f"{args.plugin}-plugin" / "CHANGELOG.md"
    if args.out.resolve() == source.resolve():
        parser.error("use a separate output; source changelogs are release history")
    try:
        content = assemble(source.read_text(encoding="utf-8"),
                           ROOT / "changelog.d" / args.plugin)
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(content, encoding="utf-8")
    except (ValueError, OSError) as error:
        parser.exit(1, f"changelog assembly failed: {error}\n")


if __name__ == "__main__":
    main()
