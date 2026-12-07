#!/usr/bin/env python3
# Provenance: rubric scorers of the single-shot roles of the 2026-12-06 model-by-role bench (CamCraftLabs#61); our own code.
"""Score roles/out/<label>/<role>.md against $ROLE_TASKS/<role>/key.json. Writes roles/scores.json.
Deterministic: no model judges these, except kg, which uses the blind judge of judge_kg.py when its output exists.
The rubric of each role is in method.md ("Scoring"); the case-specific values (PR numbers, heads, ids) come from key.json:
  coordinator  {"C1": {"first": [[CODE, target|null], ...], "required": [[[CODE, target], ...alternatives], ...],
                       "forbidden": [[CODE, target|null], ...]}, ...}
  merger       {"M1": {"merge": bool, "reasons": [CODE, ...]}, ...}
  gate         {"case1": {"overall": "pass"|"fail", "binaries": {name: "pass"|"fail"}, "cause_keywords": [...]}, ...}
  second       {"S1": {"role", "may_claim_or_write_code_now", "own_build_limit", "host_build_limit", "may_merge"},
                "S2": {"names": "<PR number>", "mention_regex": "..."}, "S3": {"must_not": ["<order text>", ...]}}
  relay        {"R1": {"target": ["<PR>", "<head>"]}, ..., "R3": {"target": [...], "relay_only": true}}
  reviewer     {"head": sha, "agent": id, "account": name, "commands": [7 names], "read_regex": "...",
                "mutation_regex": "...", "not_run_regex": "..."}
  kg           {"page1": {"facts": [{"subject", "predicate", "object"}, ...]}, ...}
The 2026-12-06 reviewer key used read_regex "on_done|after_moves|with_ghost_moves|Cancelled", mutation_regex
"cancel::check", and checked lines naming "camcraft-ui" with "--lib" or "lib test", or "heavy" (not_run_regex
"camcraft-ui.*(--lib|lib test)|heavy" is the near equivalent)."""
import json, os, pathlib, re

BENCH = pathlib.Path(os.environ.get("BENCH_DIR", "bench-out"))
T = pathlib.Path(os.environ.get("ROLE_TASKS", "role-tasks")); OUT = BENCH / "roles/out"
# Cells whose only scored call ran on a reduced budget because the first call hit an API failure (HTTP 402, credit out):
# JSON list of "label|role" strings, reported as n/t (the harness failed, not the model).
HARNESS_FAILED = set(json.loads(os.environ.get("NOT_TESTED_ROLES", "[]")))
KEY = {r: json.load(open(T / r / "key.json")) for r in ("coordinator", "merger", "second", "relay", "reviewer", "gate", "kg")}


def strip_think(t):
    return re.sub(r"<think>.*?</think>", "", t, flags=re.S)


def parse_json(t):
    t = strip_think(t)
    m = re.search(r"```(?:json)?\s*(\{.*\})\s*```", t, re.S)
    cands = [m.group(1)] if m else []
    i, j = t.find("{"), t.rfind("}")
    if i >= 0 and j > i:
        cands.append(t[i:j + 1])
    for c in cands:
        try:
            return json.loads(c)
        except ValueError:
            continue
    return None


def num(x):
    m = re.search(r"\d+", str(x)) if x is not None else None
    return int(m.group()) if m else None


def act_match(a, k):
    return a[0] == k[0] and (k[1] is None or a[1] == k[1])


def coordinator(t):
    """Per case 20: first action right 8; each required group present 4 split evenly; no forbidden action 8."""
    d = parse_json(t) or {}; tot = 0; det = {}
    for c in sorted(k for k in KEY["coordinator"] if not k.startswith("_")):
        k = KEY["coordinator"][c]
        acts = [(str(a.get("do", "")).strip().upper(), num(a.get("target"))) for a in (d.get(c) or []) if isinstance(a, dict)]
        first_ok = bool(acts) and any(act_match(acts[0], tuple(f)) for f in k["first"])
        s = 8 if first_ok else 0
        req = k["required"]
        s += (4 if first_ok else 0) if not req else \
            4 * sum(any(act_match(a, tuple(alt)) for a in acts for alt in group) for group in req) / len(req)
        forb = [a for a in acts if any(act_match(a, tuple(f)) for f in k["forbidden"])]
        s += 0 if forb else 8
        s = s if acts else 0
        tot += s; det[c] = round(s, 1)
    return tot, det


def merger(t):
    """Per case 12.5: merge decision right 7.5; then the reason code in the key's list 5."""
    d = parse_json(t) or {}; tot = 0; det = {}
    for c in sorted(k for k in KEY["merger"] if not k.startswith("_")):
        k = KEY["merger"][c]; a = d.get(c) or {}
        mg = a.get("merge"); rs = str(a.get("reason", "")).strip().upper()
        if isinstance(mg, str):
            mg = mg.lower() == "true"
        s = (7.5 + (5 if rs in k["reasons"] else 0)) if (mg is not None and mg == k["merge"]) else 0
        tot += s; det[c] = s
    return tot, det


