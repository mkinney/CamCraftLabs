"""Pilot driver (CamCraftLabs#19): `camcraft-audit` through CamCraft's own
external-MCP client.

The run inside the CamCraft app waits for CamCraft #3813 (nothing in the app
starts an external server yet). This driver runs the part that exists: the
client code CamCraft ships (`crates/app/src/mcp/external_client.rs`, the
`externalMcpServers` preference and the provider tool rows), built from one
CamCraft commit, against a built `camcraft-audit`, over catalog projects of the
same commit.

Steps: export the commit with `git archive` into a scratch directory (the
given checkout is only read), copy `camcraft_client/camcraft_audit_client.rs`
in as an example of the `camcraft-app` crate, write a `prefs.json` with the
entry `prefs_entry.py` prints (the binary's SHA-256 as `trustedHash`), and run
the example with `cargo run`. It reads the preferences as CamCraft does,
connects, lists the tools under CamCraft's names, and calls `audit_project`
(with the posted program beside the project) and `audit_nc` for each project.

usage:
  python3 pilot/camcraft-audit/run_camcraft_client.py --camcraft <checkout>
      --audit <camcraft-audit> --out <results dir>
      [--commit <rev>] [--project <path under examples/>]... [--control <c>]
      [--name <stem>] [--work <dir>] [--target-dir <dir>] [--cargo <cargo>]
      [--note <text>]

Writes `<out>/<name>.json` (the run record) and `<out>/<name>.txt` (the
summary). Every recorded path is relative to the export's `examples/`
directory, so no record carries a local path. Standard library only.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

from prefs_entry import entry
from run_pr_build import audit_result

# The driver and the modules it imports live in the same directory; the
# imports work when the driver runs as a script (its directory is on the path).

HERE = os.path.dirname(os.path.abspath(__file__))
CLIENT_SOURCE = os.path.join(HERE, "camcraft_client", "camcraft_audit_client.rs")
EXAMPLE = "camcraft_audit_client"
# CamCraft's preferences format tag (`FORMAT`, crates/app/src/prefs.rs).
PREFS_FORMAT = "camcraft-prefs/1"
DEFAULT_PROJECTS = (
    "catalog/2d/first-part/first-part.camproj",
    "catalog/multiaxis/wrapped/wrapped.camproj",
)


def export(camcraft, commit, dest):
    """`commit` of the checkout `camcraft` as plain files in `dest`; returns
    the full commit id. Only `git rev-parse` and `git archive` read the
    checkout."""
    full = subprocess.run(["git", "-C", camcraft, "rev-parse", "--verify", commit + "^{commit}"],
                          capture_output=True, text=True, check=True).stdout.strip()
    with tempfile.TemporaryFile() as tar:
        subprocess.run(["git", "-C", camcraft, "archive", "--format=tar", full],
                       stdout=tar, check=True)
        tar.seek(0)
        with tarfile.open(fileobj=tar) as archive:
            archive.extractall(dest, filter="data")
    return full


def stage_client(export_dir):
    """The client program as an example of the `camcraft-app` crate."""
    examples = os.path.join(export_dir, "crates", "app", "examples")
    if not os.path.isdir(os.path.join(export_dir, "crates", "app")):
        raise ValueError("the export has no crates/app: not a CamCraft tree")
    os.makedirs(examples, exist_ok=True)
    shutil.copyfile(CLIENT_SOURCE, os.path.join(examples, EXAMPLE + ".rs"))


def calls_for(projects, root, control):
    """One `audit_project` call for each project (with `nc` when its posted
    program is beside it) and one `audit_nc` call for that program. Paths are
    absolute: CamCraft passes the model's arguments unchanged, and the
    server's working directory is not documented."""
    calls = []
    for rel in projects:
        project = os.path.join(root, rel)
        if not os.path.isfile(project):
            raise ValueError(f"no project {rel} under the export's examples/")
        nc = project[: -len(".camproj")] + ".nc"
        args = {"path": project}
        if os.path.isfile(nc):
            args["nc"] = nc
        calls.append({"tool": "audit__audit_project", "arguments": args})
        if os.path.isfile(nc):
            calls.append({"tool": "audit__audit_nc", "arguments": {"control": control, "path": nc}})
    return calls


def prefs_text(server):
    """A preferences file with the one server entry and nothing else."""
    return json.dumps({"format": PREFS_FORMAT, "externalMcpServers": [server]}, indent=1)


