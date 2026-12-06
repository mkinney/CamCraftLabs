# Answer: openrouter-google

- Model id: `google/gemini-4-carbon`
- Route: OpenRouter chat completions (requested `google/gemini-4-carbon`)
- Time received: 2026-12-06 16:59 UTC
- Finish: stop; tokens in/out: 3979/12143

---

### Core Systems Diagnosis

Before ranking fixes, note a Little’s Law trap ($L = \lambda W$): **cutting wait time ($W$) alone will not double steady-state merges/day ($\lambda$) from ~65 to ~130**—it will just drain the 115-PR open queue ($L$) in two days and flatten back to ~65/day unless both **(a) serial merge/maintainer service ceilings ($\mu$)** exceed 130/day *and* **(b) valid PR arrivals ($\lambda$)** double. Today, your fleet wastes ~35–40% of agent work on merge-serialization side effects (196 refreshes, 262 re-reviews, stalled claims), while two serial bottlenecks—one maintainer signing 54% of PRs and one merger averaging 21.2 min/merge ($70.8\text{ h} / 200$)—cap steady output near ~68/day.

---

### Q1. The 10 Best Changes, Ranked

#### 1. Pre-Merge Speculative Batch Train (replaces serial merger + post-merge stalls)
* **Type:** Loosens a rule / changes who decides *(needs maintainer approval: combined-tree merge commit does not trigger human/agent re-review if git-clean and gate-green)*.
* **Mechanism:** Replace the batch-of-4 post-merge workflow with Planned #1’s broker train, running the **full 22-min post-merge suite** (including release wasm and size budgets) on cumulative trees of 6–8 `merge-ready` PRs across idle runners *before* fast-forwarding `main`. Bisect in parallel on failure.
* **Effect:** Mean inter-merge time today is 21.2 min (~68/day), pacing the 22-min post-merge gate, while keeping median 26 PRs waiting. Testing 6 PRs per 25-min cycle yields $6 \times (60/25) = 14.4\text{ merges/h}$ (**~345/day merge ceiling**), cuts collaborator `merge-ready → merge` from 1.0 h (p90 4.0 h) to ~0.4 h, eliminates red-main halts (6% last week; up to 18.1 h/day prior week), and removes ~80% of the 196 refreshes.
* **Cost:** Medium build (3–4 agent-days); ~35 runner-h/day (uses existing 212 idle runner-h/day); 0 maintainer min/day.
* **Risk:** One flaky test blocks batches; mitigate with automatic 1× retry + parallel binary bisection on your 7 idle runners.
* **Measure (2 weeks):** `merge-ready` queue median drops from 26 to <6; red-main hours/week drop to <0.5 h.

