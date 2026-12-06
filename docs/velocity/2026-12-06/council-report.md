# Velocity council: 2026-12-06

**What was done.** Eleven models got the same brief (`brief.md`, 2,349 words, generic: no hostnames, accounts or names). Each answered separately; none saw another's answer. The answers are saved in `answers/`, each with its model id and time. Nothing was posted to GitHub.

**The models:**
- Claude Opus 5.5. This is the council agent itself; it wrote its answer first.
- Claude Fable 5.2, through a Fable subagent.
- Gemini 4 neon-xhigh, through agy.
- Grok 4.7, through the grok CLI.
- DeepSeek v4-pro, through its API.
- Six models through OpenRouter: OpenAI gpt-6.2-astra-pro, Google gemini-4-carbon, Meta llama-4-maverick, Mistral large-4-0, Qwen4-max and Kimi k3.1-pro.

**Notes on the run:**
- Kimi's first call ran out of output tokens on reasoning (finish "length"). One retry with a 40k limit worked. The first raw output is kept privately, not published.
- Meta's answer is generic, and its arithmetic is wrong in places. It is counted but carries little weight.

## 0. What the council says about the question itself

- **Today's 65/day is set by how many PRs are started, not by the merge stage** (8 of 11). The merge-ready pile is stable at about 26, so PRs arrive as fast as they merge. The 105–119 days were the pile draining, and they were followed by 37–44 days. A faster maintainer or merger alone gives one spike and then about 65–70 again.
- **At 2×, the maintainer becomes a hard limit** (Fable, OpenAI, Kimi, Qwen). 54% of 130 is about 70 `Maintainer:` lines a day, against about 37 today. Without a rule change, 130/day means either about 3.5 human-hours a day or rubber-stamping.
- **Honest ceilings the models gave:**
  - engineering alone: about 85–95/day (Qwen, Gemini-agy);
  - the full stack: 100–120/day (Grok), or 120–140 if who decides also changes (Qwen);
  - the digest alone: at most about 81/day (Kimi);
  - OpenAI will not promise 130 until 130 qualified starts a day exist.
- **"Merged PRs/day" can be gamed by splitting PRs** (11 of 11). Track it next to:
  - PRs started per day (not measured today);
  - issues closed per day, and merges whose NC diff is not empty (Grok);
  - issue→merge p90;
  - red hours and escaped defects;
  - maintainer minutes per day.
- **There is a data error in the input** (Fable and OpenAI). "Reviews with findings: mean 0.10 per PR" is 20 of 462 reviews, about 4%, not the "about 10%" that the data report says. The 60 `needs-rework` sets also do not fit either figure. Re-measure this before any review rule is tuned on it.

## 1. Ranked changes (n = models of 11)

Rules: **E** is engineering only. **T** tightens a rule (a process PR and an independent review). **M** loosens a rule or changes who decides, so it needs the maintainer.

