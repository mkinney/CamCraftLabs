# Answer: deepseek

- Model id: `deepseek-v4-pro`
- Route: DeepSeek API (chat completions), authenticated API call
- Time received: 2026-12-06 15:21 UTC
- Finish: stop; tokens in/out: 3089/13295

---

## Question 1: 10 highest-value shift-left changes

**[process]** means requires maintainer approval under current process.

### Ranked changes

1. **Pre-review mechanical gate (fmt, clippy, trial merge, PR-body lint)**  
   **Mechanism:** On draft PR open/update, a bot runs `cargo fmt --check`, `cargo clippy -D warnings` on touched crates/all targets, trial-merges with current main, and validates PR body lines, Gates table, decision-file presence, process-change lines, file-size limits, and new-test-binary placement. It blocks `merge-ready` until green.  
   **Expected effect:** Eliminates the ~27% of findings that are mechanical, converts most of the 38/134 review rounds that had only mechanical blockers into zero-round passes, and removes several post-merge red causes (compile conflict, clippy dead code).  
   **Cost:** Moderate build; 2–5 min/PR compute.  
   **Risk:** False positives create noise. Needs allowlists and clear ownership.  
   **Measure:** Mechanical-finding share, review-round count, post-merge red by type.

2. **Bounded mutation testing for safety-path PRs**  
   **Mechanism:** On PRs touching motion/pathkernel/sim/post/gcode/cl/posts, run `cargo-mutants --in-diff` with a 15-minute cap and narrowed tests. Live mutants are posted to the reviewer as SHOULD-FIX evidence, not auto-merge blockers.  
   **Expected effect:** Catches missing pinning tests and logic gaps like the T-junction projection bug and NaN dwell guard found in the trial. Would reduce the 10% missing-pin findings and some of the 32% logic/safety findings.  
   **Cost:** Low build; 2–15 min runner per safety PR.  
   **Risk:** False confidence if timeouts miss mutants. Keep non-blocking.  
   **Measure:** Live-mutant rate on safety diffs, defects found before review, post-merge misses.

3. **Move catalog audit and posted-program read-back to the PR gate**  
   **Mechanism:** For PRs touching path/sim/post/gcode/cl/posts, the quick gate runs relevant example-catalog cases via MCP, diffs `.nc`, toolpath, and image goldens, then parses posted NC back and compares intended vs parsed toolpath. Unexpected diffs block; expected diffs require golden update in the PR. This re-ranks already-planned catalog audit/read-back from release-time to merge-time.  
   **Expected effect:** Catches wrong passes, post logic defects, and output regressions before review/merge; directly attacks the 32% logic/safety finding share.  
   **Cost:** 5–20 min per relevant PR; golden maintenance.  
   **Risk:** Golden rot causing churn; benign output changes need a clear expected-diff process.  
   **Measure:** Catalog/read-back failures caught pre-merge, golden noise rate.

4. **Control-KG dialect linter for generated NC**  
   **Mechanism:** Add an `nc-lint` tool that parses generated NC and queries the control KG for each word/canned cycle against the target control. Flags illegal/unsupported/alarm-prone combinations with manual/page citations. For changed posts, run on catalog output; block merge if flagged unless the code adds an explicit diagnostic or the fact is shown control-specific.  
   **Expected effect:** Uses the under-used 136k facts to catch post dialect defects pre-review, especially in sibling posts and less-common controls.  
   **Cost:** Medium build; low per-query cost.  
   **Risk:** KG incompleteness/errors cause false positives; needs evidence-based override.  
   **Measure:** Flags per 100 NC programs, true positives, false-positive overturn rate.

5. **Sibling defect scanner using code KG and history**  
   **Mechanism:** When a review finds a defect in a post/generator/safety check, a bot searches the code KG and past fixes for the same pattern in sibling posts/crates. The PR gets a “siblings to fix” section. For safety path, merge is blocked if a sibling defect remains unless explicitly excluded with reason.  
   **Expected effect:** Reduces the 29% of follow-ups caused by deferred/sibling gaps; safety-post follow-ups are disproportionately this type. Could cut this cause in half.  
   **Cost:** Medium build; manual triage.  
   **Risk:** Overmatching different controls; needs agent confirmation.  
   **Measure:** Sibling follow-up issues per defect, coverage of sibling scan.

6. **Deny unwrap/expect/panic in safety crates**  
   **Mechanism:** Add crate-level `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::panicking_unwrap, clippy::unreachable, clippy::todo)]` to motion/pathkernel/sim/post/gcode/cl/posts. Tests use per-module allows.  
   **Expected effect:** Mechanically enforces the Prime Directive instead of relying on review. Removes bypassed refusal/panic paths before they reach review.  
   **Cost:** Upfront cleanup can be high; phase by crate.  
   **Risk:** People may replace unwrap with silent bad defaults. Needs review insistence on diagnostic error handling.  
   **Measure:** Count of unwrap/expect/panic in safety crates; new occurrences.

7. **Proptest for command constructors and numeric edge cases**  
   **Mechanism:** Add property tests for public command constructors and sim/toolpath functions: invalid values must return a clean diagnostic, no panic, no negative/NaN dwell, no non-finite projection. Run in quick gate for touched crates.  
   **Expected effect:** Reduces the 2.5% param-validation findings and some of the 12% after-merge edge cases.  
   **Cost:** Medium; can be phased.  
   **Risk:** Flaky/slow tests; property tests do not prove all constraints.  
   **Measure:** Property failures tied to real bugs; constructor coverage.

