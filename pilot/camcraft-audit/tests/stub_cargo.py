#!/usr/bin/env python3
"""A stub `cargo` for run_camcraft_client.py's tests (CamCraftLabs#19): it
takes `cargo run -q -p camcraft-app --example camcraft_audit_client
[--target-dir D] -- <prefs> <id> <calls>`, checks what the real client
would check (the example is staged, the prefs format, the entry's id and its
trustedHash against the program's SHA-256), and prints one client record.

STUB_CARGO_MODE: `ok` (default), `fail` (no record, exit 101), `unasked`
(a call runs without the person's yes), `cloud` (a cloud model's turn is
not refused)."""

import hashlib
import json
import os
import sys

MODE = os.environ.get("STUB_CARGO_MODE", "ok")


def record(prefs_path, server_id, calls_path):
    if not os.path.isfile(os.path.join("crates", "app", "examples", "camcraft_audit_client.rs")):
        return {"ok": False, "error": "the example is not staged"}
    with open(prefs_path, encoding="utf-8") as fh:
        prefs = json.load(fh)
    if prefs.get("format") != "camcraft-prefs/1":
        return {"ok": False, "error": "not a preferences file"}
    server = [s for s in prefs.get("externalMcpServers", []) if s.get("id") == server_id]
    if len(server) != 1:
        return {"ok": False, "error": f"CamCraft kept no external server '{server_id}'"}
    with open(server[0]["command"], "rb") as fh:
        if hashlib.sha256(fh.read()).hexdigest() != server[0].get("trustedHash"):
            return {"ok": False, "error": "its SHA-256 differs"}
    with open(calls_path, encoding="utf-8") as fh:
        calls = json.load(fh)
    answers = []
    for call in calls:
        path = call["arguments"]["path"]
        finding = {
            "rule_id": "FANUC-0IF-MC-01", "severity": "will_fail", "what": "no decimal point: X10",
            "location": {"file": path, "line": 7},
            "why": {"text": "t", "source": {"document": "Fanuc 0i-F operator manual", "page": 123}},
        }
        report = {"schema_version": 1, "findings": [finding] if call["tool"].endswith("audit_nc") else []}
        n = len(report["findings"])
        answers.append({
            "tool": call["tool"], "arguments": call["arguments"],
            "without_yes": None if MODE == "unasked" else f"{call['tool']} runs only after the person says yes",
            "result": {"content": [{"type": "text", "text": f"{n} finding(s) in {path}"}],
                       "structuredContent": report},
        })
    tools = [{"full_name": f"{server_id}__{t}", "remote_name": t, "read_only": True,
              "asks_first": True, "description": "d"}
             for t in ("audit_nc", "audit_project", "audit_toolpath")]
    return {
        "ok": True, "protocol": "2025-06-18", "prefs_notes": [],
        "cloud_turn_refused": None if MODE == "cloud" else "this server's data may not go to a cloud model",
        "tools": tools, "refused_tools": [],
        "providers": [{"provider": "anthropic",
                       "external_tools_carried": [t["full_name"] for t in tools]}],
        "calls": answers,
    }


def main():
    argv = sys.argv[1:]
    if MODE == "fail":
        print("error[E0433]: failed to resolve", file=sys.stderr)
        return 101
    rest = argv[argv.index("--") + 1:]
    out = record(*rest)
    print(json.dumps(out))
    return 0 if out["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
