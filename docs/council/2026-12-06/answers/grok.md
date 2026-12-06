# Answer: grok

- Model id: `grok-4.7`
- Route: grok CLI (`grok -p`, 1 turn, web search off)
- Time received: 2026-12-06 15:21 UTC

---

The headline follow-up rate is the wrong target. Of 59 follow-ups, one UI epic produced 41% and one PR 25%; without a single outlier the rate is already 0.22/PR. New ideas (15%) and planned slices (14%) are not defects. What is systemic: deferred findings and sibling gaps, checks that run only after merge, mechanical review rounds, and 24 of 35 merge-ready PRs waiting on one person.

## Q1. Ten changes, ranked

**1. Mechanical gate before a counted review is requested.**
At draft open, reject: `cargo fmt --check`; clippy `-D warnings` on touched crates, including `unwrap_used` / `expect_used` outside tests; PR-body lint (Agent, Changelog, Gates sha, Not exercised); decision-file shape when a choice is claimed; `Process change` / `Loosened rules` lines; file over 400 lines; unregistered test binary; Gates sha ≠ head.
Effect: 38 of 134 BLOCKER/SHOULD-FIX rounds were mechanical only. Those rounds disappear, and about 27% of findings never reach a reviewer. Defect follow-ups should drop on the order of 0.03–0.05/PR, and rounds/PR from ~3.3 toward ~2.
Cost: a few days in xtask. Fmt and body lint are seconds; clippy once at draft, not on every edit. No maintainer time.
Risk: blanket `allow`, or a version bump with no semantic change. Deny new `allow`s on those lints in the diff. A green lint is not a correct toolpath.
Measure: share of rounds whose only findings are in the lint catalog; rounds per PR; time to first logic finding.

**2. Run today's post-merge checks on the PR, against current main, before `merge-ready`.**
`git merge-tree`, then `cargo check` of touched crates, clippy `dead_code`, source-size budget, xtask pin, and the wasm release build only if wasm paths changed. This is not the merge train.
Effect: 7 of 9 regression follow-ups were post-merge reds. The single-PR class (compile, clippy ~2.9%, size, xtask, wasm) moves off main. Post-merge red rate should fall from ~6% toward ~2%; conflicts between concurrent PRs remain.
Cost: minutes of CI, path-filtered, far under the 23 min post-merge median. The checks already exist.
Risk: a green that goes stale when main moves. Until auto-refresh exists, re-run when the merge lease is taken. Compile-green still gouges.
Measure: post-merge red rate; fraction of reds whose check fails on the PR head; regression follow-ups.

**3. Blocking sibling sweep on pattern fixes.**
A fix in one post, generator, or check runs a code-KG query for modules sharing the helper or the same pattern. The PR patches them or names them under Not exercised. A safety-path sibling may not be closed by filing another issue.
Effect: aimed at the 29% deferred-finding bucket, the largest cause and the usual safety-path follow-up. If siblings are even a third of it, about 0.03 follow-ups/PR, in the place a miss can gouge.
Cost: medium. The KG already refreshes per commit. One required PR section; the reviewer checks the list.
Risk: noisy matches and rubber-stamp "n/a". Take 20 historical sibling follow-ups; if the query does not return the sibling file, the rule is not done.
Measure: recall on those 20; new sibling follow-ups per 50 post PRs.

**4. Gate: the pin must fail on the parent.**
CI checks out the merge-base, applies only the test diff, expects failure, then applies the fix and expects pass. A missing pin, or a pin that already passed on main, fails the job. This is the repro-first law, which is still 10% of findings because nothing enforces it.
Effect: that 10% leaves the review pile, and pins that do not pin (what the mutant trial actually found) die.
Cost: one test run of touched crates. Low build cost.
Risk: a test that fails to compile is not a pin. Require an assertion failure. Quarantine flakes; do not skip the check.
Measure: "missing/surviving pin" findings per 100 PRs; monthly mutant caught-rate against the 86.9% baseline.

