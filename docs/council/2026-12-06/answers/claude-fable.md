# Answer: claude-fable

- Model id: `claude-fable-5-2`
- Route: a fresh Claude Code subagent running on the Fable model, given only brief.md (`claude -p --model claude-fable-5-2` was refused twice for needing approval in the earlier run, so this route was used instead)
- Time received: 2026-12-06 (UTC, during this run)

---

# Shift-left council answer

## Question 1: ten changes, ranked

**1. `cargo xtask preflight` as a required check before a review slot can be taken**
- **Mechanism:** One command and one CI check: `cargo fmt --check`, clippy `-D warnings` on touched crates, workspace lints denying `unwrap_used/expect_used/panic` outside tests, PR-body lint (Agent, Changelog, Gates sha equals head, Not-exercised, Process-change lines), decision-file lint, 400-line and source-size budgets, test-binary placement, UI screenshots present. The broker refuses a review slot on a red preflight. The tool also generates the Gates table, so it is never hand-written.
- **Effect:** Removes about 27% of findings (~140 of 524) and the 38 of 134 review rounds that were mechanical-only. Also removes the clippy and size-budget post-merge reds.
- **Cost:** 2-4 agent-days; a few minutes of clippy per PR with sccache; one-time unwrap cleanup.
- **Risk:** Lint appeasement (`allow` attributes, trivial decision files); a green preflight read as "reviewed". Count new `allow`s in the diff as a finding.
- **Measure:** Mechanical-finding share (target under 5%); review rounds per PR (3.3 today).

**2. Gate parity: every post-merge step runs pre-merge on the combined tree**
- **Mechanism:** The planned merge train and auto-refresh must build PR plus current main with the same step list as post-merge, including the release-only wasm build, xtask pins and all crates. A parity test fails if the post-merge gate has a step the train lacks. Trial-merge compile also runs at PR open, not only at review.
- **Effect:** 7 of 9 regressions (about 12% of follow-ups) go to near zero; red main falls from 6% to under 1%; the 3.1% "trial merge does not compile" findings disappear.
- **Cost:** Mostly already planned; about 23 min of runner time per train batch.
- **Risk:** Runner queue becomes the bottleneck; flaky tests stall the train (see 10).
- **Measure:** Red post-merge rate; regressions per 100 PRs.

**3. Independent safety oracles on every toolpath the tests produce**
- **Mechanism:** A deliberately simple checker that shares no code with pathkernel or sim (brute-force sampled tool-against-model distance, rapid-into-stock, plunge outside a declared entry, feed or dwell NaN or negative). It runs on every toolpath from unit tests, goldens, the catalog and a parameter fuzzer driven through MCP. Fuzzer assertion: no panic, and either a diagnostic or an oracle-clean path. A schema test fails any numeric command field with no declared range.
- **Effect:** Targets the largest class (32% logic/safety findings), the 2.5% validation findings and the 12% post-merge edge cases. I would guess 20-30% of the logic class is caught before review.
- **Cost:** 1-2 agent-weeks; 5-10 min of gate time, bounded by sampling.
- **Risk:** False confidence from coarse sampling, so state the tolerance. Common-mode error if agents "reuse" kernel code, so forbid that dependency in `Cargo.toml`.
- **Measure:** Logic BLOCKERs per safety PR; oracle catches logged before review.

**4. Evidence-based maintainer gate: "output-neutral" proof**
- **Mechanism:** For safety-floor PRs, the runner posts the whole catalog and all post goldens on base and head. If the NC is byte-identical and sim results are identical, the PR is labelled `output-neutral` and merges on two reviews without the maintainer's word. Otherwise the NC diff, with kg citations, goes into the planned digest. This loosens a rule and needs his confirmation.
- **Effect:** The queue of 24 of 35 waiting on the maintainer probably falls by half or more; his time goes to PRs that change output.
- **Cost:** 3-5 agent-days plus the catalog expansion in Q2.
- **Risk:** Neutrality is only as good as coverage. Require in-diff mutation (8) to show the changed lines are exercised before the label applies.
- **Measure:** PRs waiting on the maintainer; median wait; escaped defects in neutral PRs (must be zero).

