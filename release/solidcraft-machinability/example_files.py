"""The examples of a plugin repository (CamCraftLabs#1643): examples/README.md, and for each part its
SolidCraft design, its STEP file and its pictures.

repo_files.only_allowed runs `check` before anything goes public. The folder may be missing; when it
is there, its page links every file in it and nothing else. A design is a zip, so the look for
secrets and local paths goes through its members: packed, they do not show in the raw bytes.
Original code.
"""

import os
import re
import zipfile

PAGE = "examples/README.md"
NAME = re.compile(r"examples/(README\.md|[a-z0-9][a-z0-9-]*\.(sc|step|png))")
FILE_MAX_BYTES = 1024 * 1024
MEMBER_MAX_BYTES = 16 * 1024 * 1024
LINK = re.compile(r"\]\(([^)\s:]+)\)")  # no web address


def of(found):
    return {rel for rel in found if NAME.fullmatch(rel)}


def check(repo, examples, secrets):
    if not examples:
        return
    if PAGE not in examples:
        raise SystemExit(f"examples/ has no {PAGE}")
    with open(os.path.join(repo, PAGE), encoding="utf-8") as f:
        linked = {f"examples/{link}" for link in LINK.findall(f.read()) if not link.startswith("../")}
    files = examples - {PAGE}
    if linked != files:
        raise SystemExit(f"{PAGE}: links with no file {sorted(linked - files)}, files with no link "
                         f"{sorted(files - linked)}")
    for rel in sorted(files):
        path = os.path.join(repo, rel)
        if os.path.getsize(path) > FILE_MAX_BYTES:
            raise SystemExit(f"{rel} is over {FILE_MAX_BYTES} bytes; an example is small")
        if rel.endswith(".sc"):
            check_design(rel, path, secrets)


def check_design(rel, path, secrets):
    try:
        with zipfile.ZipFile(path) as design:
            for member in design.infolist():
                if member.file_size > MEMBER_MAX_BYTES:
                    raise SystemExit(f"{rel}: {member.filename} is over {MEMBER_MAX_BYTES} bytes unpacked")
                text = member.filename + "\n" + design.read(member).decode("latin-1")
                for pattern, what in secrets:
                    if pattern.search(text):
                        raise SystemExit(f"{rel}: {member.filename} looks like it holds {what}; nothing goes "
                                         "public until it is removed")
    except zipfile.BadZipFile:
        raise SystemExit(f"{rel} is not a SolidCraft design (no zip)") from None
