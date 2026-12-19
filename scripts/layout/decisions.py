#!/usr/bin/env python3
"""The decision index, made from the decision files (CamCraftLabs#695).

    python3 scripts/layout/decisions.py            print the index as a Markdown table
    python3 scripts/layout/decisions.py --check    fail on a file that gives no index row

Each docs/decisions/<issue>-<slug>.md starts with front matter:

    ---
    issue: 695
    summary: "one line for the index"
    ---

`summary` is a JSON string. A file without front matter is listed with its first heading. The
index is not committed, because every pull request would change it at the same place.

Provenance: our own code.
"""

import argparse
import json
import re
import sys
from pathlib import Path

FOLDER = Path(__file__).resolve().parents[2] / "docs/decisions"
HEADING = re.compile(r"^#{1,2} (?:CamCraftLabs#(\d+)\s*[-:]?\s*)?(.+)$", re.M)
NAME = re.compile(r"^(\d+)-[a-z0-9][a-z0-9.-]*\.md$")
# Files from before the naming rule.
OLD_NAMES = {"readme-matches-main.md"}


def front_matter(text: str) -> dict[str, str]:
    """The keys of the front matter; empty when the file has none. Raises ValueError."""
    if not text.startswith("---\n"):
        return {}
    head, mark, _ = text[4:].partition("\n---\n")
    if not mark:
        raise ValueError("the front matter has no closing ---")
    out = {}
    for line in head.splitlines():
        key, colon, value = line.partition(": ")
        if not colon or key not in ("issue", "summary", "also_issue", "also_summary") or key in out:
            raise ValueError(f"front matter line not understood: {line[:60]!r}")
        if key.endswith("summary"):
            value = json.loads(value)
            if not isinstance(value, str) or not value.strip() or "\n" in value:
                raise ValueError(f"{key} must be one line of text")
        elif not value.isdigit():
            raise ValueError(f"{key} must be an issue number")
        out[key] = value
    if ("issue" in out, "also_issue" in out) != ("summary" in out, "also_summary" in out) or "issue" not in out:
        raise ValueError("the front matter needs issue and summary")
    return out


def rows(folder: Path = FOLDER) -> tuple[list[tuple[int, str, str]], list[str]]:
    """The rows (issue, summary, file), newest issue first, and the problems."""
    found, problems = [], []
    for path in sorted(folder.glob("*.md")):
        if path.name == "README.md":
            continue
        name = NAME.match(path.name)
        if not name and path.name not in OLD_NAMES:
            problems.append(f"{path.name}: the name must be <issue>-<slug>.md")
            continue
        text = path.read_text(encoding="utf-8")
        try:
            meta = front_matter(text)
        except ValueError as e:
            problems.append(f"{path.name}: {e}")
            continue
        if meta:
            found.append((int(meta["issue"]), meta["summary"], path.name))
            if "also_issue" in meta:
                found.append((int(meta["also_issue"]), meta["also_summary"], path.name))
        elif m := HEADING.search(text):
            found.append((int(m.group(1) or (name.group(1) if name else 0)), m.group(2).strip(), path.name))
        else:
            problems.append(f"{path.name}: no front matter and no heading")
    if "| CamCraftLabs#" in (folder / "README.md").read_text(encoding="utf-8"):
        problems.append("README.md: an index row; write it as the front matter of the decision file")
    return sorted(found, key=lambda r: (-r[0], r[2])), problems


def table(found: list[tuple[int, str, str]]) -> str:
    lines = ["| Issue | Decision | File |", "|---|---|---|"]
    for issue, summary, name in found:
        text = re.sub(r"(?<!\\)\|", r"\\|", summary)
        lines.append(f"| CamCraftLabs#{issue} | {text} | [{name}]({name}) |")
    return "\n".join(lines)


def main() -> int:
    p = argparse.ArgumentParser(description="The decision index, made from the decision files.")
    p.add_argument("--check", action="store_true", help="print only the problems; exit 1 when there are any")
    a = p.parse_args()
    found, problems = rows()
    for problem in problems:
        print(f"docs/decisions/{problem}", file=sys.stderr)
    if a.check:
        print(f"{len(found)} index rows, {len(problems)} problems")
    else:
        print(table(found))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