**5. Narrow the maintainer gate. The digest is a veto list, not a waiting room.**
Hard wait only for: P1, loosened rules, `.github` / new dependencies, and any change to gouge, collision, refusal semantics, or stock-sim acceptance. Routine post, dialect, and UI PRs with clean logic review and green gates merge without him. Everything else is on the daily digest with a recommendation and a 24h veto. The digest alone does not shrink the 24 waiting PRs.
Effect: queue time for the non-floor majority falls from "until he looks" to ≤1 day. Interruptions stay batched. Follow-up rate does not move; flow does.
Cost: one process PR and his approval. The digest is already planned.
Risk: a bad post merges inside the window. The window does not cover gouge, collision, or sim-accept changes, and two counted reviews stay there. If he cannot veto daily, the window is fiction — measure veto latency for two weeks first.
Measure: merge-ready PRs older than 24h; share of merges using the hard wait; later defects in veto-window PRs versus hard-wait PRs.

**6. Bounded mutation, non-blocking, safety crates only.**
Runner, 15 min, `--in-diff`, tests narrowed to the touched module. Survivors are posted into the review. Not in the worker quick gate: motion's baseline is already ~6.5 min, and 30 survivors is ~3 h.
Effect: 2 of 5 trial PRs had real gaps (T-junction projection, non-finite dwell). That is gouge-adjacent. It will barely move follow-ups/PR; it changes the severity of what escapes.
Cost: 15 min per PR touching pathkernel, sim, motion, or collision. Low tokens.
Risk: 87% caught becomes a comfort number. The misses are the point. Timeout ≠ clean. Do not block on the score. Block only when a survivor kills an assertion in a gouge or collision check and nobody has commented.
Measure: survivors per PR; fraction triaged before merge; gouge-class escapes after.

**7. Control-KG dialect check on every post diff.**
Parse emitted G-words and addresses; query verified facts (`alarm_if`, the same word across controls). Fail if a verified fact says the target control alarms, ignores the word, or uses other units, unless the decision file cites the manual page. Unverified batches never fail the build. Print coverage ("12 of 40 emitted words have a verified fact"); 0% coverage is not a pass.
Effect: part of the 32% logic/safety findings in posts, caught with a citation instead of a reviewer's memory.
Cost: medium (emitter → word list → query). Runtime is a query, not a model call.
Risk: a wrong verified fact, or a blanket exception. Overrides cite a page. No coverage number, no pass.
Measure: kg findings versus later review findings on the same PR; overrides per week; coverage per post.

**8. Affected catalog cases on the PR, not at release.**
Map touched operations to the ~19 `case.toml` entries. Run those through MCP. Normalized NC diff (comments and whitespace stripped) plus toolpath hash against CAM goldens. The catalog audit is planned; move it from release to the PR that touches the operation.
Effect: some of the 12% post-merge edge cases, caught while the author is on the branch. Absolute count stays small until the catalog grows.
Cost: a handful of cases per such PR. Scripts exist.
Risk: golden thrash, which already feeds the 15% tooling bucket. Normalize before diffing. No image goldens in this job.
Measure: mismatches found pre-merge versus post-merge; stale-golden follow-ups (must not rise).

**9. Pre-merge UI review on UI changes only. Split `effort:max` before claim.**
A PR touching `ui/` or `app/` flow is not merge-ready until a non-author has run the flow and attached notes. An `effort:max` issue cannot be claimed until a scout has sliced it into PRs that each carry a pin.
Effect: in this window that is up to ~40% of follow-ups. Treat it as a spike unless the next UI epic repeats it.
Cost: one review per UI PR. No new compute.
Risk: overfitting. Recompute the follow-up rate without that epic before any further UI ceremony. Do not add screenshot rules; those are already mechanical findings.
Measure: follow-ups per UI PR over the next 30, against 0.58 for features overall.

**10. One property test for every command constructor.**
Shared proptest: NaN, ±inf, negative where the domain is positive, zero-length geometry, zero tool radius. The constructor returns a diagnostic and no toolpath. Encodes "validate at creation" (2.5% of findings) and the dwell miss.
Effect: small share, high severity, and the bug stops being re-found per command.
Cost: about a day, plus a spike of real failures.
Risk: clamping values just to go green. Assert a visible error and an empty toolpath.
Measure: property failures per new command; repeat of this finding type in later reviews.

