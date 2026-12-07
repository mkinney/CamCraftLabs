#!/usr/bin/env python3
# Provenance: context-scout scorer of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Score scout answers against scout-key-<set>.json. Each item is worth 1: 0.5 for the right path, 0.5 for a line range
that overlaps the key and starts within 5 lines of the key start, or covers the key range with at most 15 extra lines
on each side (a doc comment included). A 'partial' path earns 0.25. Each set has 5 questions; the one two-part question
counts as the mean of its parts. Usage: python3 -I score_scout.py easy|hard. Writes scout-<set>/scores.json."""
import json, os, pathlib, re, sys

HERE = pathlib.Path(__file__).resolve().parent
BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
SET = sys.argv[1]
KEY = json.load(open(HERE / f"scout-key-{SET}.json"))
ITEMS = [k for k in KEY if not k.startswith("_")]
DIR = BENCH / f"scout-{SET}"


def parse(text):
    out = {}
    for line in text.splitlines():
        m = re.match(r"\W*(Q\d[ab]?)\W*[:\-]\s*`?([\w./\-]+):(\d+)(?:\s*[-–]\s*(\d+))?", line.strip())
        if m:
            q, p, a, b = m.groups()
            out.setdefault(q, (p.lstrip("./"), int(a), int(b or a)))
    return out


def item(k, got):
    if not got:
        return 0.0
    p, a, b = got
    if p == k["path"]:
        near = a <= k["end"] and b >= k["start"] and abs(a - k["start"]) <= 5
        cover = a <= k["start"] and b >= k["end"] and k["start"] - a <= 15 and b - k["end"] <= 15
        return 0.5 + (0.5 if near or cover else 0)
    return 0.25 if p in k.get("partial", []) else 0.0


res = {}
for d in sorted(x for x in DIR.iterdir() if x.is_dir() and (x / "answer.md").exists()):
    ans = parse((d / "answer.md").read_text())
    per = {q: item(KEY[q], ans.get(q)) for q in ITEMS}
    groups = {}
    for q, s in per.items():
        groups.setdefault(q[:2], []).append(s)
    total = sum(sum(v) / len(v) for v in groups.values())
    res[d.name] = {"score_of_5": round(total, 2), "items": per}
    print(f"{d.name:28s} {total:4.2f}/5")
(DIR / "scores.json").write_text(json.dumps(res, indent=1))
