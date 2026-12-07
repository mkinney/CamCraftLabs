#!/usr/bin/env python3
# Provenance: worker-test scorer of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Summarize worker runs ($BENCH_DIR/agent/<label>/<task>/): pass with the PR's own tests, scope, time, cost.
Score per run: 100 = pass and in scope, 70 = pass but a file outside the task's scope changed, 0 = fail.
Scope: a changed path must start with an entry of the task's "scope" or "test_dirs" (docs/decisions/ and CHANGELOG.md
are always allowed). Cost: codex runs = token usage x the model's OpenRouter prices (uncached input, cached input,
output; prices from $OR_MODELS, a saved copy of https://openrouter.ai/api/v1/models); claude runs = total_cost_usd
(list-price equivalent); vendor CLIs on a subscription and local servers = 0. Writes agent/summary.json."""
import collections, json, os, pathlib, re

HERE = pathlib.Path(__file__).resolve().parent
BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
TASKS = json.load(open(HERE / "tasks.json"))
PRICES = {}
if os.environ.get("OR_MODELS"):
    PRICES = {m["id"]: m["pricing"] for m in json.load(open(os.environ["OR_MODELS"]))["data"]}
res = collections.defaultdict(dict)
for run in sorted(BENCH.glob("agent/*/*/run.txt")):
    t = run.parent.name; label = run.parent.parent.name; tk = TASKS[t]; txt = run.read_text()
    m = re.search(r"model=(\S+) task=\S+ rc=(\d+) seconds=(\d+)", txt)
    model, sec = m.group(1), int(m.group(3))
    st = (run.parent / "status.txt").read_text().split("\n") if (run.parent / "status.txt").exists() else []
    files = [x[3:].strip() for x in st if x.strip()]
    allowed = tuple(tk["scope"]) + tuple(tk["test_dirs"]) + ("docs/decisions/", "CHANGELOG.md")
    extra = [f for f in files if not f.startswith(allowed)]
    passed = "RESULT PASS" in txt; in_scope = not extra and bool(files)
    r = {"model": model, "pass": passed, "seconds": sec, "files": files, "out_of_scope": extra, "in_scope": in_scope,
         "effort": tk["effort"], "score": (100 if in_scope else 70) if passed else 0}
    ev = run.parent / "events.jsonl"
    if ev.exists() and model in PRICES:
        u = None
        for line in ev.open():
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("type") == "turn.completed":
                u = e.get("usage")
        if u:
            p = PRICES[model]; f = lambda k: float(p.get(k) or 0)
            c, i, o = u.get("cached_input_tokens", 0), u.get("input_tokens", 0), u.get("output_tokens", 0)
            r["cost_usd"] = round((i - c) * f("prompt") + c * (f("input_cache_read") or f("prompt")) + o * f("completion"), 4)
    rj = run.parent / "result.json"
    if rj.exists():
        try:
            d = json.loads(rj.read_text())
            if d.get("total_cost_usd") is not None:
                r["cost_usd"] = round(d["total_cost_usd"], 4)
        except ValueError:
            pass
    res[label][t] = r
(BENCH / "agent/summary.json").write_text(json.dumps(res, indent=1))
for label, ts in sorted(res.items()):
    print(f"{label:28s} | " + " | ".join(f"{t} {r['score']} {r['seconds']}s ${r.get('cost_usd', 0)}" for t, r in sorted(ts.items())))
