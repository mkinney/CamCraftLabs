"""Pilot driver (CamCraftLabs#19): the headless run against a CamCraft build.

Drives `camcraft-cli mcp` (the public headless lane of CamCraft) over every
`.camproj` under `--projects`: open read-only, generate, post, save a copy.
Then drives the `camcraft-audit` MCP server over the saved project and the
posted program: `audit_nc` on the program, `audit_project` on the project
(with `nc` when the post succeeded). Point `--camcraft` at the build of a
pull request to run the same script against it; the results say which build
ran (`--note`).

usage:
  python3 pilot/camcraft-audit/run_pr_build.py --projects <dir> --out <dir>
      [--camcraft <camcraft-cli>] [--audit <camcraft-audit>]
      [--control <control>] [--only <substring>] [--work <dir>] [--note <text>]

Writes `<out>/pr-build.json` (every finding) and `<out>/pr-build.txt` (the
summary). The generated programs and saved copies stay in `--work` (a temp
directory by default); they are not results, and a finding's `file` is
recorded relative to `--work`, so no run records an absolute scratch path.
Standard library only.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import time

PROTOCOL = "2025-06-18"


class Mcp:
    """One JSON-RPC 2.0 stdio session with an MCP server."""

    def __init__(self, cmd):
        self.proc = subprocess.Popen(
            cmd,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
        )
        self.next_id = 0
        self.call("initialize", {
            "protocolVersion": PROTOCOL,
            "capabilities": {},
            "clientInfo": {"name": "camcraft-audit-pilot", "version": "0"},
        })
        self.notify("notifications/initialized")

    def notify(self, method):
        self._send({"jsonrpc": "2.0", "method": method})

    def _send(self, obj):
        self.proc.stdin.write(json.dumps(obj) + "\n")
        self.proc.stdin.flush()

    def call(self, method, params):
        self.next_id += 1
        self._send({"jsonrpc": "2.0", "id": self.next_id, "method": method, "params": params})
        line = self.proc.stdout.readline()
        if not line.strip():
            raise RuntimeError(f"{method}: the server closed the session")
        reply = json.loads(line)
        if "error" in reply:
            raise RuntimeError(f"{method}: {reply['error']}")
        return reply.get("result", {})

    def tool(self, name, arguments):
        return self.call("tools/call", {"name": name, "arguments": arguments})

    def close(self):
        try:
            self.proc.stdin.close()
        except OSError:
            pass
        try:
            self.proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def tool_error(result):
    """The text of a tool result that failed, or None."""
    if result.get("isError"):
        parts = [c.get("text", "") for c in result.get("content", [])]
        return "\n".join(p for p in parts if p) or "failed"
    return None


def work_relative(file, work_dir):
    """A finding's `file` recorded relative to the work directory: the work
    directory is scratch (a temp directory by default), and a run from a home
    directory must not commit an absolute path into the results."""
    if not file:
        return file
    try:
        rel = os.path.relpath(file, work_dir)
    except ValueError:
        return file
    return rel if not rel.startswith(os.pardir + os.sep) and rel != os.pardir else file


def source_relative(doc, work_dir):
    """A finding's `source` recorded without an absolute path: the source of
    a posted finding is the program's path plus a label, and the program
    lives in the work directory (a run from a home directory must not commit
    a private path). A source that is not an absolute path is kept as it is."""
    if not doc or not doc.startswith("/"):
        return doc
    return work_relative(doc, work_dir)


def cli_relative(cmd):
    """The `--camcraft` value recorded without a private path: relative to
    the current directory when it is under it, the file's own name
    otherwise."""
    if not os.path.isabs(cmd):
        return cmd
    rel = os.path.relpath(cmd)
    if rel.startswith(os.pardir + os.sep) or rel == os.pardir:
        return os.path.basename(cmd)
    return rel


def run_project(cli, audit, project, projects_dir, work_dir, control):
    """One project through CamCraft and back through the audit server."""
    rel = os.path.relpath(project, projects_dir)
    stem = rel[: -len(".camproj")]
    nc_path = os.path.join(work_dir, stem + ".nc")
    saved = os.path.join(work_dir, stem + ".camproj")
    # CamCraft writes neither the program nor the saved project's parent
    # directories; the driver makes them.
    os.makedirs(os.path.dirname(nc_path) or ".", exist_ok=True)
    os.makedirs(os.path.dirname(saved) or ".", exist_ok=True)
    out = {"project": rel, "open": None, "generate": None, "post": None, "save": None,
           "audit_nc": None, "audit_project": None}
    # A project CamCraft cannot open stops here: every later call would act
    # on the project still open from the loop before, and record its results
    # under this project's name.
    err = tool_error(cli.tool("open_project", {"path": project, "read_only": True}))
    out["open"] = {"ok": err is None, "message": err}
    if err is not None:
        return out
    generated = cli.tool("generate", {})
    err = tool_error(generated)
    out["generate"] = {"ok": err is None, "message": err}
    if err is not None:
        return out
    posted = cli.tool("post", {"output": nc_path})
    err = tool_error(posted)
    # A refused post is a CamCraft verdict on the project, recorded as such;
    # the project itself is still saved and audited, without the program.
    out["post"] = {"ok": err is None, "message": err}
    saved_res = cli.tool("save_project", {"path": saved})
    err = tool_error(saved_res)
    out["save"] = {"ok": err is None, "message": err}
    if err is not None:
        return out
    if out["post"]["ok"]:
        nc = audit.tool("audit_nc", {"control": control, "path": nc_path})
        out["audit_nc"] = audit_result(nc, work_dir)
    args = {"path": saved}
    if out["post"]["ok"]:
        args["nc"] = nc_path
    audited = audit.tool("audit_project", args)
    out["audit_project"] = audit_result(audited, work_dir)
    return out


def audit_result(result, work_dir):
    """The audit tool's answer as a record: every finding it returned (the
    server caps an answer at 200; `count` is the total it reports)."""
    err = tool_error(result)
    if err is not None:
        return {"ok": False, "error": err, "count": 0, "findings": []}
    report = result.get("structuredContent") or {}
    findings = []
    for f in report.get("findings", []):
        why = f.get("why") or {}
        findings.append({
            "rule_id": f.get("rule_id"),
            "severity": f.get("severity"),
            "what": f.get("what"),
            "file": work_relative((f.get("location") or {}).get("file"), work_dir),
            "line": (f.get("location") or {}).get("line"),
            "source": source_relative((why.get("source") or {}).get("document"), work_dir),
        })
    count = len(findings)
    text = ""
    for c in result.get("content", []):
        if c.get("type") == "text":
            text = c.get("text", "")
            break
    match = re.match(r"(\d+) finding", text)
    if match:
        count = int(match.group(1))
    return {"ok": True, "count": count, "findings": findings}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--projects", required=True, help="directory of .camproj files")
    ap.add_argument("--out", required=True, help="results directory")
    ap.add_argument("--camcraft", default="camcraft-cli", help="the camcraft-cli binary")
    ap.add_argument("--audit", default=None, help="the camcraft-audit binary")
    ap.add_argument("--control", default="fanuc-0if-mc", help="the audit_nc control")
    ap.add_argument("--only", default=None, help="run only projects whose path contains this")
    ap.add_argument("--work", default=None, help="scratch directory for the generated files")
    ap.add_argument("--note", default=None, help="recorded with the results (which build ran)")
    args = ap.parse_args(argv)

    if not os.path.isdir(args.projects):
        ap.error(f"--projects {args.projects} is not a directory")
    audit_cmd = args.audit
    if audit_cmd is None:
        here = os.path.dirname(os.path.abspath(__file__))
        audit_cmd = os.path.join(here, "..", "..", "target", "release", "camcraft-audit")
    for label, cmd in (("camcraft-cli", args.camcraft), ("camcraft-audit", audit_cmd)):
        if not os.path.exists(cmd) and not any(os.path.exists(os.path.join(d, cmd))
                                               for d in os.get_exec_path()):
            ap.error(f"{label}: {cmd} not found")

    projects = []
    for root, _dirs, files in os.walk(args.projects):
        for name in sorted(files):
            if name.endswith(".camproj"):
                path = os.path.join(root, name)
                if args.only is None or args.only in path:
                    projects.append(path)
    projects.sort()
    if not projects:
        ap.error(f"no .camproj under {args.projects}")

    os.makedirs(args.out, exist_ok=True)
    work = args.work or tempfile.mkdtemp(prefix="camcraft-audit-run-")
    os.makedirs(work, exist_ok=True)

    cli = Mcp([args.camcraft, "mcp"])
    audit = Mcp([audit_cmd, "mcp", "--root", os.path.abspath(work)])
    try:
        version = subprocess.run(
            [args.camcraft, "version"], capture_output=True, text=True, timeout=30
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        version = ""
    try:
        results = []
        started = time.time()
        for project in projects:
            results.append(run_project(cli, audit, project, args.projects, work, args.control))
            print(f"{os.path.relpath(project, args.projects)}: done", flush=True)
    finally:
        cli.close()
        audit.close()

    record = {
        "driver": "pilot/camcraft-audit/run_pr_build.py",
        "camcraft_cli": cli_relative(args.camcraft),
        "camcraft_version": version,
        "note": args.note,
        "control": args.control,
        "projects": results,
        "seconds": round(time.time() - started, 1),
    }
    with open(os.path.join(args.out, "pr-build.json"), "w") as fh:
        json.dump(record, fh, indent=1)
        fh.write("\n")
    with open(os.path.join(args.out, "pr-build.txt"), "w") as fh:
        fh.write(summary(record))
    failed = [r for r in results if project_failed(r)]
    print(f"{len(results)} projects, {len(failed)} failed, results in {args.out}")
    return 1 if failed else 0


def project_failed(r):
    """True when the run itself failed for a project (not when CamCraft
    refused the post: that is a recorded verdict, not a driver failure)."""
    if not (r.get("open") and r["open"]["ok"]):
        return True
    if not (r["generate"] and r["generate"]["ok"]):
        return True
    if not (r["save"] and r["save"]["ok"]):
        return True
    if r["post"] and r["post"]["ok"] and not (r["audit_nc"] and r["audit_nc"]["ok"]):
        return True
    return not (r["audit_project"] and r["audit_project"]["ok"])


def summary(record):
    lines = ["camcraft-audit headless run (CamCraftLabs#19)", ""]
    if record.get("note"):
        lines += [f"Build: {record['note']}", ""]
    lines += [f"camcraft-cli: {record['camcraft_cli']}", f"control: {record['control']}", ""]
    for r in record["projects"]:
        opened = r.get("open")
        if not (opened and opened["ok"]):
            lines.append(f"== {r['project']} (open failed: "
                         f"{opened['message'] if opened else 'not opened'})")
            continue
        post = r["post"]
        post_txt = "posted" if post and post["ok"] else f"post refused: {post['message'] if post else 'not posted'}"
        lines.append(f"== {r['project']} ({post_txt})")
        for tool in ("audit_nc", "audit_project"):
            a = r[tool]
            if a is None:
                lines.append(f"  {tool}: not run")
                continue
            if not a["ok"]:
                lines.append(f"  {tool}: ERROR {a['error']}")
                continue
            found = a["findings"]
            more = (f" ({a['count'] - len(found)} more than this record holds)"
                    if a["count"] > len(found) else "")
            lines.append(f"  {tool}: {a['count']} finding(s){more}")
            for f in found:
                where = f["file"] or ""
                if f["line"] is not None:
                    where += f":{f['line']}"
                lines.append(f"    {f['rule_id']} [{f['severity']}] {f['what']}"
                             + (f" ({where})" if where else ""))
    lines.append("")
    return "\n".join(lines)


if __name__ == "__main__":
    sys.exit(main())