def run_client(export_dir, prefs, calls, server_id, cargo, target_dir):
    """Build and run the example; its stdout is one JSON record."""
    cmd = [cargo, "run", "-q", "-p", "camcraft-app", "--example", EXAMPLE]
    if target_dir:
        cmd += ["--target-dir", target_dir]
    cmd += ["--", prefs, server_id, calls]
    done = subprocess.run(cmd, cwd=export_dir, capture_output=True, text=True)
    lines = [ln for ln in done.stdout.splitlines() if ln.strip()]
    if not lines:
        tail = "\n".join(done.stderr.splitlines()[-20:])
        raise RuntimeError(f"the client printed no record (exit {done.returncode}):\n{tail}")
    return json.loads(lines[-1])


def scrub(value, root):
    """`value` with every string path under `root` (as given or resolved: a
    temp directory can sit behind a symlink) made relative to it, and any
    other absolute path cut to its file name, so a record carries no local
    path."""
    if isinstance(value, dict):
        return {k: scrub(v, root) for k, v in value.items()}
    if isinstance(value, list):
        return [scrub(v, root) for v in value]
    if isinstance(value, str):
        out = value
        for base in sorted({root, os.path.realpath(root)}, key=len, reverse=True):
            out = out.replace(base.rstrip(os.sep) + os.sep, "")
        if os.path.isabs(out):
            return os.path.basename(out)
        return ABS_PATH.sub(lambda m: os.path.basename(m.group(0).rstrip("/")), out)
    return value


# An absolute path inside a longer string (an error that names a program or a
# folder): a `/` that does not follow a word, a `.`, `/`, `:` or `~`, then no
# space, quote or bracket. URLs (`https://`) and relative paths (`a/b`) stay.
ABS_PATH = re.compile(r"(?<![\w./:~-])/[^\s'\"`()\[\]{},;]+")


def record_of(client, root, commit, note, control, seconds):
    """The run record: the client's record with every path made relative, and
    each call's answer reduced to the findings and their citations."""
    calls = []
    for call in client.get("calls", []):
        row = {"tool": call.get("tool"), "arguments": call.get("arguments"),
               "without_yes": call.get("without_yes")}
        if "error" in call:
            row["result"] = {"ok": False, "error": call["error"], "count": 0, "findings": []}
        else:
            row["result"] = cited(call.get("result") or {}, root)
        calls.append(row)
    base = {k: v for k, v in client.items() if k != "calls"}
    return scrub({
        "driver": "pilot/camcraft-audit/run_camcraft_client.py",
        "camcraft_commit": commit,
        "note": note,
        "control": control,
        **base,
        "calls": calls,
        "seconds": seconds,
    }, root)


def cited(result, root):
    """The audit answer with each finding's citation (document and page)."""
    out = audit_result(result, root)
    report = result.get("structuredContent") or {}
    for row, f in zip(out["findings"], report.get("findings", [])):
        source = (f.get("why") or {}).get("source") or {}
        row["page"] = source.get("page")
        row["ncfact"] = source.get("ncfact")
    return out


def failed(record):
    """Why the run failed, or None: the client failed, a cloud model's turn
    was not refused, a tool was refused, or a call that asks first ran without
    the person's yes."""
    if not record.get("ok"):
        return record.get("error") or "the client failed"
    if not record.get("cloud_turn_refused"):
        return "a cloud model's turn was not refused"
    if not record.get("tools"):
        return "the client listed no tool"
    for call in record.get("calls", []):
        if not call["result"]["ok"]:
            return f"{call['tool']}: {call['result']['error']}"
        if not call.get("without_yes"):
            return f"{call['tool']} ran without the person's yes"
    return None


