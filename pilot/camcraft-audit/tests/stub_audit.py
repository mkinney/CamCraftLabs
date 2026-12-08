#!/usr/bin/env python3
"""A stub `camcraft-audit mcp` for the driver's unit tests: canned findings,
every call appended to `STUB_LOG`. `STUB_AUDIT_MODE=error` makes both tools
fail, so the driver's failure path is exercised."""

import json
import os
import sys

LOG = os.environ.get("STUB_LOG")


def log(entry):
    if LOG:
        with open(LOG, "a") as fh:
            fh.write(json.dumps(entry) + "\n")


FINDINGS = {
    "audit_nc": {"rule_id": "STUB-NC-01", "severity": "costly",
                 "what": "stub nc finding"},
    "audit_project": {"rule_id": "STUB-PRJ-01", "severity": "will_fail",
                      "what": "stub project finding"},
}


def main():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            req = json.loads(line)
        except ValueError:
            continue
        if "id" not in req:
            continue
        if req.get("method") == "initialize":
            result = {"protocolVersion": "2025-06-18",
                      "capabilities": {"tools": {"listChanged": False}}}
        elif req.get("method") == "tools/call":
            params = req.get("params", {})
            name = params.get("name")
            arguments = params.get("arguments", {})
            log({"tool": name, "arguments": arguments})
            if os.environ.get("STUB_AUDIT_MODE") == "error":
                result = {"content": [{"type": "text", "text": "stub failure"}],
                          "isError": True}
            else:
                f = dict(FINDINGS.get(name, {}))
                f["location"] = {"file": arguments.get("path", ""), "line": 3}
                # A posted finding's source names the program the project
                # posted (as the real server does); the driver must record
                # it relative to the work directory, never absolute.
                if name == "audit_project" and arguments.get("nc"):
                    doc = "%s (the program the project posted)" % arguments["nc"]
                else:
                    doc = "stub (the project's own data)"
                f["why"] = {"source": {"document": doc}}
                result = {"content": [{"type": "text", "text": "1 finding(s)"}],
                          "structuredContent": {"schema_version": 1, "findings": [f]},
                          "isError": False}
        else:
            result = {}
        sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": result}) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