| # | Change | n | Expected effect (models' arithmetic on the brief's data) | Cost | Risk | Measure | Rules |
|---|---|---|---|---|---|---|---|
| 1 | **Pre-land train on the exact combined tree.** Run the full post-merge step list before main moves, and move main once per batch. Speculative batches run on idle runners; a red batch is bisected inside the train. Batch size follows risk: 4–8 for independent normal PRs, one at a time for PRs that change NC. | 11 | Red main from 6% (4–18 h/day the week before) to under 1%: +4/day in a normal week, a whole day in a bad week. Capacity: 2.5–6 PRs per 25-min cycle is 144–345/day. One merge at a time caps at about 120/day. | 1–2 weeks of broker work; 35–90 runner-h/day of about 240 idle | A flaky test stalls the train (needs flake quarantine); semantic interactions inside a batch | Red h/day; minutes per landed PR (≤11); ejection rate | E (+T to require; M for batches over 4) |
| 2 | **A review binds to the PR's own diff, not the head.** Carry the review over when patch-id or range-diff is unchanged, the merge is clean, and the combined tree is green. Refresh only at train entry or on a real conflict. A delta review covers only conflict hunks or new commits. The check must be **deterministic; no LLM "MECHANICAL" label** (Qwen, Grok). | 11 | Reviews/PR from 2.31 to 1.3–1.5; refreshes/PR from 0.98 to 0.2–0.3. Frees about 185 of 462 reviews per 200 PRs (35–40% of review effort), worth +10–25 PRs/day once those agents author. Eager refresh at 2× would need 800+ builds a day and saturate the runners (Google, Fable). | 1–3 days | A semantic conflict that merges cleanly; item 1 catches it | Reviews/PR; refreshes/PR; findings per review (should rise) | **M** |
| 3 | **Gate the maintainer's word on evidence, not path.** Class A (catalog NC and sim byte-identical or refusals only; touched code covered by a catalog case; clean reviews) merges without the line or under a veto. Class B (changed NC semantics, a loosened check, P1, a dependency, CI, process) keeps the line. Run a 1–2 week shadow trial first. Grok adds that path gating also *under*-controls the motion, pathkernel and cl crates, which change toolpaths on the 4.1 h normal clock. | 9 (OpenAI and Kimi dissent: a catalog cannot prove equivalence, so speed up the human instead) | Gated share from 54% to 15–25%. At 130/day the lines needed fall from about 70 to 20–35 a day, about today's level. 250–375 of the 518 PR-hours go. | 1–2 weeks after the NC-diff harness exists | A false "unchanged" where catalog coverage is thin, so fail closed on missing coverage | Shadow agreement with the maintainer (≥95%, 0 unsafe); lines/day; Class A reverts | **M** |
| 4 | **An outside-PR lane.** Variants: (a) a human writes a sha-pinned line and the merger executes it (Fable, Kimi, OpenAI); (b) the merger lands ordinary non-safety outside PRs from an allowlist, with a veto (DeepSeek, agy, Google, Qwen, Grok). Bots refresh or triage conflicted PRs; abandoned ones close after a published timeout. | 10 | 67 of 200 merges are outside PRs: 26.4 h vs 6.1 h, 15 merge-ready at 39 h, 19 in conflicts at 38 h. Merge-ready→merge from 6.7 h toward 1 h; +8–20/day of supply that needs no authoring. | Small | Fork supply-chain risk: isolate fork jobs; dependency, CI and NC changes stay human | Outside merge-ready age (≤8 h); outside in conflicts (≤5) | **M** |
| 5 | **Human decision capacity.** Ask when the class is known, not after merge-ready (97 of 108 lines came after it). Use 2–3 fixed windows with evidence cards. Widen the second human's remit. Fund a delegate if the measured demand exceeds a budget of about 20–30 decisions a day. | 11 in some form | Line p90 from 14.3 h to 4–8 h; the merge-ready pile from 26 to about 10, which means fewer refreshes. Little throughput alone; it is the ceiling at 2×. | 2×20–30 min/day; a delegate 30–120 min/day | **A prefilled one-click line before item 3 is a rubber stamp** (Fable, Grok, agy, Google, OpenAI, Kimi) | Lines/day; accepted unchanged (>90–95% means no real decision) | M |
| 6 | **Claim heartbeat and TTL.** Release a claim at 2–8 h with no draft unless renewed with a progress note; hard stop at 24 h. Release the 25 stale claims now. | 10 | 20% of claims end with no PR (99 claim-h). Moving completion from 80% to 95% is +19% PRs per start (Kimi); others estimate +3–8/day. | 1 day | Churn on long issues; use renewal | Open claims with no PR older than 8 h (target 0) | T |
| 7 | **Raise and measure supply.** Move the reviewers that item 2 frees to authoring. Add authors only while the merge-ready queue that is still eligible stays under about 10 and red main stays under 5% (Grok). Use a 1.5× authoring concurrency funded by model tiering (agy). | 5 (Mistral, OpenAI, Kimi: measure first, more seats now just grow WIP) | The actual +40–60 starts/day that 2× needs; nothing else creates them | Tokens roughly linear in PRs | Thin PRs made to fill a quota | PRs started/day; ready-issue depth | E / resource |
| 8 | **Mechanical pre-review gate:** fmt, clippy, deny lints, body lint, wasm and size before a review slot. | 11 | Small for throughput (+2–5/day; about 3% of review rounds, Kimi). Its value is train health and keeping item 7 honest. | 3–5 days | Lints that fail closed on false positives; start warning-only | Mechanical findings in counted reviews (→0) | T |
| 9 | **A second safety review that does a different job:** an adversarial MCP attempt plus an evidence pack (NC diff, read-back). It replaces the repeat read and is not added on top. | 11 | No direct throughput gain. It is the compensating control that makes items 2 and 3 defensible. | About the same tokens | Losing a full read on gouge, collision and sim logic, which keep two | Findings per second review; escapes | T |
| 10 | **Flow and fleet telemetry, plus conflict-aware dispatch.** Track starts, merges, decisions, queue delay by cause, and tokens per PR on all hosts. Don't run two issues on the same symbols at once; WIP cap of 2 per agent. | 9 / 6 | Tells which limit binds next week. Conflicts/PR from 0.29 to 0.15. | 2–3 days | Serializes hot areas | It exists and drives a decision | E |

