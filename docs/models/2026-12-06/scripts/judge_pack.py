#!/usr/bin/env python3
# Provenance: blind judging packets for the review test of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Build one blind judging packet per PR: the classes, the answer key of that PR (from review-key.md) and every model's
answer under a random letter. The letter -> label map goes to review/judge/map.json, which the judges never see.

Usage: python3 -I judge_pack.py <review-key.md>
A judge (a model with no tools, or a person) reads one packet and writes review/judge/<pr>.json in the form
described in method.md ("Review judging")."""
import json, os, pathlib, random, re, sys

BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
KEY = pathlib.Path(sys.argv[1]).read_text()
sections = {m.group(1): m.group(0) for m in re.finditer(r"^## (\S+)\n.*?(?=^## |\Z)", KEY, re.S | re.M)}
classes = KEY.split("\n## ")[0]
labels = sorted(p.name for p in (BENCH / "review/final").iterdir() if p.is_dir())
out = BENCH / "review/judge"; out.mkdir(parents=True, exist_ok=True)
rng = random.Random(20261206)
letters = [chr(ord("A") + i) for i in range(len(labels))]
mp = {}
for pr, sec in sections.items():
    order = labels[:]; rng.shuffle(order)
    mp[pr] = dict(zip(letters, order))
    parts = [f"# Judging packet: {pr}\n", "## Classes and conventions\n" + classes, "## Answer key\n" + sec]
    for letter, lab in mp[pr].items():
        f = BENCH / "review/final" / lab / f"{pr}.md"
        txt = f.read_text().strip() if f.exists() else ""
        parts.append(f"## Model {letter} answer\n" + (txt or "(EMPTY: no answer)"))
    (out / f"{pr}.packet.md").write_text("\n\n".join(parts))
(out / "map.json").write_text(json.dumps(mp, indent=1))
print(len(labels), "models,", len(sections), "packets")