8. **Schema/format version checkpoint**  
   **Mechanism:** For serialized save/cache/generator/post schemas, CI compares stable hash/fixtures and fails if the shape changes without a version bump in the PR and changelog.  
   **Expected effect:** Eliminates the 5.2% “version not bumped” findings.  
   **Cost:** Medium; stable hashing is tricky.  
   **Risk:** Noisy version bumps; missed migration still possible.  
   **Measure:** Missing-version-bump findings over time.

9. **[process] No-deferral rule for safety findings**  
   **Mechanism:** On safety-path PRs, BLOCKER/SHOULD-FIX cannot be converted into a follow-up issue. Fix in the same PR, split the PR, or close it; deferral requires maintainer approval.  
   **Expected effect:** Directly reduces the 29% follow-ups from deferred findings, especially on the 57 safety PRs where that is the main follow-up cause.  
   **Cost:** Process change; may slow some large work.  
   **Risk:** Can bloat PRs. Allow “fix sibling in same merge train” as a bounded exception.  
   **Measure:** Percent safety findings deferred.

10. **Release/platform smoke in PR gate for affected crates**  
    **Mechanism:** For PRs touching UI/build/xtask/cfg-sensitive code, run release/wasm/all-targets/source-size/crate-build checks before merge. Non-blocking initially, then blocking after allowlist stabilizes.  
    **Expected effect:** Cuts the 15% regression follow-ups; most regressions were post-merge gate failures of exactly these kinds.  
    **Cost:** 5–15 min per affected PR.  
    **Risk:** Rare environment false failures; start non-blocking.  
    **Measure:** Post-merge red rate by category.

### What I would STOP or do less

- **Stop deferring safety review findings as follow-up issues.** It converts merge pressure into permanent backlog and future rework.
- **Stop spending counted review rounds on mechanical checks.** Automate them and make review about logic, safety, and unmet requirements.
- **Stop running clippy only in batch/release gates.** It is already known to find real breakage; run it before review.
- **Do less stacked UI/epic merging without slice-level review.** The 5-PR UI epic produced 41% of follow-ups; do UI/UX review on the first slice or before the stack merges.
- **Do less `effort:max` work in one PR.** Max PRs produce 1.6 follow-ups per PR; split even if it costs more PR count.

### Honest disagreements with current process

- **Quick gate omitting clippy/fmt is not defensible** given the data. It is one of the cheapest left-shifts available.
- **The Prime Directive bans unwrap/expect/panic but the workspace does not deny them.** This is a rule/enforcement mismatch. Enforce by lint, not review memory.
- **Two counted reviews for safety-path PRs are less effective than one review plus automated catalog/golden/read-back/mutation/dialect signals.** Keep two reviews only where automated signals are unavailable or red.
- **The maintainer gate for any posted G-code change is too coarse.** A formatting-only post change with identical catalog output and a clean read-back/dialect linter should not need the same maintainer approval as a change to collision checking. Risk-class the gate.
- **Batch-of-four merging is overcautious once pre-merge trial merge and platform smoke exist.** Batch size should be risk-based, not fixed.
- **Forcing a separate decision file for every unattended choice creates ritual documents.** Minor choices should be recordable in a PR-body table; reserve decision files for user-visible or safety-relevant choices.

## Question 2: Under-used assets and new data

### Under-used assets, ranked

1. **Control knowledge graph:** Use it for the dialect linter in Q1 #4, for per-control minimal test generation, and for evidence in post-processor reviews.
2. **Example catalog:** Use pre-merge as golden/read-back regression suite, not release-only. Make it the default safety net for path/post PRs.
3. **Code knowledge graph:** Use for sibling scanning, impact analysis when a safety function changes, and reviewer routing based on changed modules.
4. **Structured review/follow-up history:** Build a simple risk scorer: feat vs fix, effort, crates touched, UI/max flags. Use it to allocate second review or automated gates.
5. **Manuals library:** Ground the dialect linter, resolve KG fact disputes, and attach page citations to NC warnings.
6. **Real machines:** Use scheduled real-cut validation of catalog cases as truth data for sim/post, rather than as occasional manual checks.

### New data/assets ranked by value for effort

1. **Dialect test suite generated from the KG:** Per control, per word/canned cycle, a minimal G-code block plus expected legal/alarm/unsupported status. Cheap to generate and directly feeds post tests and the linter.
2. **Real-machine cut-result database:** NC hash, control, machine, tool, material, expected vs actual geometry, tolerance, finish, photo. High value but costly; start small with one machine and catalog cases.
3. **Failure-pattern corpus:** Fingerprinted code snippets from BLOCKER/SHOULD-FIX/follow-ups, such as sibling G-code comment handling, missing clone, negative dwell. Feeds sibling scanner and lint.
4. **Fuzz corpus and saved shrink cases:** Minified numeric/geometry inputs for motion/pathkernel/sim/post from proptest and cargo-fuzz. Store in-repo and replay in quick gate.
5. **Mutation baseline/allowlist:** Per-crate mutant runtimes and known surviving mutants to optimize future mutation budgets without re-reviewing known gaps.
6. **Recorded MCP reproduction scripts:** Exact MCP commands/outputs for each bug as replayable regression scripts. Lower effort, useful for pinning tests.
