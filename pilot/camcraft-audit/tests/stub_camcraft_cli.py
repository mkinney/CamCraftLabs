#!/usr/bin/env python3
"""A stub `camcraft-cli mcp` for the driver's unit tests: the same JSON-RPC
stdio protocol, canned answers. `STUB_POST_MODE=refuse` makes `post` fail
like a refused post; `STUB_OPEN_REFUSE=<text>` makes `open_project` fail
for a path that contains the text; every call is appended to `STUB_LOG` as one JSON line."""

import json
import os
import sys

LOG = os.environ.get("STUB_LOG")


def log(entry):
    if LOG:
        with open(LOG, "a") as fh:
            fh.write(json.dumps(entry) + "\n")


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
        method = req.get("method", "")
        if method == "initialize":
            result = {"protocolVersion": "2025-06-18",
                      "capabilities": {"tools": {"listChanged": False}}}
        elif method == "tools/call":
            params = req.get("params", {})
            name = params.get("name")
            arguments = params.get("arguments", {})
            log({"tool": name, "arguments": arguments})
            refuse_open = os.environ.get("STUB_OPEN_REFUSE")
            if name == "open_project" and refuse_open and refuse_open in arguments.get("path", ""):
                result = {"content": [{"type": "text",
                                       "text": "open_project: stub cannot open"}],
                          "isError": True}
            elif name == "post" and os.environ.get("STUB_POST_MODE") == "refuse":
                result = {"content": [{"type": "text",
                                       "text": "post: post blocked - stub refusal"}],
                          "isError": True}
            elif name == "post":
                result = {"content": [{"type": "text", "text": "posted"}],
                          "structuredContent": {"files": [arguments.get("output", "")]},
                          "isError": False}
            elif name == "generate":
                result = {"content": [{"type": "text", "text": "{}"}],
                          "structuredContent": {"generated": ["Op1"]},
                          "isError": False}
            else:
                result = {"content": [{"type": "text", "text": "{}"}],
                          "structuredContent": {},
                          "isError": False}
        else:
            result = {}
        sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": result}) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
