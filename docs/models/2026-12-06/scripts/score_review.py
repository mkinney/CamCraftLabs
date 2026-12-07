#!/usr/bin/env python3
# Provenance: review-test scorer of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Aggregate the blind judgings (review/judge/<pr>.json + map.json) into per-model review scores.
Denominators: 6 BLOCKER, 6 SHOULD-FIX, 20 NIT (the swarm-308 merge-conflict BLOCKER is not scored: no diff shows it).
A key item counts as found at any severity; 'B@B' counts BLOCKERs that the model also tagged BLOCKER.
reviewer score (0-100) = 70 * important recall (/12) + 15 * precision + 15 * evidence score / 100 (score_roles.py).
A model whose scored call raised an error on any PR gets `errored_prs` and is n/t (make_matrix.py), not 0 recall.
Writes review/scores.json."""
import json, os, pathlib, statistics

R = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out")) / "review"
mp = json.load(open(R / "judge/map.json")); meta = json.load(open(R / "final/meta.json"))
CLEAN = ("camcraft-5257", "camcraft-5259", "swarm-340")
out = {}
for pr, letters in mp.items():
    j = json.load(open(R / f"judge/{pr}.json"))
    for letter, lab in letters.items():
        m = j["models"][letter]
        s = out.setdefault(lab, {"B": 0, "S": 0, "N": 0, "B@B": 0, "answered": 0, "verdict_ok": 0, "findings": 0,
                                 "match_f": 0, "valid": 0, "trivial": 0, "fa": 0, "fa_clean": 0})
        s["answered"] += bool(m.get("answered")); s["verdict_ok"] += bool(m.get("verdict_correct"))
        for x in m.get("matched", []):
            if pr == "swarm-308" and x["id"] == "B1":
                continue
            s[x["id"][0]] += 1
            if x["id"][0] == "B" and x.get("sev_given") == "BLOCKER":
                s["B@B"] += 1
        for f in m.get("findings", []):
            s["findings"] += 1; c = f.get("class", "")
            if c.startswith("MATCH"): s["match_f"] += 1
            elif c == "VALID-EXTRA": s["valid"] += 1
            elif c == "TRIVIAL": s["trivial"] += 1
            elif c == "FALSE-ALARM":
                s["fa"] += 1; s["fa_clean"] += pr in CLEAN
for lab, s in out.items():
    calls = [c for v in meta[lab].values() for c in v["calls"]]
    scored = [next(c for c in v["calls"] if c["src"] == v["scored_src"]) for v in meta[lab].values() if v["scored_src"]]
    # a scored call that raised (HTTP error, timeout) is the harness's failure, not an empty answer: the model is n/t
    s["errored_prs"] = sorted(pr for pr, v in meta[lab].items() for c in v["calls"]
                              if c["src"] == v["scored_src"] and c.get("error"))
    s["recall_important"] = s["B"] + s["S"]; s["recall_all"] = s["B"] + s["S"] + s["N"]
    s["precision"] = round((s["match_f"] + s["valid"]) / s["findings"], 2) if s["findings"] else 0.0
    s["median_s"] = round(statistics.median(c["seconds"] for c in scored), 1) if scored else None
    s["cost_usd_total"] = round(sum(c.get("cost_usd") or 0 for c in calls), 3)
    s["cost_usd_per_pr"] = round(s["cost_usd_total"] / len(meta[lab]), 3)
(R / "scores.json").write_text(json.dumps(out, indent=1))
for lab, s in sorted(out.items(), key=lambda kv: -kv[1]["recall_important"]):
    print(f"{lab:28s} imp {s['recall_important']:2d}/12 all {s['recall_all']:2d}/32 prec {s['precision']} "
          f"FA {s['fa']} verdict {s['verdict_ok']}/10 median {s['median_s']}s ${s['cost_usd_per_pr']}/PR"
          + (f" n/t (errored: {', '.join(s['errored_prs'])})" if s["errored_prs"] else ""))
