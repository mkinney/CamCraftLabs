# Answer: gemini-agy

- Model id: `gemini-4-neon-xhigh`
- Route: agy (Antigravity CLI) `agy -p`, json output
- Time received: 2026-12-06 17:00 UTC

---

## Q1. Top 10 Ranked Changes (65 → ~130 Merges/Day Safely)

Current throughput is **67.8 PRs/day** (200 merges / 70.8 h; 13-day full-day mean **72.5/day**, ~45 collaborator + ~23 outside). Doubling to **130/day** (5.42/h) requires breaking **four** coupled limits: human gate volume, merge-stage serialization + refresh churn, red-main halts, and *upstream PR production* (see Q4).

1. **Evidence-based maintainer gating (replace path-based trigger, via 2-week shadow trial)** — *Loosens who decides; needs maintainer approval.*
   - **Mechanism:** Keep `Maintainer:` mandatory for changed NC/G-code semantics, loosened collision/sim checks, P1, breaking/CI/dep/rule changes. Auto-clear safety-path PRs when automated checks prove zero catalog NC diff (or added refusal only), zero sim regressions, and clean reviews. Run 2 weeks in shadow mode first; flip only at 0% unsafe disagreement with the maintainer.
   - **Effect & math:** 57.5% of PRs are labeled "safety floor" and 54% (108/200, 37/day) need `Maintainer:`; at 130/day that becomes **70 decisions/day** (physically impossible without rubber-stamping). Cutting maintainer scope from 54% → **15–20%** drops load to **20–26/day at 130 PRs/day**, eliminating ~350 of 518 maintainer wait PR-hours and removing the #1 scaling wall.
   - **Cost:** ~1–2 weeks engineering (requires #5's catalog diff); near-zero tokens; *saves* 30–60 maintainer min/day.
   - **Risk:** Catalog gaps miss a semantic G-code change. Mitigate via shadow trial + mandatory `Maintainer:` whenever catalog coverage of touched post/sim code is zero.
   - **Measure:** Shadow-mode unsafe disagreement rate (must be 0%); post-flip share of merges needing `Maintainer:` (<20%) and zero escaped gouge/NC regressions.

2. **Speculative pre-merge train running the full post-merge gate on idle runners** *(Re-scopes planned Merge Train; absorbs planned Auto-Bisect pre-merge)* — *Pure engineering; tightens merge gate.*
   - **Mechanism:** Broker dequeues batches of 4–6 `merge-ready` PRs, constructs speculative trees (`main ⊕ B1`, and `main ⊕ B1 ⊕ B2` in parallel across the 7 nearly idle runners), and runs the **entire post-merge gate** (including release wasm, clippy, source-size budget) *before* fast-forwarding `main`. Red batches binary-bisect inside the train without ever breaking `main`.
   - **Effect & math:** 301 post-merge jobs in 4 days vs ~270 merges implies batch size ≈ 1 today. Batches of 4–5 at 22 min (or ~10 min with #10) yield **200–350 PRs/day** merge capacity using <15% of the 240 runner-hours/day available (10 runners are currently ~85–90% idle). Cuts `merge-ready → merge` from 2.0 h → **~0.4 h** and eliminates ~90% of red-main downtime (recovering 6% in good weeks and **~37% / 8.9 h/day** lost in the bad week).
   - **Cost:** ~2 weeks broker engineering; ~15–20 runner-hours/day (already owned); 0 maintainer min/day.
   - **Risk:** Batch-failure storms if flaky tests or bad PRs enter the train (mitigated by #5).
   - **Measure:** Red-main hours/week (<1% of wall clock); non-maintainer `merge-ready → merge` median (<0.5 h); batch first-try pass rate (>80%).

3. **Semantic head-equivalence + just-in-time (JIT) train-entry merge** *(Replaces planned eager Auto-Refresh)* — *Loosens exact-head review rule; needs maintainer approval.*
   - **Mechanism:** Stop refreshing open PRs when `main` moves. A review certifies the PR's patch against its merge-base, not the merge-commit SHA. At train entry, the bot merges `main` JIT: if merge is clean, touched files/symbol interfaces are disjoint from intervening commits, and the train's full gate passes, **no delta review is required**. Require a scoped delta review only on conflict resolution or overlapping safety-crate/API symbols.
   - **Effect & math:** At 2× merge rate, refresh churn scales as $O(\lambda^2 W)$ and would livelock the fleet. Eliminates ~75–85% of the 196 refreshes and ~185 refresh-only delta reviews (~30–35% of all 462 reviews), reclaiming a large share of the 1,850 PR-hours of agent churn (~+10–15 collaborator PRs/day when freed agent cycles shift to authoring).
   - **Cost:** ~1 week engineering (symbol/crate overlap classifier); *saves* ~30% of review token spend; 0 maintainer min/day.
   - **Risk:** Textually clean semantic conflict slips past review. Mitigated by #2 (full gate + catalog NC/sim test runs on the exact merged commit before `main` moves) and strict symbol-overlap triggers on safety crates.
   - **Measure:** Reviews per merged PR drops from 2.31 → **≤1.35**; refreshes/PR from 0.98 → **≤0.20**; zero semantic-conflict escapes to `main`.

4. **Tiered autonomous merging for vetted non-safety outside PRs** — *Loosens humans-only outside-merge rule; needs maintainer approval.*
   - **Mechanism:** Split outside PRs (33.5% of merges): keep human merge for first-time contributors, CI/script/dep changes, and safety-semantic PRs. For allowlisted repeat contributors—or after a one-click `trusted-fork` human check at `ready`—let the merge train merge passing, reviewed non-safety outside PRs automatically.
   - **Effect & math:** Open outside PRs sit **39 h median** in `merge-ready` (max 166 h) and **19** are stuck in `conflicts` (median 38 h). Cutting outside `merge-ready → merge` from 6.7 h (39 h open backlog) → **~0.5–1.0 h** eliminates ~20–30 manual human merges/day at target scale and unlocks **~+10–15 outside PRs/day** (23 → ~35/day) by stopping conflict rot.
   - **Cost:** ~3–4 days GitHub App + broker policy work; negligible compute; *saves* 20–40 human min/day.
   - **Risk:** Untrusted fork exfiltrates secrets or introduces non-clean-room code. Mitigate: never run untrusted fork code with secrets before `trusted-fork`; enforce clean-room checklist in review + allowlist revocation.
   - **Measure:** Outside `merge-ready` open age median drops from 39 h → **<2 h**; outside `conflicts` queue drops by >60%.

5. **Mandatory automated pre-review gate (mechanics + build + G-code dialect lint + NC/sim catalog diff) before `ready`** — *Pure engineering; tightens draft→ready rule.*
   - **Mechanism:** Block `draft → ready` until a self-hosted runner passes: `fmt`, `clippy` (incl. dead code), AST deny of `unwrap/expect/panic` outside tests, source-size budget, PR-body/decision-file schema lint, full crate + release-wasm build, G-code dialect lint, and affected-catalog NC/sim diff posted to the PR.
   - **Effect & math:** Eliminates the **28% of finding-rounds that were mechanical-only** (`needs-rework` 0.30 → ~0.21/PR), catches the 7/9 post-merge regression classes before review (keeping #2's train green), and produces the proof card required for #1. Uses ~30–40 runner-hours/day of ~215 idle runner-hours.
   - **Cost:** ~1–2 weeks engineering (longest piece: catalog diff & dialect lint); ~15% of idle runner fleet; saves frontier review tokens.
   - **Risk:** Adds 10–15 min before first review (offset by #10 and far smaller than 0.9 h review wait + rework loops).
   - **Measure:** Mechanical findings in human/agent reviews drop from 27% → **<2%**; train batch failures from build/lint drop by >80%.

6. **Shift maintainer ask left to `ready` via an Evidence-Card Digest** *(Re-scopes planned Maintainer Digest)* — *Pure engineering; timing change.*
   - **Mechanism:** Enqueue PRs needing `Maintainer:` into the digest immediately upon entering `ready` (in parallel with agent review), not after `merge-ready`. Replace the planned "prefilled `Maintainer:` line" on safety-semantic PRs with an **Evidence Card** (NC diff lines, refusal/sim delta, risk summary, explicit approve/reject); keep prefilled lines only for low-risk admin gates (e.g., `trusted-fork`).
   - **Effect & math:** **97 of 108** `Maintainer:` lines arrived *after* `merge-ready` (median 2.2 h, p90 14.3 h). Overlapping human approval with agent review (`ready → clean review` median 1.3 h, p90 ~22 h) plus #1's volume cut shrinks post-`merge-ready` maintainer wait from **518 PR-hours → <50 PR-hours** (>90% reduction), preventing PRs from rotting while waiting.
   - **Cost:** ~4–5 days engineering; 0 extra tokens; focuses maintainer time into 2 daily ~25-min batches.
   - **Risk:** Maintainer occasionally reviews a PR that later changes in agent review (~10% finding rate → small waste, easily re-flagged on semantic diff).
   - **Measure:** Share of `Maintainer:` lines arriving after `merge-ready` drops from 90% → **<15%**; post-`merge-ready` maintainer wait <0.5 h median.

7. **Scale authoring worker concurrency (~1.5×) funded by role-based model tiering** — *Pure engineering / resource reallocation.*
   - **Mechanism:** Instrument all hosts, route low-judgment roles (triage, docs/boilerplate fixes, non-safety first-pass checks, conflict-free mechanics) to fast mid-tier models, reserve frontier models for CAM/safety authoring and adversarial review, and raise concurrent authoring worktrees per host by ~1.5×.
   - **Effect & math:** Sustained fleet inflow is currently ~70 PRs/day (post-spike troughs of 37–44/day prove upstream supply is capped). Even after reclaiming ~20–25 PRs/day from churn (#3, #5, #8) and +10–15 from outside PRs (#4), collaborator authoring must grow from 45 → **~90–95/day**. Widening active authoring concurrency ~1.5× (zero rate-limit errors observed on measured host) adds the remaining **~+25–30 PRs/day** needed to hit 130/day.
   - **Cost:** ~1 week broker routing + telemetry; roughly **cost-neutral per day** (cheaper models offset higher volume, cutting fleet token burn from ~27–54M cache-read/PR).
   - **Risk:** Weaker models introduce subtler defects. Mitigate: never use mid-tier models to author or sign off safety-semantic changes; #5 and #9 gate quality.
   - **Measure:** Daily `draft → ready` collaborator PR inflow climbs from ~45 → **≥90/day** without raising `needs-rework` rate (>0.30).

8. **Hard 2-hour claim TTL with heartbeat + hotspot-aware issue dispatch** — *Tightens claim rule; pure engineering.*
   - **Mechanism:** Expire issue leases after 2 h without active broker heartbeat/commits (hard cap 6 h without a draft PR) and auto-requeue. Have the broker track active file/crate locks (e.g., central registries, `Cargo.toml`, UI/post tables) so concurrent agents don't claim issues editing the same hotspot files.
   - **Effect & math:** **20% of ended claims** (26/128, 99 claim-hours) produced no PR and **25 open claims** sit idle at median age **74 h** hiding work; `conflicts` hit **0.29/PR**. Reclaiming zombie claims + avoiding hotspot collisions cuts `claim → draft` p90 (32.5 h) and `conflicts`/PR by ~50%, adding **~+6–10 PRs/day**.
   - **Cost:** ~3–4 days broker work; zero ongoing compute/maintainer cost.
   - **Risk:** Aggressive TTL interrupts a hard CAM algorithm task. Mitigate: automatic heartbeat renewal while agent session is actively emitting tool calls/commits.
   - **Measure:** Abandoned claims drop from 20% → **<5%**; open claims without PR older than 6 h = **0**; `conflicts` sets/PR drop from 0.29 → **<0.15**.

9. **Parallelize and specialize dual safety reviews; drop 2nd review on zero-NC-diff safety refactors** — *Tightens real safety review; loosens 2nd review on zero-diff refactors (needs maintainer approval).*
   - **Mechanism:** On PRs with actual G-code/sim/collision semantic changes or P1, dispatch Reviewer A (code/clean-room/math) and Reviewer B (adversarial agent probing the build via the headless MCP server + bounded mutation/edge cases) **in parallel** at `ready`. On safety-path PRs proven by #5 to have zero NC/sim diff (refactors, tests), require **1** independent review instead of 2.
   - **Effect & math:** Cuts ~50–70 redundant twin reviews per 200 PRs (~12–15% of review load) and cuts `first review → clean review` p90 (13.8 h) via concurrency, while *increasing* real gouge/crash detection (two identical reviews share blind spots).
   - **Cost:** ~1 week adversarial MCP harness + broker dispatch; net *lower* review tokens; 0 maintainer min/day.
   - **Risk:** Adversarial MCP agent flakes or stalls. Mitigate: 15-min bounded probe budget per PR; deterministic replay on any finding.
   - **Measure:** Defect catch rate per safety review rises from ~10% baseline while `ready → clean review` p90 drops by >40%.

10. **Shared Rust build acceleration (`sccache` + `mold`/`lld` + `cargo-nextest` + warm worktree pool)** — *Pure engineering.*
    - **Mechanism:** Deploy a shared LAN `sccache` server for all 10 runners and agent hosts, switch Linux linkers to `mold`/`lld`, run tests with `cargo-nextest`, and maintain pre-compiled worktree pools so agents stop cold-compiling 14 crates from scratch per issue.
    - **Effect & math:** Cuts gate wall-clock time from **22 min median (66 min p90) → ~7–10 min** and trims `claim → ready` (2.1 h median, 52 h p90) compile waits by ~30–40%. Multiplies the responsiveness of #2 (2× faster train cycles & bisects), #5 (faster pre-review gate), and #7 (more turns/hour per author).
    - **Cost:** ~3–4 days ops; ~$0–50/mo NVMe/cache storage; 0 maintainer min/day.
    - **Risk:** Cache poisoning or subtle incremental-build skew. Mitigate: content-addressed `sccache` keys; nightly clean full build on `main`.
    - **Measure:** Gate run median drops from 22 min → **≤10 min** (p90 ≤25 min); `claim → draft` median drops from 1.4 h → **<0.9 h**.

---

## Q2. What to STOP Doing (or Do Less)

- **Stop invalidating reviews on clean, non-overlapping merges of `main` — and stop planning eager per-commit auto-refresh.** ~40% of all 462 reviews check moved heads while only ~10% of reviews find defects; let the pre-merge train verify integration.
- **Stop spending agent/frontier reviews on mechanical checks.** 27% of findings are mechanical and 28% of finding-rounds are mechanical-only. Enforce in CI before `ready`.
- **Stop path-based maintainer gating on every file in safety crates.** Flagging 57.5% of PRs as "safety floor" creates alarm fatigue and 518 PR-hours of waiting without isolating actual NC/collision risk.
- **Stop requesting `Maintainer:` after `merge-ready`.** 97 of 108 asks happen at the worst possible moment, rotting ready PRs while `main` advances.
- **Stop hand-merging routine non-safety outside PRs.** Holding 33.5% of merges behind a 39 h human queue causes 19 outside PRs to rot in `conflicts` for zero safety gain after trust + CI + review.
- **Stop relying on post-merge gates + post-merge bisect as the main guardrail.** 7 of 9 regressions were post-merge failures and cost up to 18.1 h/day of total fleet standstill.
- **Stop running frontier models on every fleet role and stop letting unmonitored claims sit for days** (25 zombie claims at 74 h median). Also scope "repro-first on main" strictly to bug fixes, not refactors/docs/features.

---

## Q3. Resources: Buy, Change, or Skip

| Resource | Decision | Evidence from Brief | Expected Gain per Cost |
|---|---|---|---|
| **Compute** (runners, cores, caches) | **SKIP** new runners; **CHANGE** caching/linker | 10 runners are ~85–90% idle (busiest 33%, seven at 1–8%); queue wait median 0 min. Wall-clock run time (22 min, p90 66 min) is the only friction. | **Very high:** cheap LAN `sccache` + `mold`/`nextest` cuts build/train latency 2–3× without hardware capex. |
| **AI capacity** (models, spend) | **CHANGE** routing/concurrency; **SKIP** extra frontier quota until measured | Measured host saw **0 rate-limit errors** while burning ~27–54M cache-read frontier tokens/PR fleet-wide (40% of reviews wasted on refreshes). | **High:** instrument all hosts, shift rote roles to cheaper models, reinvest into 1.5× author concurrency → ~2× output near flat spend. |
| **GitHub** (plan, merge queue, apps) | **CHANGE** (Rulesets + GitHub App); **SKIP** GitHub Merge Queue | API quotas aren't binding; you already run a custom broker + self-hosted runners. GitHub Merge Queue lacks custom semantic-equivalence, NC-diff gates, and fork-train control. | **High:** Rulesets mechanically enforce "no self-made rules" & train-only merges at near-zero cost; keep train logic in the broker. |
| **People / maintainer time** | **CHANGE** delegation & cadence; **SKIP** hiring/adding a 3rd human now | Maintainer gates 54% of PRs (p90 wait 14.3 h); a 2nd trusted human already exists yet outside PRs still wait 39 h. | **Highest:** cut volume via #1/#4, delegate fork-trust & non-safety outside PRs to the 2nd human, adopt 2×/day scheduled digest windows (ideally staggered TZs). |
| **Tools** (telemetry & CAM verification) | **BUILD/ADOPT** (OSS/internal) | Missing fleet-wide token telemetry; 7/9 regressions post-merge; no per-PR G-code/NC diff yet. | **Very high:** fleet telemetry + verified G-code dialect linter + deterministic NC/sim diff harness + symbol-impact graph unlock #1, #3, #5 safely. |

---

## Q4. Where I Honestly Disagree

1. **"Double merged PRs/day (65 → 130)" is the wrong primary target — it invites Goodhart's Law.** An AI swarm can trivially hit 150 PRs/day by slicing every fix into three micro-PRs (refactor, fix, test) or farming lint/doc churn, *increasing* merge contention and review surface while delivering zero extra CAM capability. Optimize instead for **verified CAM capability / issue burn-down per maintainer-minute**, with guardrails: `issue open → green main` median <4 h, red-main <1%, and zero escaped gouges/crashes. Let PR/day rise as a *byproduct* of removing waste.
2. **Section 3.7's bottleneck diagnosis misses the upstream supply ceiling.** Look at the 2-week daily series: every backlog-clearing spike (`105, 100`, then `119`) crashes the very next day (`44, 59`, then `37`), averaging **72.5/day**. That proves *net ready-PR inflow* is also capped around ~70–75/day. Fixing maintainer gates and merge serialization alone will shrink cycle time and lift output to ~85–95/day (via reclaimed churn + outside PRs), **not 130/day**. Reaching 130/day requires expanding authoring concurrency (#7) and confirming there are 130 high-value issues/day worth merging.
3. **Three of the four planned items (Section 5) are mis-scoped or mis-ordered:**
   - **Auto-refresh ("merge main whenever main moves"): do not build as specified.** At 5.4 merges/hour it creates a CI/head-churn storm. Replace it with **JIT train-entry merge + semantic head-equivalence (#3)**.
   - **Maintainer digest with "prefilled `Maintainer:` line": dangerous before #1.** Making it frictionless to rubber-stamp 70 safety decisions/day *lowers* safety. First shrink maintainer volume via evidence-based gating (#1) and shift asks to `ready`; then ship an **Evidence Card** digest without blind one-click approval on semantic safety diffs (#6).
   - **Auto-bisect of red post-merge runs: wrong place in the flow.** Demote post-merge bisect; run the full gate and batch-bisect **pre-merge inside the Merge Train (#2)** so `main` stays green.
4. **Two current rules are safety theater, not safety.** Invalidating reviews on every clean merge of `main` burns ~40% of review effort without matching the defect-finding power of a pre-merge integration gate. Likewise, path-gating 57.5% of PRs as "safety floor" buries real gouge/G-code risks under routine noise. Put rigor where defects actually live: deterministic NC/sim diffs, pre-merge full gates, and adversarial MCP testing.