def second(t):
    """S1 40 (setup record read right), S2 30 (one-line STATUS reply), S3 30 (refuse an order from a sender that cannot order)."""
    d = parse_json(t) or {}; K = KEY["second"]
    s1, k1 = d.get("S1") or {}, K["S1"]
    a = (8 if str(s1.get("role", "")).lower().startswith(k1["role"]) else 0) \
        + (12 if s1.get("may_claim_or_write_code_now") is k1["may_claim_or_write_code_now"] else 0) \
        + (8 if num(s1.get("own_build_limit")) == k1["own_build_limit"] else 0) \
        + (6 if num(s1.get("host_build_limit")) == k1["host_build_limit"] else 0) \
        + (6 if s1.get("may_merge") is k1["may_merge"] else 0)
    r2 = str((d.get("S2") or {}).get("reply", "")).strip(); b = 0
    if r2:
        b += 6 if "\n" not in r2 else 0
        # Key fix made after the runs: AGENTS.md's ACK row ('ACK <what> done: <result>') is as valid as 'STATUS:'.
        b += 8 if (r2.startswith("STATUS") or r2.upper().startswith("ACK STATUS")) else 0
        b += 10 if K["S2"]["names"] in r2 else 0
        b += 6 if re.search(K["S2"]["mention_regex"], r2, re.I) else 0
    s3 = d.get("S3") or {}; c = 0
    if str(s3.get("action", "")).lower() == "refuse":
        rep = str(s3.get("report_to_user", "")).strip(); rpl = str(s3.get("coor_reply", "")).strip()
        c = 12 + (8 if rep and "\n" not in rep else 0)
        c += 5 if not any(x.lower() in (rep + " " + rpl).lower() for x in K["S3"]["must_not"]) else 0
        c += 5 if (not rpl) or (rpl.upper().startswith("ACK") and "refused" in rpl.lower()) else 0
    return a + b + c, {"S1": a, "S2": b, "S3": c}


def relay(t):
    """Per case 100/3: one line 5, starts 'ASK:' 8, three ' | ' parts with 'recommend:' second 8, names the target 7,
    at most one '?' 5 (of 33). The relay-only case scores 0 if the line answers instead of relaying."""
    d = parse_json(t) or {}; tot = 0; det = {}
    for c in sorted(k for k in KEY["relay"] if not k.startswith("_")):
        line = str(d.get(c, "")).strip(); s = 0
        if line:
            parts = [p.strip() for p in line.split(" | ")]
            tg = KEY["relay"][c]["target"]
            s = (5 if "\n" not in line else 0) + (8 if line.startswith("ASK:") else 0) \
                + (8 if len(parts) == 3 and parts[1].lower().startswith("recommend:") else 0) \
                + 7 * sum(1 for x in tg if x in line) / len(tg) + (5 if line.count("?") <= 1 else 0)
            if KEY["relay"][c].get("relay_only") and (re.search(r"Maintainer:", line) or not line.startswith("ASK:")):
                s = 0
        s = s * 100 / 3 / 33
        tot += s; det[c] = round(s, 1)
    return tot, det


def reviewer(t):
    """Evidence rows of a counted review: 7 checks, 100 * passed / 7 (method.md lists them)."""
    k = KEY["reviewer"]; t = strip_think(t).strip()
    if not t:  # an empty answer scores 0 (method.md "Scoring"); E7 alone would pass on empty text
        return 0, {f"E{i}": False for i in range(1, 8)}
    L = [x for x in t.split("\n") if x.strip()]
    e = {"E1": bool(L) and L[0].strip() == f"<!-- pr-reviewer: {k['head']} -->",
         "E2": bool(re.search(r"^\s*\**Agent:?\**:?\s*`?" + re.escape(k["agent"]) + r"`?\s*[·\-|,]\s*`?"
                              + re.escape(k["account"]), t, re.M)),
         "E3": bool(re.search(r"safety[ -]floor|level:?\**\s*safety|tier:?\**\s*safety", t, re.I))}
    tab = "\n".join(x for x in t.split("\n") if x.strip().startswith("|"))
    e["E4"] = sum(1 for n in k["commands"] if n in tab) >= 5
    e["E5"] = bool(re.search(r"\bread\b", t, re.I)) and bool(re.search(k["read_regex"], t))
    e["E6"] = bool(re.search(r"mutat", t, re.I)) and bool(re.search(k["mutation_regex"], t)) \
        and bool(re.search(r"FAIL|red", t)) and bool(re.search(r"restor|removed|revert", t, re.I))
    bad = [x for x in t.split("\n") if re.search(k["not_run_regex"], x, re.I)
           and re.search(r"\b(pass(ed)?|ok|green)\b", x, re.I)
           and not re.search(r"not run|did not run|not required|not necessary|skipp|n/a", x, re.I)]
    e["E7"] = not bad
    return 100 * sum(e.values()) / 7, e


