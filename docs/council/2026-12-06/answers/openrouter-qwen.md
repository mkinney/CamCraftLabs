# Answer: openrouter-qwen

- Model id: `qwen/qwen4-max`
- Route: OpenRouter chat completions (requested `qwen/qwen4-max`)
- Time received: 2026-12-06 15:19 UTC
- Finish: stop; tokens in/out: 3143/5189

---

# Q1 — Ten changes, ranked

**1. `gate0`: a mechanical gate that runs before a review slot is granted.**
*Mech:* On PR open (and on every head change), run `cargo fmt --check`, `clippy -D warnings` on touched crates (sccache-warm), workspace lints `unwrap_used/expect_used/panic` = deny (tests exempted by path), PR-body lint (Agent/Changelog/Gates-head-sha/Not-exercised), decision-file schema lint, `Process change`/`Loosened rules` line lint, schema/save-version hash bump check, 400-line + test-placement checks. No review lease issued until gate0 is green.
*Effect:* ~27% of 524 findings and 38/134 blocking rounds (28%) disappear; review rounds 576 → ~430; kills the clippy-dead-code and xtask-pin regression classes.
*Cost:* 2–4 agent-days; ~1–3 min compute/PR with cache; zero maintainer time.
*Risk:* Lint churn on legacy code — scope to diff (`--in-diff`-style) with a shrinking allowlist file, not a workspace-wide big bang. Agents gaming the body lint (well-formed but empty "Not exercised") — keep that field human/agent-reviewed.
*Measure:* Findings per PR by type; share of counted rounds with only mechanical findings (target <5%).

