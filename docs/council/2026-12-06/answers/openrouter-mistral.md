# Answer: openrouter-mistral

- Model id: `mistralai/mistral-large-4-0`
- Route: OpenRouter chat completions (requested `mistralai/mistral-large-4-0`)
- Time received: 2026-12-06 15:24 UTC
- Finish: stop; tokens in/out: 3013/14558

---

# Q1 — Ten highest-value changes, ranked

Ranked by (defects moved left + follow-ups removed + maintainer load cut) per unit cost. Items marked **(process change — needs maintainer)** alter the laws' enforcement, not the laws themselves.

**1. Mechanical pre-review gate: lint everything checkable before review is requested.**
- *Mech:* extend the quick gate with `cargo fmt --check`; `cargo clippy -D warnings` on touched crates only; workspace `#![deny(clippy::unwrap_used, expect_used, panic)]` (allowed under `#[cfg(test)]`); a `xtask lint-pr` that checks PR-body record lines (Agent/Changelog/Gates-table-with-head-sha/Not-exercised), decision-file presence+format, `Process change` lines on process PRs, >400-line files, unplaced test binaries, and save-file/schema-hash bumps. CI runs it on draft PR; review is requested only when green.
- *Effect:* removes ~27% of all findings (≈140/524) and the 28% of review rounds (38/134) that were mechanical-only; cuts the clippy-dead-code regression and record-line follow-up slices; frees reviewers for the 32% logic/safety class.
- *Cost:* low build (one xtask subcommand + CI job), ~1–3 min/PR.
- *Risk:* mechanical green ≠ correct — review still mandatory for logic; authors may game the linter.
- *Measure:* mechanical findings per 100 PRs (→ <5), mechanical-only review rounds (→ ~0), quick-gate duration.

**2. Merged-tree trial build in the quick gate, not after merge.**
- *Mech:* gate `merge-ready` on a green build+clippy of `merge(main, PR)`, plus for ui-touching PRs a wasm release build, an xtask pin check, and the source-size budget. Distinct from planned auto-refresh (which re-runs the branch gate): this compiles the *combined* tree.
- *Effect:* kills the 3.1% trial-merge findings and most of the 7/9 post-merge regressions (semantic merge conflict, crate build, clippy dead code, wasm, xtask pin); post-merge red rate 6% → <2%; red main stops blocking merges as often.
- *Cost:* one extra workspace build per PR on a self-hosted runner (~5–10 min, parallel).
- *Risk:* added latency to the worker loop; stale-main races (auto-refresh mitigates).
- *Measure:* post-merge red runs, compile-class regression count, draft→merge-ready latency.

**3. Sibling sweep on class defects.**
- *Mech:* when any check/review finds a defect in one post or sibling module, the PR must sweep all siblings (query the code kg for implementations/callers) — fix them in-PR or attach a pinning failing test + linked issue per sibling. Make it mechanical for posts: one conformance harness runs *all ~30 posts* through the same canonical jobs.
- *Effect:* attacks the largest follow-up cause (29% deferred/sibling, e.g. comment-cleaning fixed in one post only); safety-path follow-ups are exactly this.
- *Cost:* medium once, seconds per run.
- *Risk:* PR scope creep — the pin+link escape hatch is essential.
- *Measure:* sibling-cause share of follow-ups (29% → <10%), sibling defects caught pre-review.

**4. Catalog + sim golden gate for path-affecting PRs.**
- *Mech:* any PR touching motion/pathkernel/sim/post/gcode/cl/posts runs all ~19 catalog cases via the MCP server (build, post, simulate), diffs toolpath goldens, `.nc` output and `case.toml` expectations; any sim collision/gouge blocks (Prime Directive). Complements the planned catalog audit by running it per-PR, pre-merge.
- *Effect:* moves a slice of the 32% logic/safety findings and the 12% edge-case follow-ups left of review; catches wrong-pass/plunge classes.
- *Cost:* low (assets exist), ~2–5 min on runner; needs golden-regen discipline (stale goldens are already a tooling follow-up cause).
- *Risk:* false confidence if cases don't cover the change — never a substitute for review; flaky-golden false reds.
- *Measure:* catalog-gate catches per PR, edge-case follow-up share, golden-staleness incidents.