Also proposed: build acceleration (sccache, nextest sharding, a faster linker), taking the gate from 22 to 7–10 min (6: agy, Google, Qwen, Mistral, Kimi, Opus). Auto-revert of the bisected culprit (Fable, Grok; OpenAI against). Repro-first only for bug fixes (Qwen, agy).

## 2. Disagreements

1. **Evidence gate or more human capacity** (9 vs 2). OpenAI and Kimi: unchanged catalog output supports a faster human decision but does not prove equivalence, and silence or a veto must never count as approval. They would fund a qualified delegate instead. The 9 accept the gate only with a shadow trial, coverage fail-closed, and the maintainer's word kept for any NC change.
2. **What goes first?** Train and pre-land gate first: DeepSeek, Kimi, Mistral, OpenAI, Google. Review carry-forward and evidence first: Opus, Fable, Qwen, Grok; Qwen ranks the train 5th, because it "optimizes a stage that never idles". DeepSeek alone says merge serialization is co-primary with the maintainer.
3. **The planned items:**
   - **Auto-refresh (#352) as specified: don't build it** (11). Make it just-in-time and deterministic.
   - **Digest (#351): only after evidence classes, and with no one-click prefilled line** (6). A daily digest would *worsen* the 2.2 h median (DeepSeek, Grok).
   - **Auto-bisect (#353): a backstop that belongs inside the train** (10).
   - **The train (#349) needs the pre-land step list to be safe at 2×** (11).
4. **Mutation testing and the ncfacts dialect lint (the brief and the answers call it "kg" or "knowledge graph"; the project name is ncfacts, CamCraftLabs#32) are not throughput items** (Grok, Kimi). Grok would keep both off the PR path (nightly only) so that they don't eat the runner slack. This disagrees with the shift-left council.
5. **Red main "fixed" is not a finding** (Qwen, Grok, Opus). Its causes scale with the merge rate.
6. **The safety floor is aimed at the wrong object** (Grok, Fable, agy, Google). It catches 57.5% of PRs, which is not a floor, and misses geometry crates that change toolpaths.

## 3. Stop list (n of 11)

- Refreshing on every move of main, and a full re-review of a head whose own diff is unchanged (11).
- A second safety review of the same kind as the first (10).
- Claims with no heartbeat or expiry (10).
- A human hand-press of the merge on ordinary outside PRs once the decision is made (9).
- Finding clippy, size, wasm or compile failures first after the merge (8).
- Asking the maintainer only after merge-ready, one PR at a time (7).
- Frontier models on lint, body and classification roles (7).
- A prefilled accept-as-is line before evidence classes exist (6).
- Path-based gating as the definition of safety (5).
- "Merged PRs/day" as the goal without counterweights (11).
- Repro-first on docs and refactor PRs (2).
- **Do not stop** (stated by OpenAI, Mistral, Kimi): repro and pins for fixes, independent review, delta review of real changes, post-merge verification, and the maintainer's word on G-code semantics.

## 4. Buy / change / skip

| Resource | Verdict | Evidence | Gain per cost |
|---|---|---|---|
| **Compute** | **Skip buying runners (11). Change:** sccache, nextest sharding and a linker (6, about $0–50/month); speculative train jobs; isolated ephemeral runners for fork code (Kimi). | Busiest runner 33%, 7 of 10 at 1–8%, gate queue median 0 | New hardware ≈ 0. A cache that cuts the gate from 22 to about 8 min triples train cadence. |
| **AI capacity** | **Measure fleet-wide first (10). Change** mechanical, lint, triage and card roles to cheap models (10). **Buy** extra author concurrency only against a measured setpoint (Google +35–50%, agy 1.5×, Grok, Fable); Mistral and OpenAI: not yet. | No limit errors, but one host only; 6.7 M cache-read : 13 k output per PR is about 500:1, so agents mostly re-read context (Fable) | 2× PRs costs about 1.6–2× tokens, about flat if item 2 lands (Qwen) |
| **GitHub** | **Change:** rulesets requiring the pre-land checks and the evidence artifact; an App identity; sha-bound approvals (9). **Native merge queue:** skip (Grok, Qwen, agy, Google, DeepSeek; it does not know the evidence classes or fork policy). Evaluate it before building (Fable, Mistral, Kimi; run one train, not two). | API quotas far from limits; runners self-hosted | Rulesets are nearly free and stop bypasses |
| **People** | **Change first (11):** decision windows, asking early, a wider remit for the second human. **Buy** a qualified delegate (Qwen "highest ROI", DeepSeek, Kimi; OpenAI if a week of timing shows demand above budget). Skip a third person until item 3's shadow result is known (Grok, agy, Mistral). | 518 PR-h of maintainer wait; at 130/day about 70 lines/day at 3 min each is about 3.5 h | Windows: about 0 cost for about −260 PR-h. A delegate at 30–120 min/day is the only way past about 90/day without item 3. |
| **Tools** | **Build:** the catalog NC/sim diff and evidence card (top for 8); the deterministic diff classifier; queue telemetry. Skip extra platforms or dashboards that drive no action (Kimi, Grok). | — | The evidence card unlocks items 3, 4 and 9 |

## 5. Three next steps

1. **Engineering now, no rule change:**
   - Run the post-merge step list on PR ⊕ main on the idle runners, as the first half of #349.
   - Build the patch-id carry-forward check in **label-only shadow mode**.
   - Add claim heartbeats, and a flow sheet with PRs started/day, decisions/day, reviews/PR and red h/day. Re-measure the findings-per-review rate.
   - Re-scope #352 to just-in-time and deterministic, and fold #353 into the train.
2. **One ASK to the maintainer covering five decisions, each with its measure:**
   - (a) a review carries over on an unchanged own diff;
   - (b) a 1–2 week shadow trial of evidence classes, with the OpenAI and Kimi alternative of a funded delegate set beside it;
   - (c) an outside-PR lane in which the merger executes sha-pinned human decisions;
   - (d) a claim TTL;
   - (e) batch size by risk instead of a fixed 4.
   
   Also tell the maintainer that #351 should not ship one-click prefilled lines before (b) decides.
3. **Decide buys after two weeks of data.**
   - Buy a delegate if residual decisions exceed about 25/day.
   - Buy author capacity if PRs started/day are below 100 while the eligible merge-ready queue stays under 10.
   - Buy no compute; add sccache and nextest instead.

## 6. Resources (from the buy / change / skip list in section 4)

- **Skip:** new runners. The busiest runner is at 33%; the gate queue median is 0.
- **Change, about no cost:** sccache, nextest sharding and a faster linker; GitHub rulesets that require the pre-land checks and the evidence artifact; cheaper models for lint, triage and card roles; decision windows for the maintainer.
- **Measure first, then buy:** author capacity (only if PRs started per day stay under 100 while the eligible merge-ready queue is under 10); a qualified delegate (only if residual decisions pass about 25 a day).
- **Skip until the data is in:** a native GitHub merge queue (evaluate before building a second train), a third maintainer, extra dashboards that drive no action.
