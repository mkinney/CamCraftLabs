"""Pilot helper (CamCraftLabs#93, #162): has CamCraft wired its external MCP
servers into the chat on a given commit?

The recorded run inside a real CamCraft (CamCraftLabs#162, step 1) waits for
CamCraft #3813. On CamCraft main up to 1778996 (2026-12-10) the wiring is
missing in two places, read from CamCraft's own source: `tools_in` in
`crates/app/src/mcp/provider.rs` passes the empty list `&[]` to
`tools_with_external`, and nothing outside the client's own module calls
`ExternalClient::connect`. This helper reads one commit of a CamCraft checkout
(only `git show` and `git grep`; the checkout is not changed) and reports both.

usage:
  python3 pilot/camcraft-audit/wiring_check.py --camcraft <checkout> [--commit <rev>]

Exit 0 when both are wired (go on with step 2 of #162), 1 when one is not, 2
when the commit cannot be read or `tools_in` is gone (read the source by
hand). Standard library only.
"""

import argparse
import re
import subprocess
import sys

PROVIDER = "crates/app/src/mcp/provider.rs"
CLIENT_MODULE = "crates/app/src/mcp/external_client"
CONNECT = "ExternalClient::connect"


def tools_in_body(source):
    """The body of `fn tools_in` in `source`, or None when there is none.
    The body runs from the first `{` after the name to its matching `}`."""
    found = re.search(r"\bfn\s+tools_in\s*\(", source)
    if not found:
        return None
    start = source.find("{", found.end())
    if start < 0:
        return None
    depth = 0
    for i in range(start, len(source)):
        if source[i] == "{":
            depth += 1
        elif source[i] == "}":
            depth -= 1
            if depth == 0:
                return source[start + 1:i]
    return None


def passes_external(body):
    """True when `body` calls `tools_with_external` with a last argument that
    is not the empty list `&[]`; False when it passes `&[]` or does not call
    it. A body that builds the list elsewhere and passes a name counts as
    wired."""
    calls = re.findall(r"tools_with_external\s*\((.*?)\)\s*;?\s*$", body, re.S | re.M)
    if not calls:
        return False
    for args in calls:
        last = args.rsplit(",", 1)[-1].strip()
        if re.fullmatch(r"&\s*\[\s*\]", last) is None:
            return True
    return False


def connect_callers(paths):
    """The files among `paths` that call `ExternalClient::connect`, leaving
    out the client's own module and test files."""
    return sorted(p for p in paths
                  if not p.startswith(CLIENT_MODULE)
                  and "/tests/" not in p and not p.endswith("_tests.rs"))


def git(camcraft, *args):
    return subprocess.run(["git", "-C", camcraft, *args],
                          capture_output=True, text=True, check=False)


def check(camcraft, commit):
    """(code, lines) for `commit` of the checkout `camcraft`."""
    rev = git(camcraft, "rev-parse", "--verify", commit + "^{commit}")
    if rev.returncode != 0:
        return 2, [f"cannot read commit {commit!r}: {rev.stderr.strip()}"]
    full = rev.stdout.strip()
    shown = git(camcraft, "show", f"{full}:{PROVIDER}")
    if shown.returncode != 0:
        return 2, [f"CamCraft {full[:9]}: no {PROVIDER}; read the source by hand"]
    body = tools_in_body(shown.stdout)
    if body is None:
        return 2, [f"CamCraft {full[:9]}: no fn tools_in in {PROVIDER}; read the source by hand"]
    grep = git(camcraft, "grep", "-l", "-F", CONNECT, full, "--", "*.rs")
    paths = [line.split(":", 1)[1] for line in grep.stdout.splitlines() if ":" in line]
    callers = connect_callers(paths)
    wired = passes_external(body)
    lines = [f"CamCraft commit: {full}",
             f"tools_in passes external tools: {'yes' if wired else 'no (it passes &[])'}",
             "ExternalClient::connect called outside its module: "
             + (", ".join(callers) if callers else "no")]
    if wired and callers:
        lines.append("wired: go on with step 2 of CamCraftLabs#162")
        return 0, lines
    lines.append("not wired: the run inside CamCraft still waits for CamCraft #3813")
    return 1, lines


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--camcraft", required=True, help="a CamCraft checkout (only read)")
    ap.add_argument("--commit", default="HEAD", help="the commit to read (default HEAD)")
    args = ap.parse_args(argv)
    try:
        code, lines = check(args.camcraft, args.commit)
    except OSError as err:
        print(f"wiring_check: {err}", file=sys.stderr)
        return 2
    out = sys.stdout if code < 2 else sys.stderr
    for line in lines:
        print(line, file=out)
    return code


if __name__ == "__main__":
    sys.exit(main())