**5. No-defer rule for BLOCKER/SHOULD-FIX. (process change — needs maintainer)**
- *Mech:* a BLOCKER/SHOULD-FIX is fixed before `merge-ready`, or deferred only as a linked issue created *at review time* with a pinning test that fails on main (repro-first, extended to review findings). Safety-path deferrals still ASK the maintainer.
- *Effect:* cuts the 29% "deferred and merged anyway" follow-up cause at the source; reduces review rounds.
- *Cost:* zero build; tightens, doesn't loosen.
- *Risk:* slower per-PR flow; genuinely-later findings exist — the ASK escape hatch covers safety.
- *Measure:* deferred-finding share, follow-ups/PR from deferred cause, rounds/PR.

**6. Bounded mutation gate for safety PRs + pin the two known gaps now.**
- *Mech:* per the trial's own verdict: 15-min, narrowed-test `cargo-mutants --in-diff` on a runner, blocking on surviving mutants in touched safety code. Immediately add pinning tests for the two real survivors found (T-junction self-touch projection in path selection; negative/NaN dwell guard in sim).
- *Effect:* moves part of the 32% logic/safety class — including the near-gouge — left of review; catch rate 86.9% → >95% via added property tests.
- *Cost:* 2–11 min/crate (motion needs narrowed selection; full baseline 6.5 min → ~3 h otherwise); some test writing.
- *Risk:* false confidence from survivors — never replaces review; timeout flakiness.
- *Measure:* survivors per safety PR, catch rate, safety-PR follow-ups, gate time.

**7. Stack-level review for epics; slice effort:max issues. (process change — needs maintainer)**
- *Mech:* for epics (>2 PRs), one counted whole-feature review (UI goldens/screens, MCP-exercised end-to-end flow) on the stacked branch before PR 3+ merges; split effort:max issues into ≤medium slices with a mid-issue checkpoint review.
- *Effect:* the UI epic (5 PRs → 41% of all follow-ups; one PR 25% from a post-stack review) and max issues (1.6 follow-ups/PR vs 0.16 for low) are the outliers; this flattens the distribution.
- *Cost:* process change + coordinator effort.
- *Risk:* epic gate delays independent PRs — allow PRs 1–2 to merge first.
- *Measure:* follow-ups/PR by effort label, epic share of follow-ups.

**8. KG dialect conformance tests for all posts.**
- *Mech:* use verified kg facts as an oracle: for each post × target control, assert every emitted word's semantics matches the kg (G83 is specified for 58 controls), and cover every `alarm_if` predicate with a negative test. Runs in the post conformance harness (item 3).
- *Effect:* catches wrong-word/bypassed-refusal defects (part of the 32%) and sibling post bugs before review.
- *Cost:* medium build once, low ongoing.
- *Risk:* one kg batch is still unverified — assert only on verified facts; a bad fact gives false red/green.
- *Measure:* dialect catches per post PR, post sibling follow-ups, % emitted words covered per control.

**9. Risk-based pre-checks, routing, and delta review from history.**
- *Mech:* mine PR/review/follow-up history: a classifier flags high-risk PRs (post/, feat, max, UI) and pre-assigns mutation/catalog/sibling checks; route to a reviewer with module history; generate PR-body record lines from a template; publish the recurring-BLOCKER cluster (gouge, plunge, bypassed refusal, wrong pass) as a reviewer checklist. Reviewers re-check only DELTA/NEW CODE hunks on re-review (auto-refresh already classifies).
- *Effect:* concentrates scarce review attention on the 32% logic class; rounds/PR 576/176 ≈ 3.3 → target <2.
- *Cost:* low (queries over existing data).
- *Risk:* classifier self-fulfillment — rotate some checks randomly; checklist staleness.
- *Measure:* BLOCKERs per PR by risk class, rounds/PR, checklist coverage.