## Stop, or do less

- Stop using raw follow-ups/PR as the health number. Report deferred-defect, regression, and other, separately. Planned slices and new ideas are not a quality target.
- Stop closing a safety-path SHOULD-FIX by filing a sibling issue.
- Stop spending counted rounds on fmt, body text, and decision-file shape. Four counted rounds on one process PR is the smell.
- Stop treating image goldens as proof of behavior.
- Stop merging batches of four that were never compiled as one tree. Until the merge train exists, merge one, or merge only a set `merge-tree` has checked.

## Disagreements

- **Two counted reviews for every touch of `post/` or `gcode/` is too coarse.** A comment-cleaner pays for a second full review; the sibling is what the KG query catches. Keep two reviews for gouge, collision, sim acceptance, and P1. One logic review plus checks 3, 4, and 7 for ordinary post edits.
- **The maintainer gate sits on the wrong layer.** Safety PRs produced 1 of 9 regressions. He is the scarce resource, and 69% of the ready queue is parked on him. Wait on semantic changes to the safety floor, not on every file in it.
- **Merge train, auto-bisect, and catalog images are over-ranked relative to moving existing checks left.** If check 2 works, many of the 6% red post-merge runs never happen, and auto-bisect matters less. Catalog images find problems at release and duplicate goldens. Ship check 2 and the NC diff first.
- **An independent LLM review of NC is the wrong safety control.** Another model saying the program looks fine is false confidence next to the Prime Directive. Prefer parse-back against the intended toolpath plus verified kg facts. A second model may propose discrepancies. It must not be the bit that allows a post.
- **SAME/MECHANICAL/DELTA/NEW CODE is worth having, and a MECHANICAL rebase must not buy another counted review.** That is how you return to 3.3 rounds. Re-run the mechanical gates; spend a reviewer only on DELTA and NEW CODE.
- **`effort:max` at 1.6 follow-ups/PR means the label is used as permission to start.** The coordinator should refuse the claim until the issue is sliced. Do not "review max issues harder."
- **Do not put `cargo-mutants` on the merge gate.** The trial's value is two real gaps, not 86.9%. A blocking score will be gamed by deleting or narrowing tests.

## Q2. Assets

Under-used:

1. **Code KG** — sibling sweep (Q1.3) and changed-symbol → catalog case (Q1.8). The only asset that scales across 30 posts.
2. **Control KG** — dialect gate (Q1.7), not reviewer trivia. Unverified batches stay out of the fail path. The private manual library is the citation for an override.
3. **The 524 typed findings** — mechanical subset becomes the lint catalog; logic subset becomes a per-area checklist injected into the review order ("path selection: T-junction", "sim: non-finite dwell").
4. **Catalog, stored `.nc`, MCP** — a release museum until affected cases run on the PR. Nineteen cases is thin; when they run matters first.
5. **CAM goldens** — toolpath hashes yes, image snapshots no.
6. **Real machines** — off the PR path. One recorded cut per release for each catalog case whose NC hash changed.

New, by value for the effort:

1. **Failure database** from existing findings, keyed by symbol and G-word. Data is already in the PRs. Feeds checks 1, 3, and 7.
2. **Dialect suite from verified facts** for controls you actually post (Fanuc 0i/30i, Haas, LinuxCNC/GRBL, one Heidenhain, one Siemens): word → accept or alarm. Start from words the posts emit.
3. **Checked-in non-finite and degenerate corpus**, the proptest seeds from Q1.10.
4. **Per-case contracts**: normalized NC hash and toolpath hash at a sha. The merge train and the catalog audit need this oracle. The files almost exist.
5. **Real-cut log** (machine, control, case, sha, alarms, pass/fail, photo). Dozens of rows. The only check of the sim against metal. Release cadence.
6. **Path-kernel fuzz** (self-intersections, T-junctions, zero-area pockets) only after those assertions exist. The mutant run already showed where the tests are blind.
7. **Recorded user sessions.** Low value while the user is an agent swarm. A reviewer running the flow beats a session archive.

Do not build a second LLM safety oracle on top of the kg. A fact with a page and a verified bit is the asset. Keep it that way.
