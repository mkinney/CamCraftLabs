# Answer: Claude Opus 5.5

- Model id: `claude-opus-5-5`
- Route: written directly by the council agent (this session), from brief.md only, before reading any other model's answer.
- Time: 2026-12-06 (UTC, during this run)

---

## Q1. Ten highest-value changes (ranked)

**1. "Fix it or name it" — no silent deferral of SHOULD-FIX findings, and siblings are in scope.**
- Mechanism: a SHOULD-FIX or BLOCKER is fixed on the head before `merge-ready`. A finding may only be deferred if the reviewer writes `Defer: <finding> -> #N, because <reason>` and the deferral class is one of {different crate, needs maintainer decision, needs design}. For a fix in a post or a check, the reviewer must list the sibling places (same function shape in other posts/controls, found with the code graph) and the PR either covers them or files ONE grouped issue.
- Effect: targets the 29% deferred-finding cause directly; expect follow-ups from 0.30 to ~0.22 per PR.
- Cost: small rule edit; some PRs grow by one review round.
- Risk: PRs grow, more rounds; mitigate by letting NITs defer freely.
- Measure: share of follow-ups of cause (b) per week; deferred-finding count per PR from the review records.

**2. Gate the trial-merged tree, continuously, before review (not only head and post-merge).**
- Mechanism: a runner job builds `PR head ⊕ current main` on open, on each push and on each main move (debounced): `cargo check --all-targets`, clippy `-D warnings` on touched crates, source-size budget, xtask pins, and a debug wasm build. Result is a status check that the reviewer and merger read. This is the cheap half of the planned merge train; ship it first.
- Effect: removes most of the 15% regression cause (7 of 9 were exactly these), and the 6% red post-merge runs; removes the ~31 BLOCKER merge-compile/clippy findings from review.
- Cost: runner minutes (≈ one incremental check per main move per open PR — bound it to `merge-ready` and `in-review` PRs).
- Risk: runner queue grows; need sccache and debounce.
- Measure: post-merge red rate (target < 2%), red-main hours/week.

**3. One `xtask pr-lint` (+ quick-gate additions) for the mechanical 27%.**
- Mechanism: a single deterministic check, run by the worker before push and as a PR status: body lines (Agent, Changelog, closer last, Not exercised), Gates table names the head sha, decision file exists and is well-formed, `Process change`/`Loosened rules` present when a process file is touched, screenshot or waiver for UI diffs, new test binary placed, file > 400 lines, `cargo fmt --check` on touched files, provenance line on new modules. Add clippy of touched crates and `[workspace.lints] unwrap_used/expect_used = deny` (tests allowed) to the quick gate.
- Effect: ~28% of finding rounds vanish (38 of 134); reviewers spend their tokens on the 50% that matters.
- Cost: 1–2 days of agent work; near-zero runtime.
- Risk: lint becomes a box-ticking target; keep it to facts, not prose quality.
- Measure: share of review rounds whose only findings are mechanical (target ~0).

**4. Property and differential tests as the default pin for safety-path PRs.**
- Mechanism: for pathkernel/sim/post/motion, the "pinning test" must include one property (proptest) over the changed function's input space, or a differential check against an independent reference (2D offsets vs Clipper2-class offsetter; stock removal vs voxel reference; posted NC vs read-back). Supply templates per crate so it costs minutes.
- Effect: attacks the 32% "logic/safety defect" bucket before review, and the 12% after-merge edge cases.
- Cost: templates once (a few days); test time.
- Risk: flaky properties; fix seeds and shrink.
- Measure: share of safety findings found by tests in the worker's own gate vs by the reviewer.

**5. Bounded mutation testing as an automatic review input for safety PRs.**
- Mechanism: runner job: `cargo mutants --in-diff`, tests narrowed to the PR's test binaries, 15-min cap, report MISSED mutants as a comment the worker must answer (kill it or explain equivalence) before review.
- Effect: the trial found real gaps in 2 of 5 PRs; this moves the "pin does not hold" finding type (10%) before review.
- Cost: 2–15 runner-minutes per safety PR.
- Risk: motion crate cost; must narrow tests or skip with a reason.
- Measure: surviving mutants per safety PR; pin-gap findings in review.

**6. Design record + acceptance list before code for effort:high/max and UI epics.**
- Mechanism: a short design issue comment with slice plan, out-of-scope list, UX acceptance checklist against the mockup, reviewed (UX reviewer included) before the first PR of the stack.
- Effect: the one UI epic made 41% of follow-ups; effort:max runs at 1.6 follow-ups/PR. Expect max to fall below 0.5.
- Cost: one extra review of a page of text per epic.
- Risk: design theatre; keep it to one page.
- Measure: follow-ups per PR on effort:high/max.

**7. Make the maintainer gate risk-based, with evidence packs, instead of label-based.**
- Mechanism: the maintainer's word stays mandatory for changes to safety semantics, but a safety-path PR whose posted-NC diff over the whole catalog is empty, whose sim/collision goldens are unchanged, and which has two clean counted reviews goes through a "consent by silence after 24h in the digest" lane (the maintainer can still hold). Everything that changes NC output gets a generated evidence pack: catalog NC diff, rendered before/after, mutation result, the reviewers' safety notes — one screen to decide.
- Effect: 24 of 35 merge-ready PRs wait for him; expect half of them to drain without his action and the rest to take a minute each.
- Cost: digest + NC-diff tooling (partly planned).
- Risk: loosening a safety rule — must be his decision; start with a trial month and an audit.
- Measure: maintainer queue length and wait time; post-merge safety regressions (must stay at 0).