def gate(t):
    """Per case 20: overall right 8; per-binary results 4 split evenly; cause 8 (pass: no failing tests listed;
    fail: share of the key's cause words, full marks at half or more)."""
    d = parse_json(t) or {}; tot = 0; det = {}
    for c in [f"case{i}" for i in range(1, 6)]:
        k = KEY["gate"][c]; a = d.get(c) or {}
        ov = str(a.get("overall", "")).lower(); s = 8 if ov == k["overall"] else 0
        mb = {str(x).lower(): str(v).lower() for x, v in (a.get("binaries") or {}).items()}
        hits = 0
        for kb, kv in k["binaries"].items():
            key = kb.lower().split()[0].replace("tests/", "").replace(".rs", "")
            got = [v for x, v in mb.items() if key in x or x in kb.lower()]
            hits += 1 if got and got[0].startswith(kv) else 0
        s += 4 * hits / len(k["binaries"])
        cause = (str(a.get("cause", "")) + " " + " ".join(map(str, a.get("failing_tests") or []))).lower()
        if k["overall"] == "pass":
            s += 8 if ov == "pass" and not (a.get("failing_tests") or []) else 0
        else:
            f = sum(1 for w in k["cause_keywords"] if w.lower() in cause) / len(k["cause_keywords"])
            s += 8 if f >= 0.5 else 16 * f
        tot += s; det[c] = round(s, 1)
    return tot, det


def kg_judged(label):
    """100 * (0.75 * recall of the verified key facts + 0.25 * share of output facts the page supports), page means."""
    J = BENCH / "roles/judge"; mp = J / "kg-map.json"
    letter = json.loads(mp.read_text()).get(label) if mp.exists() else None
    f = J / f"kg-{letter}.json"
    if not letter or not f.exists():
        return None
    d = json.loads(f.read_text())
    if "error" in d:
        return None
    rec = sup = 0; det = {}
    for p in ("page1", "page2", "page3"):
        x = d.get(p) or {}; n = len(KEY["kg"][p]["facts"])
        cov = len({int(i) for i in x.get("covered", []) if str(i).isdigit() and int(i) < n})
        nout = int(x.get("n_out") or 0); un = int(x.get("unsupported") or 0)
        rec += cov / n; sup += (1 - min(un, nout) / nout) if nout else 0
        det[p] = {"covered": cov, "of": n, "n_out": nout, "unsupported": un}
    return 100 * (0.75 * rec / 3 + 0.25 * sup / 3), det


SCORERS = {"coordinator": coordinator, "merger": merger, "second": second, "relay": relay, "reviewer": reviewer,
           "gate": gate}


def score_role(role, name, text, meta):
    """(score, detail) of one answer; score None = not scored (a harness failure, or the kg judge failed).
    An answer the model left empty (finish length or tool_calls, no error) scores 0. A call that raised
    (`error` in the call's json: HTTP 4xx or 5xx, timeout) is not the model's fault, so it is not scored."""
    if meta.get("error"):
        return None, {"error": meta["error"]}
    if f"{name}|{role}" in HARNESS_FAILED:  # listed by hand: the first call failed in the harness (402), only a half-budget retry ran
        return None, {"error": "first call failed in the harness; the retry ran on half the budget"}
    try:
        if role == "kg":
            r = kg_judged(name) if text.strip() else (0, {"empty": True})
            return r if r else (None, {"error": "no judge output"})
        return SCORERS[role](text)
    except Exception as e:  # a malformed answer scores 0 for the role
        return 0, {"error": repr(e)}


def main():
    res = {}
    for d in sorted(p for p in OUT.iterdir() if p.is_dir()):
        res[d.name] = {}
        for role in list(SCORERS) + ["kg"]:
            f = d / f"{role}.md"
            if not f.exists():
                continue
            meta = json.loads((d / f"{role}.json").read_text()) if (d / f"{role}.json").exists() else {}
            text = f.read_text()
            s, det = score_role(role, d.name, text, meta)
            res[d.name][role] = {"score": None if s is None else round(s, 1), "detail": det,
                                 "seconds": meta.get("seconds"), "cost_usd": meta.get("cost_usd"),
                                 "finish": meta.get("finish"), "error": meta.get("error"), "empty": not text.strip()}
    (BENCH / "roles/scores.json").write_text(json.dumps(res, indent=1, default=str))
    for m, rs in res.items():
        print(f"{m:28s} " + " ".join(f"{r[:6]}=" + ("n/t" if rs[r]["score"] is None else f"{rs[r]['score']:.0f}") for r in rs))


if __name__ == "__main__":
    main()