**10. Maintainer-ask triage.**
- *Mech:* classify every ASK: safety/P1/breaking/deps keep the human gate; tooling/platform faults (aarch64, macOS goldens, Windows paths, temp-file races — 15% of follow-ups) become auto-filed agent-fixed issues, no ASK. Batch the rest into the planned digest, extended with a recommendation and proposed default. (Critique of the planned digest: batching alone doesn't reduce the 24/35 merge-ready waiting on him.)
- *Effect:* fewer asks/day, shorter waits, fewer maintainer interruptions.
- *Cost:* low (broker change).
- *Risk:* mis-classifying a real safety ask — keyword list stays conservative; anything touching posted G-code/sim/collision stays human.
- *Measure:* asks/day, median wait, merges blocked on maintainer, auto-resolved share.

## STOP doing / do less
- Stop deferring SHOULD-FIXs to unlinked issues (29% of follow-ups) — fix, or pin+link at review time.
- Stop discovering fmt/clippy/compile/wasm failures at review or post-merge — they belong in the quick gate on the merged tree.
- Stop full re-review rounds over unchanged hunks — delta review only.
- Stop ASKing the maintainer about platform/tooling faults — agents own those.
- Stop per-PR-only review on stacked epics; stop counting NITs (118 of 524 findings) in the counted review — auto-fix or file.
- Stop running effort:max issues unsliced (1.6 follow-ups/PR).

## Where I honestly disagree with the current process
- **The quick gate excludes clippy and fmt "for speed."** The data says the opposite: 2.9% of findings are clippy, one post-merge regression *was* clippy dead code, and fmt/size/test-binary issues are ~8% together. Minutes on touched crates are cheap next to a red main.
- **Prime Directive is enforced by review, not by lint.** No workspace lint denies `unwrap_used/expect_used` — backwards. Deny panics mechanically; spend human review on logic and gouges.
- **The review unit is the PR.** The UI epic shows stacked features get their real review after the stack merges (41% of follow-ups). Review must also happen at stack/epic level.
- **"One review, two for safety," counted in rounds.** 576 rounds over 176 PRs, one process PR needing 4 rounds, measures churn, not assurance. Count distinct independent reviewers, run them in parallel, and re-review only deltas.
- **The maintainer gate covers tooling/platform faults.** 15% of follow-ups are exactly those self-inflicted faults; they shouldn't consume his word, and "ask once, never block" just moves the stall into a 24-deep merge queue.
- **Effort labels alone gate quality.** max = 1.6 follow-ups/PR regardless of model; slice max issues instead.
- **"Repro first" is per-issue.** For class defects the repro on main should be the sibling sweep, not one instance.

# Q2 — Under-used assets, and new assets to add

## Under-used (ranked)
1. **Control kg → post test oracle.** Verified facts only: per post × control, assert emitted-word semantics (cross-control `compare` catches Fanuc-only assumptions); every `alarm_if` becomes a negative test. Highest value/effort in the whole asset list.
2. **Example catalog + MCP server → pre-merge end-to-end gate** (Q1 #4) and as the narrowed target set for mutation testing; `case.toml` as executable assertions.
3. **History (reviews, decision files, follow-ups) → risk classifier, PR-body templates, reviewer checklist, recurring-defect registry.**
4. **Code kg → automatic sibling/impact listing per PR** (all posts using a touched emitter), dead-code prediction (the clippy regression), reviewer routing.
5. **The private manual library → citation oracle for reviewers** ("show the page behind this word") plus extraction of manual example programs into a dialect corpus; embedding search for per-word quirks across 98 controls.
6. **CAM goldens → per-PR diffs with auto-regen workflow** (staleness is a follow-up cause); extend the planned release images to PR time.
7. **Real machines → start a real-cut log now** (per case, per machine/control: alarms, measurements); ranks which controls' dialect tests matter and validates read-back on real hardware.
8. **MCP server → record all agent sessions**, replay as regression, and fuzz degenerate inputs asserting clean refusal — mechanically enforces the Prime Directive.

## New assets (ranked by value/effort)
1. **Dialect test suite generated from kg + the private manual library** (post × control word assertions + alarm tests).
2. **Fuzz corpus + property tests for command creation/validation** — seeds from MCP transcripts and perturbed catalog jobs; asserts no panic and a visible refusal (param-validation findings are 2.5%, crash risk is the Prime Directive).
3. **Failure database** — structured record of every red gate, BLOCKER and follow-up with cause class; drives the classifier and turns the 7 known regression types into specific pre-merge checks (merged-tree build, clippy, size budget, xtask pin, wasm build for UI PRs).
4. **Real-machine results corpus** — small now, compounding; feeds kg and dialect priorities.
5. **Recorded user/agent sessions** (MCP + UI) for replay tests and UX-defect discovery (the UI-epic outlier).
6. **Mutation baseline DB** — per-crate survivor trends; pin the two known gaps immediately.
7. **Posted-NC read-back corpus** — extends the planned read-back check with catalog + real-job programs as parse-and-compare fixtures.

Explicitly *not* proposed: any differential testing against the commercial product — clean room forbids it, and the kg and the private manual library already give us a verified oracle instead.