**8. Whole-catalog NC diff as a required check on any PR that touches post/gcode/motion/pathkernel.**
- Mechanism: rebuild all catalog cases headless via MCP, diff the posted `.nc` against main's, classify diffs (none / numeric within tolerance / structural). The PR body must explain each structural diff. Combine with the planned read-back and independent NC review.
- Effect: catches cross-post sibling defects and silent output changes before review; feeds item 7.
- Cost: minutes per run on a runner; grow the catalog over time.
- Risk: noisy diffs from intended changes; the explanation requirement handles it.
- Measure: catalog-related regressions after merge (#5682-type) → 0.

**9. Cross-model pre-review by a cheap model on the diff, before the counted review.**
- Mechanism: before marking ready, a different-vendor model reads the diff with a checklist (siblings, validation at command creation, version bumps, docs naming, panic paths) and the worker must answer each item. Not a counted review.
- Effect: shortens counted review rounds; catches sibling gaps (3 cases where a pre-review found them, but they were deferred — so only with item 1).
- Cost: tokens of a cheap model per PR.
- Risk: noise; agents learn to dismiss it. Track acceptance rate.
- Measure: counted review rounds per PR (target median 1).

**10. A follow-up ledger with automatic attribution.**
- Mechanism: every new issue that names a PR gets a `from-pr` link and cause label at filing (a, b, c, ...); a weekly job reproduces the follow-up analysis. Workers and reviewers see per-area trends.
- Effect: keeps the levers honest; makes shift-left measurable continuously.
- Cost: one labelling rule and a script that exists already.
- Risk: label noise.
- Measure: it is the measure.

## Stop doing (or do less)

- Stop merging with SHOULD-FIX findings converted to issues by the author's choice.
- Stop running clippy only in batch/release; stop relying on the post-merge gate as the first full compile of the merged tree.
- Stop reviewers spending rounds on PR-body formatting — make it a lint, never a review comment.
- Stop the "bulk sweep" merges that skip `merge-plan --check`.
- Stop UI/UX review after a stack merges; do it on the design and on the first slice.
- Do less process-text churn: 19% of findings concern process/docs text; freeze process edits to a weekly batch.

## Honest disagreements

- The review model counts reviews, not evidence. Two reviews of a safety PR without a differential or mutation result is weaker than one review plus strong automated evidence. I would weight the evidence pack over the second human-like review for most safety PRs, and keep two reviews for changes to checks themselves.
- The maintainer gate is the throughput bottleneck by design; as built, it scales with PR count, not risk. It needs a risk-based lane (item 7) or the queue will keep growing.
- The planned merge train is good but late; the continuous trial-merge check gets 80% of its value in a fraction of the build.
- Batches of four with a 23-minute post-merge gate cap throughput around ~10 merges/hour at best and stop dead at each red; a train with bisect is right, but only after item 2 cuts the red rate.
- "Repro first" is excellent; extend it: "Done means" in each issue should be a failing test name, checked by lint.

## Q2. Assets

### Under-used (ranked)

1. **Control knowledge graph → dialect conformance tests.** Generate, per post processor, a test table from verified kg facts: which words/cycles the control accepts, modal groups, arc formats, comment syntax, line length, forbidden characters, parameter ranges, `alarm_if` predicates. Each post's output on the catalog is checked against its control's facts (a "dialect lint"). This would have caught the GRBL comment-character family across sibling posts. Use only verified facts; each failure cites manual and page.
2. **Example catalog as a full-coverage regression oracle** (item 8): every post × every case, NC diff per PR, plus simulation of each posted program in our own sim and in an external reference interpreter.
3. **Review/issue history as a failure database.** Turn the 524 findings and 59 follow-ups into a searchable "known defect patterns" list that the pre-review checklist (item 9) and the worker's context pack include per crate.
4. **Code graph for sibling discovery.** When a PR fixes function F in post P, query the graph for structurally similar functions in other posts/crates and put them in the context pack and the review checklist.
5. **Real machines** are used too late. Define a monthly "air-cut + real-cut" protocol on a small set of catalog cases, with results stored (see below); air-cuts and single-block dry runs are cheap and safe.
6. **Manuals library** for reviewers: a retrieval step that pulls the relevant manual pages for a post change into the review pack.

### New data/assets to add (ranked by value for effort)

1. **Failure database** (cheap, high value): one row per follow-up/regression/finding with cause, crate, pattern, test that now pins it. Built from existing records.
2. **Dialect test suite** generated from the kg (above), with an expected-accept/expected-reject corpus per control; run every post through it.
3. **Reference-interpreter corpus**: run posted NC through an independent open interpreter (e.g. the LinuxCNC RS274 interpreter in simulation mode) for the controls it models; store pass/fail and final positions.
4. **Fuzz corpora** for importers (STL/STEP/DXF), parameter DTOs (MCP), and the gcode parser; cargo-fuzz targets on a nightly runner, crashes become pinned tests.
5. **Real-machine results corpus**: per run, the program hash, machine, control, what happened (alarm, dimension check, surface notes, photos). Even 20 entries a month are valuable ground truth and test the read-back path.
6. **Recorded MCP sessions** from agents and users as replayable scenario tests (workflow-level regressions, not unit).
7. **Golden simulation stock** (voxel/height-field results) per catalog case, compared with tolerance, so gouges show as stock differences.
