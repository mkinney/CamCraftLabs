"""Temporary headless probe of SolidCraft for CamCraftLabs#797, #798 and #799 (removed again in
the same PR; its log is the evidence in the PR body).

    python3 -I host_probe.py --package DIR --solidcraft PROGRAM --scratch DIR

Each probe drives one `solidcraft-cli mcp --headless --structured` session (JSON-RPC over stdio,
tool `call_command`), so a call that fails does not end the session and the design can be read
after it, which a `run` script cannot do (it stops at its first failing step):
  a) a call that never returns: Scan on a box with a long name whose 999 numbered names are taken;
  b) a failed Apply: one `parameters.add` works, the next is refused (a namespace root's name);
     then the parameters, the revision and the undo history are read;
  c) names: what `e`, `true`, `Pi`, ... mean in an expression, and whether `parameters.add` takes
     them as a name;
  d) `scan`, `tick` and `rename` declared `"effect": "read"`.
Commands run as argument lists, never through a shell. Original code.
"""
import json
import os
import shutil
import subprocess
import sys
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import sequence_check as sq  # noqa: E402

LONG = "PlateWithAVeryLongNameThatTheUserTypedForDocumentationPurposesOnly"
NAMES = ["e", "E", "e1", "E3x", "ex", "e_x", "true", "false", "Pi", "PI", "pi", "inf", "Inf", "nan",
         "NaN", "tau", "t", "degree", "none", "unitless"]


