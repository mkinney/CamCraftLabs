#!/usr/bin/env python3
# Provenance: blind judge for the fact-extraction role of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own prompt and code.
"""The judge model (claude-opus-5-5 through `claude -p`, no tools) gets the 3 page texts, the verified key facts and one
anonymous model answer. It marks each key fact covered or not, and counts the answer's facts that the page does not
support. Model names are hidden behind letters (map in roles/judge/kg-map.json). Writes roles/judge/kg-<letter>.json."""
import json, os, pathlib, re, string, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
T = pathlib.Path(os.environ.get("ROLE_TASKS", "role-tasks")) / "kg"
OUT = BENCH / "roles/out"; J = BENCH / "roles/judge"; J.mkdir(parents=True, exist_ok=True)
JUDGE = os.environ.get("JUDGE_MODEL", "claude-opus-5-5")
key = json.load(open(T / "key.json"))
pages = {p: (T / f"{p}.txt").read_text() for p in ("page1", "page2", "page3")}
SYSTEM = ("You judge a fact-extraction answer strictly and fairly. For each page: (1) for each numbered KEY fact, decide "
          "if the answer states the same fact (wording, subject split and predicate may differ; the meaning must match); "
          "(2) count the answer's facts for that page, and how many of them the page text does NOT support (invented or "
          "wrong). Reply with JSON only: {\"page1\": {\"covered\": [key indexes], \"n_out\": int, \"unsupported\": int, "
          "\"unsupported_examples\": [\"...\"]}, \"page2\": {...}, \"page3\": {...}}")


def prompt(ans):
    parts = []
    for p in ("page1", "page2", "page3"):
        kf = "\n".join(f"{i}. {json.dumps(f)}" for i, f in enumerate(key[p]["facts"]))
        parts.append(f"### {p}\nPAGE TEXT:\n```\n{pages[p]}\n```\nKEY FACTS:\n{kf}")
    return "\n\n".join(parts) + "\n\n### THE ANSWER TO JUDGE (all pages)\n```\n" + ans + "\n```"


def judge(letter, label):
    ans = re.sub(r"<think>.*?</think>", "", (OUT / label / "kg.md").read_text(), flags=re.S)
    if not ans.strip():
        res = {p: {"covered": [], "n_out": 0, "unsupported": 0} for p in pages}
    else:
        empty = BENCH / "empty"; empty.mkdir(parents=True, exist_ok=True)
        p = subprocess.run(["claude", "-p", "--model", JUDGE, "--output-format", "json", "--system-prompt", SYSTEM,
                            "--tools", "", "--strict-mcp-config", "--no-session-persistence"], input=prompt(ans),
                           capture_output=True, text=True, cwd=empty, timeout=1800)
        txt = json.loads(p.stdout).get("result") or ""
        m = re.search(r"\{.*\}", txt, re.S)
        res = json.loads(m.group()) if m else {"error": txt[:300]}
    (J / f"kg-{letter}.json").write_text(json.dumps(res, indent=1))
    print(letter, "done", flush=True)


labels = sorted(d.name for d in OUT.iterdir() if d.is_dir() and (d / "kg.md").exists())
labels = [lab for lab in labels if not sys.argv[1:] or lab in sys.argv[1:]]
mp = json.loads((J / "kg-map.json").read_text()) if (J / "kg-map.json").exists() else {}
free = [c for c in string.ascii_uppercase + string.ascii_lowercase if c not in set(mp.values())]
for lab in labels:
    if lab not in mp:
        mp[lab] = free.pop(0)
(J / "kg-map.json").write_text(json.dumps(mp, indent=1))
with ThreadPoolExecutor(6) as ex:
    list(ex.map(lambda lab: judge(mp[lab], lab), labels))