**5. Post conformance matrix (kills sibling defects)**
- **Mechanism:** Table-driven tests run every one of the ~30 posts through the same behavioural cases (comment cleaning, block numbering, modal resets, canned-cycle cancel, tool change, program end). A fix in one post adds a row that all posts must pass or explicitly waive with a citation. The PR body gains a "Siblings" line filled by a code-graph query.
- **Effect:** Removes most of the sibling part of the 29% deferred class, the dominant follow-up for safety-path PRs.
- **Cost:** About one agent-week; cheap to run.
- **Risk:** Forcing uniformity where controls really differ; a waiver must cite a kg fact.
- **Measure:** Sibling follow-ups per 100 safety PRs.

**6. Deferral rule: no BLOCKER deferred; a deferred SHOULD-FIX leaves a test behind**
- **Mechanism:** A deferred finding must land in the same PR as an `#[ignore = "issue N"]` pinning test or a visible refusal, and the follow-up issue is leased to the same worker. On safety paths a BLOCKER is fixed or the PR does not merge.
- **Effect:** Deferred-finding follow-ups (29%, the largest cause) roughly halve, and the remainder are recorded in code.
- **Cost:** Process text only; slightly longer PRs.
- **Risk:** Larger PRs and more rounds; reviewers downgrading BLOCKERs to dodge the rule. Audit by sampling.
- **Measure:** Deferred follow-ups per PR; age of ignored tests.

**7. Plan review before code for `feat` and `effort:max`; UX review on the first PR of a stack**
- **Mechanism:** Before a claim on effort:max or any feat, a short acceptance sheet goes in the issue (slices, an MCP scenario per slice, refusal cases, UI screens) and is reviewed once. Max issues must be sliced. The UI/UX review happens on slice 1 with screenshots, never after the stack merges.
- **Effect:** feat 0.58 and max 1.6 follow-ups per PR move toward the fix rate; the single late review that produced 25% of all follow-ups becomes pre-merge findings.
- **Cost:** One extra light review per feature; no build.
- **Risk:** Ceremony on small features, so exempt feat PRs under about 150 lines.
- **Measure:** Follow-ups per feat PR; share caused by "new idea" and "scope split".

**8. Bounded mutation step on safety PRs**
- **Mechanism:** As the trial concluded (15 min, in-diff, narrowed tests, on a runner), with one change: survivors are posted to the PR before review and the author must kill each or mark it equivalent. It blocks only for functions tagged as gouge or collision checks.
- **Effect:** Moves the 10% missing-pin findings ahead of review; found real gaps in 2 of 5 trial PRs.
- **Cost:** 15 runner-minutes per safety PR; small build.
- **Risk:** Equivalent-mutant noise; the motion crate needs test narrowing first.
- **Measure:** Survivors per PR; "weak pin" review findings.

**9. Generate what goes stale; hash what must be bumped**
- **Mechanism:** `xtask docs-gen --check` generates the MCP tool table, DTO shapes, gate lists and post list from code. A schema hash test for save-file, cache and generator formats fails when the hash changes without a version bump. Skills link to AGENTS.md sections instead of restating them, enforced by a duplicate-text lint.
- **Effect:** Most of the 14% stale-docs, 5.2% version-bump and 5% restated-rule findings.
- **Cost:** About one agent-week.
- **Risk:** Generated docs can be accurate but hard to read; prose still needs review.
- **Measure:** Share of those three finding types.

**10. Nightly platform matrix and flake quarantine**
- **Mechanism:** aarch64, macOS and Windows runners run the full suite nightly. Failures file one deduplicated issue. Known-flaky tests go on a quarantine list with an owner and expiry, so reviewers stop rediscovering them.
- **Effect:** The 15% process/tooling follow-ups; fewer false reds on the train.
- **Cost:** Runner time; low build.
- **Risk:** The quarantine becomes a graveyard; expire entries at 14 days.
- **Measure:** Tooling follow-ups; quarantine size and age.

### Stop, or do less

