#!/usr/bin/env python3
# Provenance: picks the scored review answer per model and PR for the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Pick the scored answer per model and PR: the first try; the <label>-retry answer where the first try is empty;
an explicit override (OVERRIDES env, JSON {"label|pr": "source-label"}) where a CLI could not take the prompt.
Writes $BENCH_DIR/review/final/<label>/<pr>.md and final/meta.json (time, tokens and cost of every call made)."""
import json, os, pathlib, shutil

R = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out")) / "review"
F = R / "final"; shutil.rmtree(F, ignore_errors=True); F.mkdir(parents=True)
OVR = {tuple(k.split("|")): v for k, v in json.loads(os.environ.get("OVERRIDES", "{}")).items()}
BASE = sorted(p.name for p in R.iterdir() if p.is_dir() and p.name not in ("final", "judge")
              and not p.name.endswith(("-retry", "-api")))
PRS = sorted({p.stem for lab in BASE for p in (R / lab).glob("*.json")})
meta = {}
for lab in BASE:
    (F / lab).mkdir()
    for pr in PRS:
        calls = []
        for src in (lab, lab + "-retry", OVR.get((lab, pr))):
            if src and (R / src / f"{pr}.json").exists():
                j = json.load(open(R / src / f"{pr}.json")); j["src"] = src
                j["answered"] = bool((R / src / f"{pr}.md").read_text().strip())
                calls.append(j)
        pick = next((c for c in calls if c["src"] == OVR.get((lab, pr))), None) if (lab, pr) in OVR else None
        if pick is None:
            pick = next((c for c in calls if c["answered"]), calls[0] if calls else None)
        text = (R / pick["src"] / f"{pr}.md").read_text() if pick else ""
        (F / lab / f"{pr}.md").write_text(text)
        meta.setdefault(lab, {})[pr] = {
            "scored_src": pick["src"] if pick else None, "answered": bool(text.strip()),
            "calls": [{k: c.get(k) for k in ("src", "seconds", "prompt_tokens", "completion_tokens", "cost_usd",
                                              "finish", "reasoning_tokens", "error", "answered")} for c in calls]}
(F / "meta.json").write_text(json.dumps(meta, indent=1))
for lab, d in meta.items():
    print(f"{lab:28s} answered {sum(v['answered'] for v in d.values())}/{len(d)}")
