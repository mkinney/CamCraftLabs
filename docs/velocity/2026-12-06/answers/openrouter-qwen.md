# Answer: openrouter-qwen

- Model id: `qwen/qwen4-max`
- Route: OpenRouter chat completions (requested `qwen/qwen4-max`)
- Time received: 2026-12-06 16:57 UTC
- Finish: stop; tokens in/out: 3976/9829

---

## The arithmetic that decides everything

Human touches per merge today: 0.54 `Maintainer:` lines + 0.335 hand-merges of outside PRs − overlap ≈ **0.6 touches/merge ≈ 41/day**. At 130/day under unchanged rules that is **~79 human decisions/day from one person**. It will not happen. Meanwhile the merger is never starved (backlog median 26, only 3 idle gaps >2h), so the merge stage is not supply-limited — it is *authorization*-limited and secondarily serialization-limited.

**Conclusion: engineering alone tops out around 85–95/day. Reaching 130 requires cutting human touches per merge to ≤0.32.** Everything below is ordered by that fact. If the maintainer approves no authority change, say so publicly and target 90/day instead of pretending 130 is reachable.

---

## Q1. Ranked changes

**1. Pre-merge gate on PR ⊕ the actual train tree — pure engineering, prerequisite for everything.**
*Mechanism:* the existing post-merge step list runs on the combined tree before `merge-ready`; nothing merges untested-in-combination. *Effect:* red main 4.2h/72h (6%) → <1%, ≈ +3/day average, and it removes the 18.1h-red days (that day lost ~75% of throughput). 7 of 9 regressions were post-merge failures; causes listed (semantic merge conflicts, clippy dead code, size budget, wasm) are all cross-PR interference that only a combined build catches. *Cost:* ~2 days; 130 runs × 22 min ≈ 48 runner-h/day against 240 available. *Risk:* testing against a stale base gives false green — must be the exact train tree. *Measure:* failed post-merge runs/day (peak 82 → <5); red-main h/day.