- Stop spending counted review rounds on mechanical findings; a reviewer who meets one returns the PR to preflight.
- Stop hand-written record lines that a tool can generate. About 12% of findings are defects in the process record itself.
- Stop UX reviews after a stack has merged.
- Stop restating laws in skill and agent files.
- Stop the fixed batch-of-four limit once the train exists; batch size should follow the measured red rate.
- Do fewer single-PR effort:max issues.
- Do less auto-bisect work. With gate parity it is rarely needed, so rank it below the train.
- Rank catalog images low. They are a release artefact, not defect discovery. Posted-program read-back should be first among the planned items.

### Where I disagree

- **The maintainer gate is defined by path, not by evidence.** With 24 of 35 PRs waiting, law 4 (few interruptions) is already broken, and a human skimming 24 diffs is weaker safety than an output diff. Gate on changed output.
- **Two reviews are not two independent reviews.** Same-vendor models reading the same diff share blind spots. For safety paths, the second review should be from a different vendor and a different method: an adversarial attempt to break the change through MCP, not a second diff read.
- **Review is being used as the first test.** 236 BLOCKERs across 113 PRs is about two per PR. Given token budgets, 3.3 rounds per PR is the true cost centre; cheap machine checks should precede expensive tokens.
- **"No self-made rules" plus multi-round process review makes process repair slow** (one process PR needed four rounds). Mechanical tightenings (a new lint, a new gate step) should need one review and no maintainer word; only loosenings need him.
- **The digest treats the symptom.** It is useful, but it does not reduce the number of decisions; item 4 does.
- **Independent NC review must be executable** (see Q2), not another LLM reading G-code.

## Question 2

### Under-used assets, ranked

1. **Control kg: a dialect lint and test generator.** For each post and catalog case, check each posted block against verified facts for the target control: modal-group conflicts, required addresses (for example G83 `Q`), and format limits. Turn `alarm_if` predicates into negative tests ("the post must never emit this"). Failures carry the manual citation. Exclude the unverified set, and treat a hit as a finding to review, since the facts were extracted by an LLM. This is the mechanical core of the planned NC review.
2. **History: a regression and reviewer benchmark.** Convert each historical logic BLOCKER into a replayable case. Mine checklists per crate from the top findings and inject them into worker prompts before coding. Route reviews by measured catch rate per model.
3. **Example catalog: a matrix with metamorphic tests.** The 19 cases are too few to support neutrality claims. Expand to case by post, and add metamorphic checks: translate, rotate or mirror the model and expect the transformed toolpath; a tighter tolerance must never add a gouge; a larger stock allowance must never cut deeper.
4. **Code kg: sibling queries and impact-based selection.** It fills the "Siblings" line, lists callers of a changed safety function, and chooses which tests and mutation targets to run.
5. **MCP server: fuzz and adversarial-review harness** (items 3 and the second review above).
6. **Real machines: a scheduled air-cut or wax-cut of the catalog per release**, allowed only after read-back and the dialect lint pass.
7. **The private manual library: citations** in post diagnostics and waivers.

### New assets, ranked by value for effort

1. **Executable control oracles.** Open-source interpreters (the LinuxCNC standalone rs274 interpreter, GRBL and FluidNC simulators) run in CI: post, interpret, compare the resulting motion with the CL toolpath. This gives real ground truth for several dialects at a few days' effort, and it is clean-room safe because they are controls, not the CAM product.
2. **Failure database.** Every gouge, crash and bypassed refusal is stored as a minimal MCP script with a class tag and replayed in the gate. It also seeds the reviewer benchmark.
3. **Dialect test suite.** Golden blocks per control with kg citations, starting with the eight most-used controls rather than all 98.
4. **Fuzz corpora.** Degenerate geometry (zero-area faces, self-touching loops, T-junctions, tiny arcs) and parameter extremes, with minimised crashes kept.
5. **Seeded-defect set.** Past bugs re-injected to measure what review and mutation actually catch; this counters false confidence.
6. **Real-machine results corpus.** Program, control, alarms and measured dimensions per cut. It is small, but it is the only check on both the kg and the posts.
7. **Recorded sessions.** MCP transcripts now, opt-in UI sessions later. Lowest rank: few users and a privacy cost.