class Session:
    """One headless MCP session of SolidCraft on `design`."""

    def __init__(self, sc, design, scratch, tag, limit_s=900):
        d = os.path.join(scratch, tag)
        os.makedirs(os.path.join(d, "settings"), exist_ok=True)
        env = dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=os.path.join(d, "settings"))
        self.err = open(os.path.join(d, "stderr.txt"), "w", encoding="utf-8")
        cmd = sc + ["mcp", "--headless", "--structured", "--allow-any-path"] + (["--in", design] if design else [])
        self.p = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=self.err, text=True, env=env)
        self.timer = threading.Timer(limit_s, self.p.kill)
        self.timer.start()
        self.n = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "probe", "version": "0"}})
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        self.p.stdin.flush()

    def rpc(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        while True:
            line = self.p.stdout.readline()
            if not line:
                return {"error": f"the session ended (exit {self.p.poll()})"}
            try:
                msg = json.loads(line)
            except ValueError:
                continue
            if msg.get("id") == self.n:
                return msg

    def call(self, cid, params=None):
        """(ok, result or error text) of command `cid`."""
        r = self.rpc("tools/call", {"name": "call_command", "arguments": {"id": cid, "params": params or {}}})
        if "error" in r:
            return False, r["error"]
        res = r.get("result", {})
        text = " ".join(c.get("text", "") for c in res.get("content", []))
        data = (res.get("structuredContent") or {}).get("result")
        return not res.get("isError"), data if data is not None else text

    def close(self):
        self.timer.cancel()
        try:
            self.p.stdin.close()
            self.p.wait(timeout=30)
        except (OSError, subprocess.TimeoutExpired):
            self.p.kill()
        self.err.close()


def show(label, got):
    print(f"  {label}: {json.dumps(got)[:1500]}")


def user_names(s):
    ok, got = s.call("parameters.list", {"filter": "user"})
    return sorted(r.get("name") for r in got.get("parameters", [])) if ok and isinstance(got, dict) else got


def run(s, installed, approval, entry, params):
    return s.call("plugin.run", {"path": installed, "approval": approval, "entry": entry, "params": params})


def probe_a(sc, installed, approval, scratch):
    print("a) a plugin call that never returns (#797's search, before its fix)")
    s = Session(sc, None, scratch, "a")
    show("solid.box", s.call("solid.box", {"length": 20, "width": 30, "height": 40, "corner": [0, 0, 0]}))
    show("timeline.rename", s.call("timeline.rename", {"feature": "Box1", "name": LONG}))
    ok, got = run(s, installed, approval, "scan", {})
    show("scan of the box alone (usage: the limits of an entry)", got.get("usage") if ok else got)
    groups = (got.get("result") or {}).get("groups", []) if ok else []
    show("groups", [(g["name"], g["members"][0]["field"]) for g in groups])
    base = next((g["name"] for g in groups if g["members"][0]["field"] == "Length"), None)
    print(f"  the length group's name: {base!r} ({len(base or '')} bytes)")
    if base is None:
        s.close()
        return
    added = sum(s.call("parameters.add", {"name": n, "expression": "1", "unit": ""})[0]
                for n in [base] + [f"{base}_{k}" for k in range(2, 1000)])
    print(f"  user parameters added: {added} (the name and _2 .. _999)")
    _, rev = s.call("document.revision")
    t = time.monotonic()
    ok, got = run(s, installed, approval, "scan", {})
    print(f"  Scan returned after {time.monotonic() - t:.2f} s, ok={ok}")
    show("its reply", got if not ok else {"groups": len((got.get("result") or {}).get("groups", [])),
                                          "usage": got.get("usage")})
    show("revision unchanged", s.call("document.revision")[1] == rev)
    show("plugin.last_failure", s.call("plugin.last_failure"))
    s.close()


def probe_b(sc, installed, approval, design, scratch):
    print("b) a failed Apply: rolled back whole, no undo step left?")
    s = Session(sc, design, scratch, "b")
    show("parameters.group.create shop (a namespace)", s.call("parameters.group.create", {"name": "shop", "namespace": True}))
    show("parameters.add keep_me", s.call("parameters.add", {"name": "keep_me", "expression": "1", "unit": ""}))
    ok, scan = run(s, installed, approval, "scan", {})
    show("scan ok", ok)
    _, before = s.call("parameters.list", {})
    _, rev = s.call("document.revision")
    ok, got = run(s, installed, approval, "apply", {"groups": ["m6_clearance", "fillet_radius"],
                                                     "names": {"fillet_radius": "shop"}})
    show("apply (first add m6_clearance works, then `shop` is refused)", {"ok": ok, "reply": got})
    show("user parameters after", user_names(s))
    _, after = s.call("parameters.list", {})
    show("every parameter's name and expression unchanged", before == after)
    show("revision unchanged", s.call("document.revision")[1] == rev)
    show("plugin.last_failure", s.call("plugin.last_failure"))
    ok, got = run(s, installed, approval, "tick", {"panel": "make-parametric", "event": "select",
                                                   "path": "/groups", "row": "g1", "value": None})
    show("tick after the failure (the kept record is the scan's, not a half Apply's)", got)
    for k in range(1, 5):
        show(f"edit.undo {k}", s.call("edit.undo"))
        show(f"  user parameters", user_names(s))
    s.close()


def probe_c(sc, scratch, design):
    print("c) names: built-in meaning in an expression, and taken by parameters.add?")
    for k, n in enumerate(NAMES):
        s = Session(sc, design, scratch, f"c{k}")
        meaning = s.call("parameters.add", {"name": "probe_value", "expression": n, "unit": ""})
        as_name = s.call("parameters.add", {"name": n, "expression": "5", "unit": ""})
        uses = [s.call("parameters.add", {"name": f"probe_{j}", "expression": x, "unit": ""})[0]
                for j, x in enumerate([f"2 {n}", f"2{n}", f"2{n}+1", f"2{n}-3"])]
        _, rows = s.call("parameters.list", {"filter": "user"})
        vals = {r["name"]: [r.get("expression"), r.get("value"), r.get("error")]
                for r in (rows.get("parameters", []) if isinstance(rows, dict) else [])}
        show(f"{n!r}", {"alone": meaning, "as a name": as_name, "uses ok": uses, "rows": vals})
        s.close()


def probe_d(sc, installed, approval, package, scratch, design):
    print("d) scan, tick and rename declared read-only, after a real scan")
    copy = os.path.join(scratch, "read-package")
    shutil.copytree(package, copy, dirs_exist_ok=True)
    path = os.path.join(copy, "plugin.json")
    with open(path, encoding="utf-8") as f:
        m = json.load(f)
    for e in m["runtime"]["entries"]:
        if e["name"] in ("scan", "tick", "rename"):
            e["effect"] = "read"
    with open(path, "w", encoding="utf-8") as f:
        json.dump(m, f)
    z = sq.make_zip(copy, os.path.join(scratch, "read-dist"))
    s = Session(sc, design, scratch, "d")
    ok, _ = run(s, installed, approval, "scan", {})
    show("scan, declared edit (keeps the panel's record)", ok)
    _, review = s.call("plugin.install", {"path": z, "dry_run": True})
    show("reinstall the same plugin with scan, tick and rename read", s.call("plugin.install", {
        "path": z, "approval": review["approval"], "archive": review["archive"], "approve": {"command_groups": []}}))
    approval = review["approval"]
    for entry, params in [("tick", {"panel": "make-parametric", "event": "select", "path": "/groups",
                                    "row": "g1", "value": None}),
                          ("rename", {"panel": "make-parametric", "event": "edit", "path": "/groups", "row": "g1",
                                      "value": None}),
                          ("rename", {"group": "g1", "name": "renamed_one"}),
                          ("scan", {})]:
        ok, got = run(s, installed, approval, entry, params)
        show(f"{entry} as read {json.dumps(params)[:60]}", {"ok": ok, "reply": got})
    s.close()


def main(argv):
    f = sq.plugin_ci.flags(argv[1:], ["--package", "--solidcraft", "--scratch"])
    scratch = os.path.abspath(f["--scratch"])
    package = os.path.abspath(f["--package"])
    design = os.path.join(package, "tests", "plate.sc")
    print(subprocess.run([f["--solidcraft"], "--version"], capture_output=True, text=True).stdout.strip())
    z = sq.make_zip(package, os.path.join(scratch, "dist"))
    sc, installed, approval, fails = sq.install(z, f["--solidcraft"], os.path.join(scratch, "install"))
    if fails:
        print(fails)
        return 1
    for probe in (lambda: probe_c(sc, scratch, design),
                  lambda: probe_b(sc, installed, approval, design, scratch),
                  lambda: probe_a(sc, installed, approval, scratch),
                  # Last: it installs a copy with read entries over the plugin.
                  lambda: probe_d(sc, installed, approval, package, scratch, design)):
        try:
            probe()
        except Exception as e:  # a probe reports; it does not stop the others
            print(f"  probe failed: {type(e).__name__}: {e}")
        sys.stdout.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
