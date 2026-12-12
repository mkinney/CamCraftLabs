"""Workflow hygiene: every action pinned to a commit, every workflow with its own permissions.

CamCraftLabs#377. A tag such as `actions/checkout@v4` can be moved to other code;
a full commit SHA cannot. This check reads each workflow of this repository and
of the plugin release repositories kept here (`release/*/repo/.github/workflows/`)
and reports:

- a `uses:` that is not `owner/repo[/path]@<40-hex commit>`, or has no version
  comment after it (`# v7.0.1`), so a reader still sees what the SHA is;
- a `docker://` image without a `@sha256:` digest;
- a workflow without a top-level `permissions:` (the default token can write).

A local action (`uses: ./path`) needs no pin. Usage:

    python3 -I scripts/workflows/pinned.py [repository root]

Exit 0 when nothing is found, 1 with one line per finding. Our own code; the
rules follow GitHub's published guidance on security hardening for Actions.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

WORKFLOW_GLOBS = (
    ".github/workflows/*.yml",
    ".github/workflows/*.yaml",
    "release/*/repo/.github/workflows/*.yml",
    "release/*/repo/.github/workflows/*.yaml",
)

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(?P<value>.*)$")
PINNED = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+@[0-9a-f]{40}$")
DOCKER = re.compile(r"^docker://\S+@sha256:[0-9a-f]{64}$")
TOP_PERMISSIONS = re.compile(r"^permissions:")


def split_value(value: str) -> tuple[str, str]:
    """The action reference and the comment after it (without '#')."""
    value = value.strip()
    if value[:1] in "'\"":
        quote = value[0]
        end = value.find(quote, 1)
        if end < 0:
            return value, ""
        ref, rest = value[1:end], value[end + 1 :]
    else:
        ref, _, rest = value.partition(" ")
        if "#" in ref:
            ref, _, tail = ref.partition("#")
            rest = "#" + tail + " " + rest
    rest = rest.strip()
    comment = rest[1:].strip() if rest.startswith("#") else ""
    return ref.strip(), comment


def problems(text: str) -> list[tuple[int, str]]:
    """Findings of one workflow file, as (line number, text)."""
    found: list[tuple[int, str]] = []
    lines = text.splitlines()
    if not any(TOP_PERMISSIONS.match(line) for line in lines):
        found.append((1, "no top-level permissions: (the default token can write)"))
    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith("#"):
            continue
        m = USES.match(line)
        if not m:
            continue
        ref, comment = split_value(m["value"])
        if ref.startswith("./"):
            continue
        if ref.startswith("docker://"):
            if not DOCKER.match(ref):
                found.append((number, f"{ref}: docker image without a @sha256: digest"))
            continue
        if not PINNED.match(ref):
            found.append((number, f"{ref}: not pinned to a full commit SHA"))
        elif not comment:
            found.append((number, f"{ref}: no version comment after the SHA (# v1.2.3)"))
    return found


def workflow_files(root: Path) -> list[Path]:
    files: set[Path] = set()
    for pattern in WORKFLOW_GLOBS:
        files.update(root.glob(pattern))
    return sorted(files)


def check(root: Path) -> tuple[int, list[str]]:
    """The number of files read and one line per finding."""
    files = workflow_files(root)
    report: list[str] = []
    for path in files:
        try:
            text = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as err:
            report.append(f"{path.relative_to(root)}: cannot read: {err}")
            continue
        for number, what in problems(text):
            report.append(f"{path.relative_to(root)}:{number}: {what}")
    return len(files), report


def main(argv: list[str]) -> int:
    root = Path(argv[1]) if len(argv) > 1 else Path(__file__).resolve().parents[2]
    count, report = check(root)
    if count == 0:
        print(f"no workflow files under {root}", file=sys.stderr)
        return 1
    for line in report:
        print(line)
    if report:
        print(f"{len(report)} finding(s) in {count} workflow files", file=sys.stderr)
        return 1
    print(f"{count} workflow files: every action pinned, every workflow with permissions")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