**2. Trial merge + quick gate on the *candidate tree*, before counted review.**
*Mech:* Broker builds `main ⊕ PR` (and later the train's combined tree), compiles the workspace, runs touched-crate tests + wasm/release-only build for affected targets. Red ⇒ no review slot. This is the planned merge train pulled *left* of review, not just left of merge.
*Effect:* 7 of 9 regressions were semantic merge conflicts; expect post-merge red 6% → ~1–2%, the 3.1% "trial merge doesn't compile" findings → ~0, and fewer auto-refresh cycles.
*Cost:* 2–3 days on top of the train; one extra ~5–10 min build per head change (dedupe by tree hash).
*Risk:* Compute cost and queue latency; a stale candidate tree gives false green — re-validate the exact tree at merge, always.
*Measure:* Post-merge gate red rate; regressions per 100 PRs; candidate-tree rejections.

**3. Ban deferral of BLOCKERs; require a *sibling sweep* in the PR body.**
*Mech:* A BLOCKER cannot become a follow-up issue — fix or close the PR. SHOULD-FIX deferral allowed only with a leased owner issue. For any defect in a post/gcode/check, the author must run a code-kg query for the same pattern across all ~30 posts and sibling crates and record "siblings checked: N, affected: M, fixed: M" — a checkable line, linted.
*Effect:* Attacks the largest follow-up cause (29%) including the G-code comment-cleaning sibling class. Follow-ups 0.30 → ~0.18/PR; safety-path deferred findings largely gone.
*Cost:* 1 day rule + lint, 1 day kg query recipe; +10–20% author time on post PRs.
*Risk:* Scope creep and giant PRs — cap the sweep at the *identical* pattern, allow a planned-split issue for genuinely different work. Agents marking "0 affected" without querying — spot-audit the query log.
*Measure:* Deferred-finding follow-ups; recurrence of the same defect type in a sibling file within 30 days.

**4. Replace per-PR maintainer word with pre-approved *envelopes*.**
*Mech:* Maintainer approves classes once, not diffs: (a) posted `.nc` byte-identical on all 19 catalog cases + read-back clean + no change to sim/collision/gouge logic ⇒ auto-word; (b) new post for an existing control family with dialect suite green ⇒ auto-word; (c) anything else touching the safety floor ⇒ digest with recommendation and a rendered diff bundle. Envelope definitions live in process files, changed only by him.
*Effect:* 24 of 35 merge-ready blocked → ~5; maintainer interruptions drop without loosening the safety floor; flow (law 3) improves without violating law 1.
*Cost:* 3–5 days (needs items 9/6 to exist first); maintainer ~1 h to write envelopes, then ~15 min/day.
*Risk:* **The real danger of this brief.** An envelope is only as good as its oracle: 19 cases is thin coverage, so "byte-identical" can mean "untested path unchanged". Require catalog coverage of the touched code (kg/code-kg mapping) before auto-word, and log every auto-word for weekly audit.
*Measure:* Queue wait time; auto-word count; post-hoc audit defects per auto-word (must be 0).

**5. Slice caps and *design review before the stack*, especially UI.**
*Mech:* `effort:max` may not be claimed as one PR: require a plan issue with ≤3 slices, each independently shippable and independently gated. UI/UX review happens on slice 0 (wireframe + egui screenshots + interaction contract), not after 5 PRs merge. Screenshots/goldens required per slice.
*Effect:* `effort:max` 1.6 follow-ups/PR → <0.6; removes the outlier class (one epic = 41% of follow-ups, one PR = 25%).
*Cost:* 1 day process + lint; more PRs (more gate compute), fewer rounds each.
*Risk:* Slice boundaries hide integration defects — keep one integration test per epic and a stack-level candidate-tree build (item 2).
*Measure:* Follow-ups by effort label; UX findings raised after stack merge (target 0).

**6. Generate a dialect conformance suite from the kg.**
*Mech:* Turn 136k verified facts into executable expectations: per-control word tables (G83 across 58 controls), `alarm_if` predicates as negative tests, modal/state and units rules as post-processor property tests. Each post declares its control and inherits that control's suite; a new post cannot merge without it. Quarantine the one unverified batch.
*Effect:* Directly attacks the 32% logic/safety class in post/gcode; finds sibling defects wholesale instead of one at a time; makes item 4's envelope trustworthy.
*Cost:* 5–8 agent-days for the generator + per-control mapping; nightly run minutes.
*Risk:* **False confidence from LLM-extracted facts.** Even "verified" facts can be wrong or version-scoped. Every generated test must carry manual+page, contradictions between controls must surface as a diagnostic not a silent pick, and generated tests are advisory until a second model plus a human-owner spot-check confirms. Never let a kg fact override a refusal.
*Measure:* Coverage: controls with ≥N executable facts; defects found by the suite pre-merge vs. by review.

**7. Bounded mutation review step for safety PRs (non-blocking, 15 min).**
*Mech:* On safety-path PRs, runner does `cargo-mutants --in-diff` with tests narrowed by code-kg call graph; budget 15 min; surviving mutants posted as review evidence. Author must kill them or list each under "Not exercised" with a reason. Never run motion's 6.5-min baseline per mutant.
*Effect:* The 10% missing/weak-pin findings; the trial's 11 survivors (T-junction projection, NaN/negative dwell) become pre-merge findings. Expect mutation score 87% → >95% on safety diffs.
*Cost:* 2–3 days; 15 min runner time per safety PR (~57/200 PRs).
*Risk:* Timeout truncation reads as "clean" — report mutants *attempted* and a coverage-of-diff percentage; don't let a green mutation badge substitute for logic review.
*Measure:* Survivors per safety PR; gouge-class defects found in review after mutation ran (target 0).

**8. Validation-at-creation property tests + a degenerate-input fuzz corpus.**
*Mech:* Every command gets a proptest: arbitrary/NaN/negative/zero/extreme params must yield a typed error at creation, never a panic and never a generator-time surprise. Nightly `cargo-fuzz` on model import, toolpath, sim timeline, post and G-code parse, seeded from catalog + malformed real files. Crash-free is a merge invariant.
*Effect:* 2.5% param-validation findings → ~0; 12% post-merge edge cases roughly halved; enforces the Prime Directive mechanically rather than by grep.
*Cost:* 4–6 days; nightly runner hours, negligible tokens.
*Risk:* Fuzz finds deep pre-existing bugs and stalls flow — triage into leased issues, block only on new-code crashes.
*Measure:* Panics/refusal-correctness violations found pre-merge; fuzz corpus size and coverage.

**9. Move read-back, independent NC review and catalog audit to PR time.**
*Mech:* Already planned — re-rank them as *PR gates keyed by blast radius*, not release rituals: code-kg maps the diff to affected catalog cases; those cases build, post, read back, compare to intended toolpath, and get an independent check. Release-time catalog images become the regression archive, not first discovery.
*Effect:* Posted-output defects found before a user, and before the maintainer; prerequisite for item 4.
*Cost:* 4–6 days; ~5 min per affected case set.
*Risk:* Read-back can be self-consistent and still wrong (same misunderstanding in post and parser) — the independent checker must derive expectations from the kg, not from the post's own tables.
*Measure:* NC defects found at PR vs. post-merge vs. on-machine.

**10. Close the learning loop: a defect database that writes the checklist.**
*Mech:* Mine the 524 findings + 59 follow-ups into a structured failure DB (crate, pattern, root cause, detection method). Auto-inject the top recurring patterns for the touched crates into both the author's self-check and the reviewer's prompt; add doc-code consistency tests (doctests for documented commands, kg-cited doc snippets) for the 14% stale-docs class.
*Effect:* 20–30% slow reduction in repeat classes; docs findings 14% → ~5%; reduces review rounds without new gates.
*Cost:* 3–4 days + weekly refresh; small token cost per review.
*Risk:* Checklist theatre — long lists get skimmed. Cap at 5 crate-specific items, ranked by observed frequency, and retire items with no hits in 60 days.
*Measure:* Recurrence rate per finding type; rounds per PR.

## Stop / do less

- **Stop counting NIT-driven review rounds.** 118 NITs should be auto-fixed by the author or dropped; they consume review slots (law 3/5).
- **Cap counted rounds at 2**, then escalate to a scoped decision or split — a process PR needing 4 rounds is a design failure, not diligence.
- **Stop deferring review findings** (item 3) and **stop first-discovery in release/batch gates** (clippy, wasm, source-size).
- **Stop merging 5-PR UI epics before UX review.**
- **Do less rule-restating in skills** (5% of findings): link to AGENTS.md, never paraphrase; lint for duplicated rule text.
- **Make the 400-line budget advisory** — it caused a post-merge regression; it's a proxy, not a safety property.

## Where I disagree

1. **Two reviews for safety PRs is the wrong spend.** Safety-path PRs produced 1 of 9 regressions; their follow-ups are deferred findings and siblings — neither is fixed by a second reader. One review + executable oracles (items 3, 6, 7, 9) beats two reviews. Keep two reviews for *novel* safety logic only.
2. **Batch-of-four merging without a combined-tree build is a regression generator**, and a fixed batch size is arbitrary. Batch by tree-conflict risk from the code kg; size 1 for safety-floor PRs.
3. **"Quick gate excludes clippy" is false economy** — it is 2.9% of findings plus a regression class, and it's cached-cheap.
4. **The maintainer gate is aimed at the wrong object.** He should approve *invariants and envelopes*, not 24 diffs. As written, law 4 (few interruptions) is being sacrificed to a mechanism that doesn't actually improve safety.
5. **One-line provenance comments are weak clean-room evidence.** Require a literature/kg citation ID resolvable to manual+page or paper DOI; make it lintable.
6. **Review-round count is not a throughput metric** — it rewards churn. Track defects-found-left and follow-ups per PR instead.

# Q2 — Assets

**Under-used, ranked**

1. **kg (136k facts, 98 controls).** Today it's a lookup; it should be a *test generator and an oracle* (Q1 #6), plus a cross-control diff report ("G83 differs on these 12 controls — your post assumes Fanuc") attached to every post PR. Also use `alarm_if` to build a refusal catalogue: which inputs must produce a diagnostic rather than code.
2. **Code knowledge graph.** Three concrete uses: sibling-defect queries (#3), test narrowing for mutation (#7), blast-radius selection of catalog cases and reviewers (#9, #4). Currently refreshed but not load-bearing in any gate.
3. **History (524 findings, decision files).** The failure DB (#10) and a per-crate defect prior; also calibrate which PR classes deserve two reviews — measure, don't assume.
4. **Real machines.** Owners can run **air cuts / dry runs** long before metal: feed-hold, alarm-free execution, control-accepted dialect. A "no alarm on control X" result is a cheap, high-signal oracle the kg can't give.
5. **Example catalog (19 cases).** Too small to underwrite auto-word. Treat catalog coverage of the diff as a gate metric; grow it deliberately toward the controls/operations matrix, not opportunistically.
6. **The private manual library (page-level search).** Use it to *adjudicate* kg contradictions and to attach citations to refusals; make "manual+page" a required field in every dialect test.
7. **MCP server.** Under-used as a *test driver*: record agent sessions as replayable scripts to become integration regressions.

**New assets, ranked by value/effort**

1. **Dialect test suite** (derived from kg; ~1 week): highest leverage, unlocks the maintainer envelope.
2. **Failure/defect database** (days): compounding, cheap, drives checklists and review routing.
3. **Degenerate/adversarial corpus** (days–week): NaN/zero/negative params, self-touching geometry, degenerate STL/STEP, malformed G-code; feeds fuzz + property tests; directly serves the Prime Directive.
4. **Metamorphic invariant library** (week): rotate/translate/mirror a part ⇒ toolpath transforms identically; mm/inch round-trip; feed scaling; tool-number remap ⇒ identical geometry. Catches wrong-pass/gouge classes without goldens.
5. **Real-machine result corpus** (ongoing, owner time): start with air cuts + control alarms + photos, then metal cuts with measured dimensions; link each record to the exact `.nc` sha and control model. Slow to build, irreplaceable ground truth.
6. **Recorded user/agent sessions** (week): MCP traces + egui interaction logs → replay tests; the only credible way to shift the UI epic class left.
7. **Provenance citation index** (days): every algorithm ↔ literature/kg page; makes clean-room auditable instead of honour-system.
8. **Control alarm/error message corpus** (from the private manual library, weeks): lets refusals cite the real control behaviour, improving diagnostics rather than silent wrongness.
