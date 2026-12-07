#!/usr/bin/env python3
# Provenance: builds the model x role matrix of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Combine review/scores.json, roles/scores.json, agent/summary.json and scout-*/scores.json into matrix.csv
(same columns as results.csv: model, role, score_0_100, cost_usd_per_task, seconds_per_task, note).

reviewer          = 70 * important recall/12 + 15 * precision + 15 * reviewer_evidence/100 (rounded)
worker            = mean of worker_low (mean of the 3 low tasks), worker_medium, worker_high; '*' note if one is missing
scout             = 100 * mean over the two sets of score_of_5 / 5; cost and time are per question (set / 5)
others            = the role's rubric score from score_roles.py
A reviewer whose evidence cell is n/t, or whose scored review call errored (`errored_prs`), is n/t.
A run that a harness failure stopped (credit, HTTP 4xx before the first answer) is left out by hand: NOT_TESTED env,
JSON list of "label|task" strings."""
import csv, json, os, pathlib, statistics

HERE = pathlib.Path(__file__).resolve().parent
BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
TASKS = json.load(open(HERE / "tasks.json"))
NT = set(json.loads(os.environ.get("NOT_TESTED", "[]")))


def load(p):
    p = BENCH / p
    return json.load(open(p)) if p.exists() else {}


REV, ROLES, AG = load("review/scores.json"), load("roles/scores.json"), load("agent/summary.json")
SC = {s: load(f"scout-{s}/scores.json") for s in ("easy", "hard")}
labels = sorted(set(REV) | set(ROLES) | set(AG))
rows = []
for lab in labels:
    r = ROLES.get(lab, {})
    cell = lambda role: (r.get(role, {}).get("score"), r.get(role, {}).get("cost_usd"), r.get(role, {}).get("seconds"))
    out = {role: cell(role) for role in ("coordinator", "merger", "gate", "second", "relay", "kg")}
    ev = cell("reviewer"); out["reviewer_evidence"] = ev
    rv = REV.get(lab)
    out["reviewer"] = (round(70 * rv["recall_important"] / 12 + 15 * rv["precision"] + 15 * ev[0] / 100),
                       rv["cost_usd_per_pr"], rv["median_s"]) if rv and ev[0] is not None and not rv.get("errored_prs") else (None, None, None)
    for eff in ("low", "medium", "high"):
        runs = [v for t, v in AG.get(lab, {}).items() if TASKS[t]["effort"] == eff and f"{lab}|{t}" not in NT]
        out[f"worker_{eff}"] = ((round(statistics.mean(x["score"] for x in runs)),
                                 round(statistics.mean(x.get("cost_usd", 0) for x in runs), 4),
                                 round(statistics.mean(x["seconds"] for x in runs))) if runs else (None, None, None))
    w = [out[f"worker_{e}"][0] for e in ("low", "medium", "high") if out[f"worker_{e}"][0] is not None]
    out["worker"] = (round(statistics.mean(w)) if w else None, None, None)
    sc = [SC[s][lab]["score_of_5"] for s in SC if lab in SC[s]]
    out["scout"] = (round(100 * statistics.mean(sc) / 5) if sc else None, None, None)
    for role, (s, c, t) in out.items():
        note = "mean of the efforts that ran" if role == "worker" and 0 < len(w) < 3 else ("not tested" if s is None else "")
        rows.append([lab, role, "" if s is None else s, "" if c is None else c, "" if t is None else t, note])
with open(BENCH / "matrix.csv", "w", newline="") as f:
    wr = csv.writer(f, lineterminator="\n")
    wr.writerow(["model", "role", "score_0_100", "cost_usd_per_task", "seconds_per_task", "note"])
    wr.writerows(rows)
print(len(rows), "rows ->", BENCH / "matrix.csv")
