#!/usr/bin/env python3
"""Which pull requests need the Rust jobs of ci.yml (CamCraftLabs#1125).

A lane of `lanes.py` lists the paths that START it. The workspace build and its
tests read files all over the repository, so for them the list is the other way
round: they start on every change, except when each changed file is TEXT that no
crate reads. Two flags:

- `rust`: the workspace jobs (`rust_lint`, `rust_tests`, `machinability-step`, `ncfacts-extract`).
- `glossary_terms`: the one Rust test that reads `data/glossary/`, for a pull request
  that changes only text and the glossary (with `rust` on, that test runs there).

A file is text when it is under TEXT, not under READ_WHOLE, and its name does not
occur in the files the Rust build reads (CODE). That search runs at each decision, so
a new test that names a page starts the Rust jobs for that page with no list to edit.
Every doubt starts the jobs: no diff, an empty diff, an unknown path, an unknown
event. A push to `main` always runs them. Provenance: our own code.

    python3 -I scripts/workflows/scope.py decide --out "$GITHUB_OUTPUT"
    python3 -I scripts/workflows/scope.py text      # the text files of this tree
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))  # `python3 -I` drops the script folder from the path

from lanes import changed_files, matches  # noqa: E402

FLAGS = ("glossary_terms", "rust")

GLOSSARY = "data/glossary/"

# Text, translated pages, and the Python tools of the site (tested by jobs that always run).
TEXT = (
    ".github/ISSUE_TEMPLATE/**",
    "data/camcraft-i18n/**",
    "docs/**",
    "pilot/docs-full/**",
    "pilot/docs-i18n/**",
    "pilot/scbook/**",
    "scripts/glossary/**",
    "scripts/site/**",
    "tools/docs-i18n/**",
)

# Folders under TEXT that a crate reads as a whole, without the names of the files.
READ_WHOLE = (
    "docs/machinability-rules/**",
    "docs/mold-rules/**",
    "docs/ncfacts-audit/**",
    "docs/schemas/**",
    "docs/tools/**",
)

# What the Rust build and its tests are made of; a name that occurs here is read by them.
CODE = ("build-support", "crates", "data", "machines", "rules")

# Crates name many pages of these folders, some through a variable for the folder, so the file name
# alone counts. In the other text folders it is searched with its folder: a translated page may
# have the name of a page that a crate knows from elsewhere, and `build.sh` is in many folders.
NAME_ALONE = ("docs/", ".github/")

# Names that many folders have: these are searched with their folder everywhere.
COMMON = ("README.md", "index.md", "index.html", "CHANGELOG.md")


def needle(path: str) -> bytes:
    """What a crate that reads `path` has in its source: the file name, or the folder and the name."""
    parts = path.split("/")
    alone = path.startswith(NAME_ALONE) and parts[-1] not in COMMON
    return "/".join(parts[-1:] if alone else parts[-2:]).encode()


def code_of(root: str) -> list[bytes]:
    """The content of every tracked file of CODE that is not text itself."""
    names = subprocess.run(["git", "-C", root, "ls-files", "-z", "--", *CODE],
                           check=True, capture_output=True).stdout.decode().split("\0")
    out = []
    for name in names:
        if name and not name.startswith(GLOSSARY) and not matches([name], TEXT):
            file = Path(root, name)
            if file.is_file():
                out.append(file.read_bytes())
    return out


def is_text(path: str, code: list[bytes]) -> bool:
    """`path` is text that no crate reads."""
    if not matches([path], TEXT) or matches([path], READ_WHOLE):
        return False
    name = needle(path)
    return not any(name in content for content in code)


def scope(*, event: str, changed: list[str] | None, code: list[bytes]) -> dict[str, bool]:
    """The two flags for one event."""
    if event != "pull_request" or not changed:
        return {"rust": True, "glossary_terms": False}
    glossary = [path for path in changed if path.startswith(GLOSSARY)]
    rust = not all(path in glossary or is_text(path, code) for path in changed)
    return {"rust": rust, "glossary_terms": bool(glossary) and not rust}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=["decide", "text"])
    parser.add_argument("--out", help="write the key=value lines to this file ($GITHUB_OUTPUT)")
    args = parser.parse_args(argv)
    env = os.environ
    root = env.get("REPO_ROOT", ".")
    code = code_of(root)
    if args.command == "text":
        names = subprocess.run(["git", "-C", root, "ls-files", "-z"],
                               check=True, capture_output=True).stdout.decode().split("\0")
        print("\n".join(name for name in names if name and is_text(name, code)))
        return 0
    event = env.get("EVENT_NAME", "")
    changed = changed_files(event=event, ref=env.get("REF", ""), base=env.get("BASE_SHA", ""),
                            head=env.get("HEAD_SHA", ""), root=root)
    flags = scope(event=event, changed=changed, code=code)
    text = "".join(f"{key}={'true' if flags[key] else 'false'}\n" for key in FLAGS)
    sys.stdout.write(text)
    if args.out:
        with open(args.out, "a", encoding="utf-8") as handle:
            handle.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