**2. Evidence-gated `Maintainer:` word — LOOSENS a rule, needs approval.**
*Mechanism:* an evidence card computed mechanically: catalog NC byte-hashes, stock-sim/gouge/collision outcomes, refusal-set diff, dependency/process diff. If NC identical **and** sim identical **and** refusals only added **and** two clean reviews (one adversarial), auto-merge with a 24h maintainer veto and one-click revert. Changed G-code semantics, loosened checks, P1, deps, process still need the word. Two weeks shadow first. *Effect:* ~40–50 of the 108 gated PRs qualify → ~15 decisions/day removed; the 518 PR-h maintainer wait drops ~45% (~230 PR-h); gated median 14.4h → ~6h. **+12–18/day.** *Cost:* 3–5 days (shares item 8's harness); 20 min/day auditing the shadow sample. *Risk:* "catalog unchanged" ≠ "unchanged on all inputs" — publish catalog coverage per post/dialect and refuse auto-clear when coverage is thin. *Measure:* % gated PRs auto-cleared, escapes (must be 0), coverage %.

**3. Delegate + digest + two decision windows — CHANGES WHO DECIDES.**
*Mechanism:* the planned digest, but with a named second delegate holding scoped authority (non-semantic changes, ordinary outside PRs), prefilled `Maintainer:` lines, and two fixed 20-min windows/day plus async acceptance. *Effect:* raises human service rate 41 → 65–70 touches/day; ask→line median 2.2h → <1h. Without this, items 2 and 4 just move the queue. **Enables +20–30/day.** *Cost:* 1–2 days bot work; maintainer 40 min/day, delegate ~30 min/day. *Risk:* rubber-stamping → every delegate decision carries an evidence card and is sampled 10% by the maintainer. *Measure:* decisions/day, ask→line latency, % prefilled lines accepted unchanged.

**4. Let the merger agent merge ordinary outside PRs — LOOSENS.**
*Mechanism:* outside PRs with two counted fleet reviews, green combined gate, evidence card, clean-room attestation, no semantic change → agent-merged. First 3 PRs from any new contributor stay human; then tier. *Effect:* 67/200 (33.5%) leave the human queue; merge-ready→merge 6.7h → ~1h (~190 PR-h saved); clears 15 stuck merge-ready (median 39h) and 19 conflicts (38h). Outside draft→merge 26.4h → <10h, which also increases outside inflow. **+10–20/day.** *Cost:* 2 days. *Risk:* clean-room contamination from forks — human required for any new algorithm crate or dependency, provenance lint mandatory. *Measure:* outside merge-ready count (15 → <5), outside median age.

**5. Merge train, disjointness-aware batches — already planned; re-rank from #1 to #5.**
*Mechanism:* batch ≤4, raised to 6–8 only when file sets are disjoint and each PR is green on PR⊕main; one combined build; bisect on red. *Effect:* capacity 4/(22+8)min ≈ 190/day vs today's mean gap 21 min ≈ 68/day; merge-ready→merge 2.0h → 0.4h; backlog 26 → <8. **Alone: +10–15/day**, because the backlog is partly un-authorized PRs, not un-merged ones. *Cost:* 3–5 days. *Risk:* larger batches multiply semantic conflicts — item 1 must ship first. *Measure:* merges/hour while backlog>5; backlog median.

**6. Just-in-time refresh + patch-identity rule (replace the AI classifier) — engineering + LOOSENS the head rule.**
*Mechanism:* refresh only at train entry or on a real conflict. If the three-dot patch is byte-identical (or fmt-only) and the combined gate is green and evidence hashes unchanged, the prior review carries. **Reject the planned SAME/MECHANICAL/DELTA/NEW CODE model classification** — that puts a model's judgment inside a safety rule. Use `git diff` equality, which is checkable. *Effect:* 196 refreshes → ~60; re-reviews 1.36 → ~0.4/PR; recovers the ~40% of review effort spent on moved heads ≈ 60 reviews/day of agent capacity, and ~30% of fleet tokens. **+8–12/day.** *Cost:* 2 days. *Risk:* semantic conflict invisible in the patch — the combined gate and NC diff are the guard. *Measure:* re-reviews/PR; % refreshes with identical patch; semantic-conflict escapes.

**7. Mechanical pre-review gate + auto-ready — TIGHTENS.**
*Mechanism:* fmt, clippy, `unwrap/expect` deny, PR-body/decision-file lint, size-budget **delta** check at PR creation; draft→ready flips automatically when green. *Effect:* 27% of findings and 28% of finding-rounds vanish; draft→ready 0.7h → ~0 (140 PR-h); needs-rework sets 0.30 → <0.15/PR. **+3–5/day.** *Cost:* 2 days, ~2 min CI. *Risk:* lint theatre displacing thought — keep reviews semantic. *Measure:* mechanical share of findings (27% → <5%).

**8. Risk-tiered review; second safety review becomes adversarial MCP work — LOOSENS + tightens.**
*Mechanism:* non-safety: one counted review + mechanical gate. Safety: reviewer 1 reads code, reviewer 2 attacks the running system through MCP (try to gouge, crash, emit an invalid word). **Calibrate before cutting anything**: nightly bounded mutation testing on safety crates; only reduce review count once mutation score ≥70%. *Effect:* reviews 2.31 → ~1.6/PR frees ~47 reviews/day while raising real detection. **+5–8/day.** *Cost:* 3–4 days harness. *Risk:* 10% findings may mean reviews are weak, not code clean — the mutation gate is the honest guard. *Measure:* mutation score, seeded-defect catch rate.

**9. Claim TTL, WIP caps, stale-issue triage — TIGHTENS.**
*Mechanism:* 4h lease, renewal requires a pushed worktree; auto-release after two misses; cap 2 open claims/agent; auto-unassign >72h. *Effect:* reclaims 25 stale claims (median 74h) and 26 aborted claims (99 claim-h); issue→claim p90 202h → <24h. Supply-side **+5–8/day**. *Cost:* 1 day. *Risk:* duplicated work. *Measure:* claims ending without PR (20% → <8%).

**10. Cheap-model role split, fleet token metering, build cache + runner routing — resource change.**
*Mechanism:* measure tokens on all hosts (today only one is visible); route refresh/lint/digest/bisect to a cheap model, non-authoritative; sccache + shared target cache; fix routing (busiest runner 33%, seven at 1–8% is a labels bug, not capacity). *Effect:* run 22 → ~8 min ⇒ train cycle ~16 min ⇒ capacity ~360/day; tokens/PR −30–40%. *Cost:* 2–3 days. *Measure:* median gate minutes, fleet tokens/merged PR, runner busy spread.

**Combined: ~120–140/day**, but roughly 60% of the gain sits in items 2, 3, 4, 6, 8 — rule and authority changes. Items 1, 5, 7, 9, 10 alone: ~85–95/day.

---

## Q2. Stop / do less

- **Stop full counted re-reviews of mechanically moved heads.** 1.36 re-reviews/PR, ~40% of review effort, findings 0.10/PR. Replace with patch identity + combined gate.
- **Stop refreshing on every move of main.** 196 refreshes for 200 merges buys conflicts (0.29/PR), not safety.
- **Stop path-based maintainer gating.** 115/200 PRs are "safety floor" — that classification is so broad it is uninformative. Gate on *semantic surface* (does emitted G-code, sim, or a check outcome change?), computed from evidence.
- **Stop hand-merging ordinary outside PRs.** 33.5% of flow through two humans, 39h waits.
- **Stop two reviews of the same kind on safety PRs.** Shared blind spots; make the second one adversarial.
- **Stop the separate draft→ready ceremony** (0.7h median, 19.5h p90) — auto-flip on green.
- **Stop "repro first" for docs/refactor/feat.** Keep it for bugs.
- **Stop treating merges/day as the goal** (Q4).
- **Do not stop:** post-merge gate, pinning tests, clean room, Prime Directive, refusal-on-uncertainty.

---

## Q3. Resources

- **Compute — skip more runners, change routing and caches.** Busiest 33%, seven at 1–8%, queue median 0 min. Buying cores here is waste. Fix label routing, add sccache; 22 min → ~8 min is worth more than 10 new machines. Highest gain/effort in the compute row.
- **AI capacity — change the mix, don't buy more yet.** No rate-limit errors; capacity is unproven as a limit but also unmeasured fleet-wide. Per-PR fleet estimate ~50–100k output + 27–54M cache-read tokens; at 130/day that is billions of cache reads/day — real money. Meter all hosts (1 day), then cut re-reviews (item 6) and downgrade mechanical roles. Expect ~flat spend at 2× throughput.
- **GitHub — small buys.** Rulesets + a GitHub App identity for the delegate, semantic CODEOWNERS. **Skip GitHub's native merge queue**: it cannot condition on evidence cards or NC hashes; your broker train is strictly more capable. Quotas are far from limits.
- **People — BUY. Highest ROI in the whole brief.** A second scoped maintainer/delegate (~30–60 min/day) converts the binding constraint into a non-constraint. Also buy a small budget for someone to verify control-manual facts for the dialect knowledge graph — start with three controls covering most of the 30 posts, and default to **refuse to post** on unknown dialects.
- **Tools — buy/build:** evidence-card hasher (NC + sim + refusal sets), mutation harness, adversarial MCP driver. These are what make the loosened rules safe rather than merely faster.

---

## Q4. Where I disagree

1. **The framing.** "Double merges/day" is a batching artifact — 130 small PRs is not more value than 65. The honest goals are *safety-verified changes/day*, issue→merge p90 (currently **270h**), and escape rate. I would set the target as "p90 issue→merge < 48h, escapes flat, ≥110 merges/day" and let throughput be a consequence.
2. **The planned order is wrong.** Merge train first is optimizing a stage that already never idles. Ship item 1 (combined-tree gate) → 6 (JIT refresh) → 3 (digest/delegate) → 2 (evidence gate) → 5 (train). Train without item 1 will *increase* red main at larger batch sizes.
3. **The auto-refresh classifier is a safety defect waiting to happen.** A model deciding "MECHANICAL" is an unbounded judgment inside the rule that decides whether a human-equivalent review is required. Use patch identity + evidence hashes.
4. **"Red main is fixed for now" is not a finding.** It is load-dependent and stochastic; at 130/day it returns worse. The 18.1h day is the real tail risk to this whole plan.
5. **10% findings is not proof reviews are wasteful.** It is equally consistent with shallow reviews. I refuse to cut review counts before mutation/seeded-defect calibration — that is exactly the "false confidence" failure mode.
6. **The biggest actual safety gap is untouched by any of this:** 30 post processors and no verified dialect fact base. Spend part of the freed capacity there, and make unknown-dialect posting a refusal. Throughput work that ignores this is optimizing the wrong axis.
7. **If the maintainer will not delegate,** the truthful answer to Q1 is "you can have ~90/day, not 130." I would rather publish that than ship a loosened safety rule to hit a number.