def summary(record):
    lines = ["camcraft-audit through CamCraft's own external-MCP client (CamCraftLabs#19)", ""]
    if record.get("note"):
        lines += [f"Note: {record['note']}", ""]
    lines += [f"CamCraft commit: {record['camcraft_commit']}", f"control: {record['control']}", ""]
    if not record.get("ok"):
        lines += [f"ERROR: {record.get('error')}", ""]
        return "\n".join(lines)
    lines.append(f"protocol: {record['protocol']}")
    lines.append(f"prefs notes: {record['prefs_notes'] or 'none'}")
    lines.append(f"cloud-model turn: {record['cloud_turn_refused'] or 'NOT refused'}")
    lines.append("tools as CamCraft lists them:")
    for t in record["tools"]:
        lines.append(f"  {t['full_name']} (asks first: {'yes' if t['asks_first'] else 'no'})")
    for name in record["refused_tools"]:
        lines.append(f"  refused: {name}")
    for p in record["providers"]:
        lines.append(f"  in the {p['provider']} request: {', '.join(p['external_tools_carried']) or 'none'}")
    lines.append("")
    for call in record["calls"]:
        res = call["result"]
        target = call["arguments"].get("path", "")
        lines.append(f"== {call['tool']} {target}")
        lines.append(f"  without the person's yes: {call['without_yes'] or 'RAN'}")
        if not res["ok"]:
            lines.append(f"  ERROR: {res['error']}")
            continue
        shown = res["findings"][:20]
        lines.append(f"  {res['count']} finding(s)"
                     + (f", the first {len(shown)} shown" if res["count"] > len(shown) else ""))
        for f in shown:
            where = f["file"] or ""
            if f["line"] is not None:
                where += f":{f['line']}"
            cite = f["source"] or f.get("ncfact") or "no source"
            if f.get("page") is not None:
                cite += f" p.{f['page']}"
            lines.append(f"    {f['rule_id']} [{f['severity']}] {f['what']} ({where}) - {cite}")
    lines.append("")
    return "\n".join(lines)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--camcraft", required=True, help="a CamCraft checkout (only read)")
    ap.add_argument("--commit", default="HEAD", help="the CamCraft commit to build (default HEAD)")
    ap.add_argument("--audit", required=True, help="the built camcraft-audit")
    ap.add_argument("--out", required=True, help="results directory")
    ap.add_argument("--name", default="camcraft-client", help="results file stem")
    ap.add_argument("--project", action="append", default=None,
                    help="a .camproj under the export's examples/ (repeatable)")
    ap.add_argument("--control", default="fanuc-0if-mc", help="the audit_nc control")
    ap.add_argument("--work", default=None, help="scratch directory (a temp directory by default)")
    ap.add_argument("--target-dir", default=None, help="cargo target directory to reuse")
    ap.add_argument("--cargo", default="cargo", help="the cargo program")
    ap.add_argument("--note", default=None, help="recorded with the results (what ran)")
    args = ap.parse_args(argv)

    if not os.path.isdir(args.camcraft):
        ap.error(f"--camcraft {args.camcraft} is not a directory")
    work = os.path.abspath(args.work or tempfile.mkdtemp(prefix="camcraft-client-run-"))
    tree = os.path.join(work, "camcraft")
    if os.path.exists(tree):
        ap.error(f"{tree} exists: give an empty --work")
    os.makedirs(tree)
    try:
        commit = export(os.path.abspath(args.camcraft), args.commit, tree)
        stage_client(tree)
        root = os.path.join(tree, "examples")
        server = entry(args.audit, root)
        calls = calls_for(args.project or DEFAULT_PROJECTS, root, args.control)
    except (OSError, ValueError, subprocess.CalledProcessError) as err:
        print(f"run_camcraft_client: {err}", file=sys.stderr)
        return 2
    prefs = os.path.join(work, "prefs.json")
    calls_path = os.path.join(work, "calls.json")
    with open(prefs, "w", encoding="utf-8") as fh:
        fh.write(prefs_text(server))
    with open(calls_path, "w", encoding="utf-8") as fh:
        json.dump(calls, fh)

    started = time.time()
    try:
        client = run_client(tree, prefs, calls_path, server["id"], args.cargo, args.target_dir)
    except (OSError, RuntimeError, ValueError) as err:
        client = {"ok": False, "error": str(err)}
    record = record_of(client, root, commit, args.note, args.control,
                       round(time.time() - started, 1))
    os.makedirs(args.out, exist_ok=True)
    with open(os.path.join(args.out, args.name + ".json"), "w", encoding="utf-8") as fh:
        json.dump(record, fh, indent=1)
        fh.write("\n")
    with open(os.path.join(args.out, args.name + ".txt"), "w", encoding="utf-8") as fh:
        fh.write(summary(record))
    why = failed(record)
    print(f"{'FAILED: ' + why if why else 'ok'}; results in {args.out}")
    return 1 if why else 0


if __name__ == "__main__":
    sys.exit(main())
