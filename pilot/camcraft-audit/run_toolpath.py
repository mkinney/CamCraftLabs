"""Pilot driver (CamCraftLabs#19): the recorded `audit_toolpath` run.

Drives the `camcraft-audit` MCP server over a cl-check case file (the pilot's
own format: `pilot/clcheck/cases.toml`, `pilot/clcheck/seeded.toml`) and the
CamCraft checkout the case paths point into. The tool runs on the local docker
host: the pilot containers of `pilot/clcheck/containers.sh` (`-` mode brings
them up on the local docker). The server reads only inside its `--root`, so
the case file and the checkout must sit under one directory; the driver passes
the common directory of the two unless `--root` says otherwise.

usage:
  python3 pilot/camcraft-audit/run_toolpath.py --cases <case file> --camcraft <dir>
      [--audit <camcraft-audit>] [--out <results dir>] [--name <stem>]
      [--root <dir>] [--case <substring>] [--sim] [--note <text>]

Writes `<out>/<name>.json` (the run record) and `<out>/<name>.txt` (the
summary). Every recorded path is relative to the root or the current directory,
so a run from a home directory commits no absolute path. Standard library only.
"""

import argparse
import json
import os
import sys
import time

from run_pr_build import Mcp, audit_result, cli_relative

# The driver and the module it imports live in the same directory; the import
# works when the driver runs as a script (its directory is on the path).


def default_root(cases, camcraft):
    """The directory both the case file and the checkout sit in: the server
    reads only inside its root, and the two are its only inputs."""
    return os.path.commonpath([
        os.path.dirname(os.path.abspath(cases)),
        os.path.abspath(camcraft),
    ])


def wide_root(root):
    """Why `root` is too wide to be the server's root, or None: the filesystem
    root or the user's home folder, where the server would read the whole
    filesystem and a record would carry private folder names. `default_root`
    can hand back `/` when the two inputs share no directory; `main` refuses
    it instead of running with it."""
    if root == os.sep:
        return "the filesystem root"
    home = os.path.expanduser("~")
    if home and os.path.abspath(home) == root:
        return "the user's home folder"
    return None


def rel_to(path, base):
    """`path` recorded relative to `base`; a path outside `base` keeps only
    its file name, so a record never carries an absolute private path."""
    rel = os.path.relpath(path, base)
    if rel == os.pardir or rel.startswith(os.pardir + os.sep):
        return os.path.basename(path)
    return rel


def summary(record):
    lines = ["camcraft-audit toolpath run (CamCraftLabs#19)", ""]
    if record.get("note"):
        lines += [f"Note: {record['note']}", ""]
    lines += [
        f"cases: {record['cases']}",
        f"camcraft: {record['camcraft']}",
        f"case filter: {record['case_filter'] or '(all)'}",
        f"sim: {'on' if record['sim'] else 'off'}",
        f"audit: {record['audit']}",
        "",
    ]
    res = record["result"]
    if not res["ok"]:
        lines += [f"ERROR: {res['error']}", ""]
        return "\n".join(lines)
    found = res["findings"]
    more = (f" ({res['count'] - len(found)} more than this record holds)"
            if res["count"] > len(found) else "")
    lines.append(f"{res['count']} finding(s){more}")
    for f in found:
        where = f["file"] or ""
        if f["line"] is not None:
            where += f":{f['line']}"
        lines.append(f"  {f['rule_id']} [{f['severity']}] {f['what']}"
                     + (f" ({where})" if where else ""))
    lines.append("")
    return "\n".join(lines)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cases", required=True, help="the cl-check case file (a .toml)")
    ap.add_argument("--camcraft", required=True,
                    help="the CamCraft checkout the case paths point into")
    ap.add_argument("--audit", default=None, help="the camcraft-audit binary")
    ap.add_argument("--out", required=True, help="results directory")
    ap.add_argument("--name", default="toolpath",
                    help="results file stem (<name>.json and <name>.txt)")
    ap.add_argument("--root", default=None,
                    help="the server's root (default: the directory both inputs sit in)")
    ap.add_argument("--case", default=None, help="run only the case whose name contains this")
    ap.add_argument("--sim", action="store_true",
                    help="add the CAMotics simulation (the containers must carry it)")
    ap.add_argument("--note", default=None, help="recorded with the results (what ran)")
    args = ap.parse_args(argv)

    if not os.path.isfile(args.cases):
        ap.error(f"--cases {args.cases} is not a file")
    if not os.path.isdir(args.camcraft):
        ap.error(f"--camcraft {args.camcraft} is not a directory")
    audit_cmd = args.audit
    if audit_cmd is None:
        here = os.path.dirname(os.path.abspath(__file__))
        audit_cmd = os.path.join(here, "..", "..", "target", "release", "camcraft-audit")
    if not os.path.exists(audit_cmd) and not any(
            os.path.exists(os.path.join(d, audit_cmd)) for d in os.get_exec_path()):
        ap.error(f"camcraft-audit: {audit_cmd} not found")

    cases = os.path.abspath(args.cases)
    camcraft = os.path.abspath(args.camcraft)
    root = os.path.abspath(args.root) if args.root else default_root(cases, camcraft)
    why = wide_root(root)
    if why:
        ap.error(f"the root {root} is {why}: it would let the server read the "
                 "whole filesystem and put private folder names in the record; "
                 "give a narrower --root or stage the two inputs under one directory")

    audit = Mcp([audit_cmd, "mcp", "--root", root])
    try:
        started = time.time()
        call = {"cases": cases, "camcraft": camcraft, "sim": args.sim}
        if args.case:
            call["case"] = args.case
        result = audit.tool("audit_toolpath", call)
        seconds = round(time.time() - started, 1)
    finally:
        audit.close()

    record = {
        "driver": "pilot/camcraft-audit/run_toolpath.py",
        "audit": cli_relative(audit_cmd),
        "cases": rel_to(cases, root),
        "camcraft": rel_to(camcraft, root),
        "case_filter": args.case,
        "sim": args.sim,
        "note": args.note,
        "result": audit_result(result, root),
        "seconds": seconds,
    }
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, args.name + ".json"), "w") as fh:
        json.dump(record, fh, indent=1)
        fh.write("\n")
    with open(os.path.join(args.out, args.name + ".txt"), "w") as fh:
        fh.write(summary(record))
    res = record["result"]
    print(f"{res['count']} finding(s), results in {args.out}")
    return 0 if res["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
