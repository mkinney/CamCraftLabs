"""Pilot helper (CamCraftLabs#19): the `externalMcpServers` entry for a built
`camcraft-audit`, as docs/camcraft-audit.md ("Add it to CamCraft") states it.

CamCraft's external-MCP client refuses an entry with no `trustedHash` or with
a hash that differs from the program `command` names, and it refuses a
relative `command` with a folder in it. Each rebuild changes the hash. This
helper takes the SHA-256 of the built binary and prints the whole entry with
absolute paths, so the run inside a real CamCraft (CamCraftLabs#162) needs no
hand-typed hash. With `--check`, it reads a `prefs.json` and says whether the
entry with the same id still matches the binary.

usage:
  python3 pilot/camcraft-audit/prefs_entry.py --audit <camcraft-audit binary>
      --root <projects dir> [--id audit] [--check <prefs.json>]

The entry goes to stdout for the machine's own `prefs.json`; it carries local
paths, so it is never committed. Standard library only.
"""

import argparse
import hashlib
import json
import os
import re
import sys

from run_toolpath import wide_root

# The helper and the module it imports live in the same directory; the import
# works when the helper runs as a script (its directory is on the path).

# CamCraft's `check_server_id` (crates/app/src/mcp/external_tools.rs, main
# 328d3c3d, 2026-12-09): a letter, then letters, digits or '-', at most 32.
SERVER_ID = re.compile(r"[A-Za-z][A-Za-z0-9-]{0,31}")


def sha256_of(path):
    """Lower-case hex SHA-256 of the file at `path`, as the client compares."""
    digest = hashlib.sha256()
    with open(path, "rb") as fh:
        for block in iter(lambda: fh.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def entry(audit, root, server_id="audit"):
    """The `externalMcpServers` entry for the binary `audit` serving `root`.
    Raises ValueError when the entry would be refused or too wide."""
    command = os.path.abspath(audit)
    if not os.path.isfile(command):
        raise ValueError(f"no camcraft-audit binary at {audit}")
    if not os.access(command, os.X_OK):
        raise ValueError(f"{audit} is not executable")
    root = os.path.abspath(root)
    if not os.path.isdir(root):
        raise ValueError(f"no projects directory at {root}")
    # The resolved path too: a symlink to the home folder is the home folder.
    wide = wide_root(root) or wide_root(os.path.realpath(root))
    if wide:
        raise ValueError(f"--root is {wide}; give the projects directory")
    if not SERVER_ID.fullmatch(server_id):
        raise ValueError("--id: a server id is a letter, then letters, digits "
                         "or '-', at most 32 characters (CamCraft's check_server_id)")
    return {
        "id": server_id,
        "command": command,
        "args": ["mcp", "--root", root],
        "trustedHash": sha256_of(command),
        "enabled": True,
    }


def check(prefs_path, want):
    """Problems of the entry in `prefs_path` with the id of `want`; an empty
    list when the entry is there, enabled, and matches `want`."""
    with open(prefs_path, encoding="utf-8") as fh:
        prefs = json.load(fh)
    servers = prefs.get("externalMcpServers") if isinstance(prefs, dict) else None
    if not isinstance(servers, list):
        return ["no externalMcpServers list"]
    found = [s for s in servers if isinstance(s, dict) and s.get("id") == want["id"]]
    if not found:
        return [f"no entry with id {want['id']!r}"]
    if len(found) > 1:
        return [f"{len(found)} entries with id {want['id']!r}"]
    have = found[0]
    problems = []
    for key in ("command", "args", "trustedHash", "enabled"):
        if have.get(key) != want[key]:
            problems.append(f"{key} differs: prefs has {have.get(key)!r}, "
                            f"the binary needs {want[key]!r}")
    return problems


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--audit", required=True, help="the built camcraft-audit")
    ap.add_argument("--root", required=True, help="the projects directory")
    ap.add_argument("--id", default="audit", help="the server id (default audit)")
    ap.add_argument("--check", help="a prefs.json to compare with the binary")
    args = ap.parse_args(argv)
    try:
        want = entry(args.audit, args.root, args.id)
    except (OSError, ValueError) as err:
        print(f"prefs_entry: {err}", file=sys.stderr)
        return 2
    if args.check is None:
        print(json.dumps(want, indent=2))
        return 0
    try:
        problems = check(args.check, want)
    except (OSError, ValueError) as err:
        print(f"prefs_entry: {args.check}: {err}", file=sys.stderr)
        return 2
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print(f"entry {want['id']!r} matches the binary")
    return 0


if __name__ == "__main__":
    sys.exit(main())