#### 2. Evidence-Based `Maintainer:` Gate on Safety Paths
* **Type:** Loosens a rule / changes who decides *(needs maintainer approval)*.
* **Mechanism:** Replace directory/crate-based safety gating with automated behavioral invariants in CI: run catalog NC generation, stock simulation, and collision checks against `main`. If a safety-crate PR has **byte-identical catalog G-code, unchanged simulation stock meshes, zero removed/weakened refusal assertions**, and two clean agent reviews, merge without `Maintainer:`. Keep `Maintainer:` mandatory for any NC/sim diff, loosened check, P1, dependency, CI, or process change.
* **Effect:** 54% of PRs (108/200) currently wait 518 PR-h for `Maintainer:` (draft→merge 14.8 h vs 4.1 h normal). At 130 PRs/day, 54% would require **70 maintainer decisions/day**. Cutting human-gated PRs from 54% to ~15% (~20/day at 130/day) raises the maintainer-gated throughput ceiling by **3.6×** and removes ~375 PR-h of wait per 200 PRs.
* **Cost:** Medium build (catalog NC/sim diff harness); +5 min runner time on safety PRs; **saves ~45 maintainer min/day**.
* **Risk:** Uncovered machine dialect regresses outside the catalog. Mitigate by running a 2-week shadow trial (log auto-pass vs maintainer verdict) and growing catalog coverage per PR (#9).
* **Measure:** Share of merged PRs needing `Maintainer:` drops from 54% to <18%, with 0 shadow-trial false-passes.

#### 3. `git range-diff` Review Persistence (kill moved-head re-reviews)
* **Type:** Loosens a rule *(needs maintainer approval)*.
* **Mechanism:** Amend "a review counts only for the head it reviewed": a counted review remains valid across branch refreshes/rebases if `git range-diff` shows zero patch-hunk changes (or pure auto-resolved non-overlapping context) *and* the pre-merge gate passes.
* **Effect:** 462 reviews for 200 merges (2.31/PR) included 262 re-reviews (~40% of review effort), while only 10% of all reviews found anything. Reclaiming ~185 wasted reviews per 70 h frees ~35% of reviewer agent slots/tokens to author and first-review new PRs (**+20–25 PRs/day supply capacity**).
* **Cost:** Tiny build (script comparing `git range-diff` AST/hunks in broker); saves ~25% fleet review tokens; 0 maintainer min.
* **Risk:** Subtle semantic conflict across clean textual merge (e.g., signature/unit change elsewhere). Mitigated by #1 (full workspace compile + test + sim on combined tree before merge).
* **Measure:** Counted reviews per merged PR drop from 2.31 to <1.25; refresh re-reviews drop by >80%.

#### 4. Automated Merge Path + Trusted Allowlist for Ordinary Outside PRs
* **Type:** Loosens a rule / changes who decides *(needs maintainer approval)*.
* **Mechanism:** Allow ordinary outside `fix/perf/refactor/docs` PRs (no CI/script/Cargo.lock/process edits) from authors on a maintainer-curated `trusted-outside` list—or passing a clean-room checklist + 2 cross-vendor agent reviews + sandboxed pre-merge gate—to be merged by the merge train instead of by hand.
* **Effect:** Outside PRs are 33.5% of volume (67/200) but take 26.4 h median (vs 6.1 h collaborator); 15 sit `merge-ready` at median 39 h and 19 sit in `conflicts` (38 h) waiting for 2 humans. Unblocking them immediately flushes 34 stalled PRs and lifts outside throughput from ~22/day to **~40–45/day** as external contributors stop churning on stale branches.
* **Cost:** Small broker/permission update; 5 maintainer min/week curating allowlist.
* **Risk:** Prompt injection or non-clean-room code from forks. Mitigate by stripping fork PR descriptions before feeding reviewer prompts and running fork CI in network-isolated containers.
* **Measure:** Outside `merge-ready → merge` median drops from 6.7 h to <1.5 h; open outside `merge-ready` age drops from 39 h to <4 h.

#### 5. Strict Pre-Review Mechanical Gate
* **Type:** Tightens a rule + pure engineering.
* **Mechanism:** Block transition from `draft` to `ready` until a fast runner check passes `cargo fmt`, workspace `clippy -D warnings`, AST ban on non-test `unwrap/expect/panic`, source-size budgets, `wasm --release` check, and PR-body/decision-file schema lint.
* **Effect:** Earlier data showed 28% of finding-rounds were purely mechanical, and almost every cited red-main cause (clippy dead code, size budget, wasm release build) was mechanical. Cuts `needs-rework` (0.30/PR) by ~30% and speeds `first review → clean review` (p90 13.8 h → <5 h), adding **~8–10 PRs/day** of recycled agent capacity.
* **Cost:** 1–2 agent-days; ~4 min runner time per ready PR; 0 maintainer min.
* **Risk:** None to safety; over-strict body lint could stall drafts if error messages are vague.
* **Measure:** Mechanical review findings drop from 27% to <2%; single-PR compile/lint red-main events = 0.

#### 6. Hard Claim TTL & Worker Scaling to Double PR Supply
* **Type:** Tightens a rule + pure engineering.
* **Mechanism:** Expire issue leases with no repro commit or draft PR after **2 hours** (max one 2-h renewal with active broker progress), auto-reclaiming the 25 zombie claims currently aged median 74 h. Simultaneously add coding-worker leases until `issue open → claim` median (3.3 h, p90 202 h) stays <0.5 h.
* **Effect:** 20% of claims (26/128) currently die with no PR while hiding issues from idle workers. Reclaiming stalled issues plus lifting worker concurrency supplies the **+40–45 net new draft PRs/day** needed alongside #3/#4/#5 to actually reach 130/day arrivals.
* **Cost:** Tiny broker change; proportional API token spend for added worker slots; 0 maintainer min.
* **Risk:** Complex CAM kernel bugs take >2 h to reproduce; allow an explicit `repro-log-pushed` artifact to extend lease to 6 h.
* **Measure:** Open claims without a PR older than 4 h drop from 25 to 0; draft PR creations/day rise from ~70 to ~135.

#### 7. Crate- & File-Aware Issue Lease Scheduler
* **Type:** Pure engineering.
* **Mechanism:** Before granting an issue lease, score candidate issues against file-touch predictions of currently active PRs, steering concurrent agents across the 14 crates and ~30 independent post-processors instead of piling onto the same files.
* **Effect:** At 2× throughput (130/day), naive random assignment quadruples collision probability ($O(N^2)$). Partitioning cuts `conflicts` sets (0.29/PR) and train bisections by ~50%, preventing rework collapse at 130/day.
* **Cost:** 2 agent-days (static crate/module dependency + historical touch map in broker); 0 ongoing cost.
* **Risk:** Starving hot core crates (`pathkernel`, `sim`); cap deferral penalty at 4 h so P1/core issues still run promptly.
* **Measure:** `conflicts` label rate stays <0.15/PR even as daily merges pass 110+.

#### 8. Parallel `cargo-nextest` Sharding + Shared `sccache` Across Runners
* **Type:** Pure engineering.
* **Mechanism:** Deploy a shared LAN `sccache` / target cache across all 10 self-hosted runners and shard test suites with `cargo-nextest` so one train run spans 3–4 idle runners.
* **Effect:** Gate runs take 22 min median, **66 min p90**, while 88.5% of runner capacity sits idle ($301\text{ jobs} \times 22\text{ min} \approx 27.5\text{ h/day}$ used out of $240\text{ h/day}$). Cutting gate runtime to ~7 min median / 18 min p90 triples merge-train cadence and halves bisection latency.
* **Cost:** 1–2 days ops setup (maintainer CI approval once); 0 hardware cost.
* **Risk:** Cache poisoning or stale incremental artifacts; run one nightly clean-cache build on `main`.
* **Measure:** Post-merge/train gate median drops from 22 min to <8 min; p90 <20 min.

#### 9. Adversarial MCP + G-Code Dialect Second Review on Safety PRs
* **Type:** Tightens a rule *(replaces redundant prose review)*.
* **Mechanism:** Keep Review #1 as code/clean-room audit, but change Review #2 on safety/P1 PRs into an adversarial agent driving the headless MCP server: mutate boundary tool/stock geometries, verify refusal diagnostics, and run deterministic G-code modal/dialect lint.
* **Effect:** Standard reviews have a 90% zero-finding rate. Shifting defect discovery here catches gouge/post bugs *before* train entry and builds the verified safety net required to sustain #2 at 130 merges/day.
* **Cost:** 4–5 agent-days; ~2× tokens on safety Review #2; 0 maintainer min.
* **Risk:** MCP harness false positives; separate harness crashes (`infra-retry`) from CAM safety failures.
* **Measure:** Defect catch rate on safety PRs rises from ~10% to >20% with 0 post-merge safety reverts.

#### 10. Two Time-Boxed Maintainer Windows with Tradeoff Cards (replaces Planned #2's prefilled accept-all)
* **Type:** Pure engineering + workflow.
* **Mechanism:** Batch the remaining ~15–20 genuinely high-risk PRs/day into two scheduled 20-min windows, presenting visual/numeric NC & stock diffs and explicit decision options—**without** a prefilled one-click `Maintainer:` rubber-stamp.
* **Effect:** Shrinks `Maintainer:` p90 wait from **14.3 h to <8 h**, smooths daily output spikes (currently swinging 37 to 119/day), and keeps human cognitive quality high.
* **Cost:** 1–2 agent-days for diff-card generator; **40 maintainer min/day fixed budget**.
* **Risk:** P1 urgent fix waits up to 8 h; allow P1 red-alert bypass ping.
* **Measure:** `Maintainer:` post-ready wait p90 drops from 14.3 h to <8 h; daily merge variance ($\sigma$) halves.

---

### Q2. What to STOP Doing

1. **STOP Planned #3 ("Auto-refresh when main moves").** Merging `main` into ~40 open branches every time `main` advances (20+ times/day at 130 merges/day) triggers **800+ branch builds/day (~300 runner-h/day)**—saturating all 10 runners on throwaway work. Refresh *only* inside the merge train or when GitHub reports an actual merge conflict.
2. **STOP invalidating reviews on clean head moves.** Spending 40% of review capacity re-reading unchanged diffs to catch semantic conflicts that `rustc` and tests catch deterministically is pure waste.
3. **STOP Planned #2’s "prefilled `Maintainer:` line to accept as is."** Asking one human to click-accept 70 prefilled safety sign-offs/day creates rubber-stamp theater: worse safety than explicit invariant automation (#2), at higher human fatigue.
4. **STOP manual human merging of routine outside PRs** once clean-room, sandboxed CI, and allowlist/dual-review gates pass.
5. **STOP identical second LLM code reviews** on safety PRs; two prose passes share blind spots (#9).
6. **Deprioritize Planned #4 (post-merge auto-bisect).** Once the pre-merge train (#1) runs the exact post-merge gate *before* advancing `main`, post-merge red `main` becomes rare; bisection belongs *inside* the pre-merge train.

---

### Q3. Resources: Buy, Change, or Skip

* **Compute — SKIP buying hardware; CHANGE scheduling & caching.** Your 10 runners use ~27.5 of 240 runner-hours/day (**~88.5% idle**; 7 runners sit at 1–8%). Existing hardware easily absorbs a pre-merge train + mechanical gates at 130 PRs/day once paired with `sccache` + `nextest` (#8).
* **AI Capacity — INSTRUMENT all hosts, CHANGE tiering, then BUY +35–50% worker concurrency.** Only 1 host was measured (~6.7M cache-read tokens/PR), while `issue open → claim` median is 3.3 h (p90 202 h), signaling worker slot scarcity. Offload mechanical checks to `clippy`/scripts (0 tokens) and triage/range-diff checks to small cheap models; reinvest the 40% saved re-review budget into coding workers, then buy additional worker slots until claim wait <30 min. High gain/cost.
* **GitHub — SKIP paid Merge Queue; CHANGE custom broker + GitHub App.** API quotas are unstressed and self-hosted Actions are free. Native GitHub Merge Queue handles fork PRs (33.5% of your merges!) poorly. Keep train logic in your broker + Rulesets preventing direct pushes to `main`.
* **People / Maintainer Time — CHANGE delegation & cap decision budget; SKIP hiring for now.** Enforce a hard budget of $\le 20$ human-gated PRs/day (~40 min/day) via #2, and expand the **existing second trusted human’s** scope to cover CI/dependency bumps and `trusted-outside` contributor vetting.
* **Tools — BUILD/ADOPT `sccache`, `cargo-nextest`, and a deterministic G-code/stock-mesh diff tool.** Near-zero dollar cost; massive leverage on gate latency and automated safety proof (#2, #8).

---

### Q4. Honest Disagreements

1. **"130 merged PRs/day" is a dangerous target to give an agent swarm.** Agents optimize whatever you measure: reward PR count and you will get micro-PR splitting (one post-processor fix sliced into four PRs), inflating review/train load and merge conflicts without shipping more CAM capability. Track **validated issues closed and catalog NC programs verified per day**, using PR flow metrics only as latency diagnostics.
2. **Your current process trusts probabilistic LLMs where deterministic compilers/simulators are stronger, and vice versa.** You force LLMs (90% empty reviews) to re-review every moved SHA—even though your actual red-main failures were 100% deterministic (`rustc`, `clippy`, wasm build, size budgets) that simply weren't gated pre-merge. Conversely, you gate human attention on *file path* ("touched `sim`") rather than *behavioral evidence* ("did any NC word or gouge check output change?").
3. **The planned build order is backwards.** Building eager `Auto-refresh` (#3) and `Post-merge auto-bisect` (#4) *alongside* a `Merge train` (#1) solves the old workflow’s symptoms while sabotaging the new one. Build **Mechanical Pre-Gate (#5) → Pre-Merge Train + Range-Diff Persistence (#1, #3) → Evidence-Based Safety Gate (#2) → Supply/Worker Scaling (#6, #7)** in that exact sequence.
