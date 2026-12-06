# Answer: gemini-agy

- Model id: `gemini-4-neon-xhigh`
- Route: agy (Antigravity CLI) `agy -p`, json output
- Time received: 2026-12-06 15:21 UTC

---

## Question 1: Top 10 Highest-Value Shift-Left Changes

*(All process/gate changes below require maintainer approval; safety and clean-room invariants remain intact.)*

1. **Enforce a hard pre-review mechanical gate (`xtask pre-review`) plus workspace Prime-Directive lints**
   - **Mechanism:** Block `coor` from assigning a review slot until a PR passes an automated gate: `cargo fmt --check`, `cargo clippy -- -D warnings` with workspace `unwrap_used`/`expect_used`/`panic` denied (`clippy.toml`: `allow-unwrap/expect/panic-in-tests = true`), PR-body/decision-file/`Process change` schema lint, `Gates` SHA freshness, source-size check, and `cargo check --target wasm32-unknown-unknown` (plus release feature matrix) on touched crates. Remove all mechanical checks from reviewer prompts.
   - **Expected effect:** Eliminates ~27% of review findings, **28% of BLOCKER/SHOULD-FIX review rounds** (~150 rounds per 200 PRs), ~20–25% of agent token burn, and 5 of 9 post-merge regressions (clippy, crate/wasm builds, xtask pin, source budget).
   - **Cost:** 2–3 days build (plus ratcheting existing `unwrap`s via diff-only enforcement first); +30–90s runner time/PR; zero maintainer time.
   - **Risk:** Workers silencing lints with `#[allow(...)]` (block new non-test `allow`s on safety lints in the gate).
   - **Measure:** Share of review rounds with only mechanical findings (28% → <2%); review rounds/PR (3.27 → <2.2).

2. **Risk-tier the maintainer gate (trigger on invariant/floor changes, not file paths)**
   - **Mechanism:** Replace blanket maintainer holds on all `sim`/collision/`post` PRs with a policy-as-code classifier in `coor`. Require maintainer sign-off only when a PR: (a) weakens or alters an existing safety check, refusal, or tolerance, (b) changes posted G-code without a verified `kg` rule and clean catalog/read-back diff, (c) is P1, breaking, adds a dependency, or changes `.github`/process. Strictly additive refusals and verified bug fixes with 2 reviews + zero catalog regressions auto-clear to the merge train.
   - **Expected effect:** Cuts the waiting-on-maintainer backlog (**24 of 35 `merge-ready` PRs**) by ~60–75%, slashing branch staleness and the 3.1% trial-merge compile failures.
   - **Cost:** 1–2 days for diff classifier + process PR; cuts daily maintainer load by >60%.
   - **Risk:** A subtle safety regression slips past under a "bug fix" label. Mitigate with 2 independent reviews, #7 mutation check, and a weekly human audit of 10% of auto-cleared safety PRs.
   - **Measure:** Median hours awaiting maintainer; `merge-ready` backlog (24 → <6); post-merge safety regression rate (must stay ≤ baseline).

3. **Build a cross-post conformance matrix + deterministic `kg`-compiled NC linter (`camcraft-nc-lint`)**
   - **Mechanism:** Compile `verified`-only `kg` facts (`alarm_if`, modal conflicts, required words, comment/decimal syntax) into a deterministic G-code linter citing manual + page. Pair it with a single cross-post test matrix run against **all ~30 posts** (tricky comments, micro-arcs, canned cycles, safe retracts, tool changes, refusals) in pre-review CI. Any post fix must add its pinning case to the shared matrix unless truly single-control.
   - **Expected effect:** Directly hits the **#1 follow-up cause (29% deferred/sibling gaps)** across the 57 safety-path PRs and catches post/dialect defects (part of the 32% logic/safety findings) before draft PR. Complements planned read-back (read-back checks geometry; this checks controller grammar/alarms).
   - **Cost:** 1–2 weeks initial build; 10–30s runner time/PR; zero LLM tokens.
   - **Risk:** Ambiguous KG facts causing noisy false positives (strictly restrict to `verified` facts and allow cited per-control overrides).
   - **Measure:** Sibling-post follow-ups (-70%); post-related BLOCKER findings.

4. **Enforce command validation in Rust's type system + generic MCP/geometry fuzz harness**
   - **Mechanism:** Implement "validate at command creation" structurally: command constructors return `Result<Validated<Cmd>, ValidationError>`, and generators/pathkernel only accept `Validated<Cmd>` (making unvalidated params unrepresentable). Pair with a single `proptest`/fuzz suite iterating all MCP command schemas with `NaN`, `±Inf`, `0`, negatives, extremes, and degenerate geometry, asserting clean `Err` or panic-free/non-gouging output.
   - **Expected effect:** Eliminates the 2.5% "param not validated at creation" findings and catches silent crash/NaN/math defects (like the sim NaN dwell mutant) at author time.
   - **Cost:** 1–2 weeks incremental boundary migration + 2 days harness; ~20s quick-gate runtime.
   - **Risk:** Migration churn (enforce immediately on new commands; migrate legacy crates incrementally) and false confidence if inputs miss geometric degeneracy (pair with Q2's geometry corpus).
   - **Measure:** "Param not validated" findings (2.5% → 0%); crash/NaN bugs caught in CI vs. post-merge.

5. **Generate docs/tables from single sources of truth and ban rule restatement**
   - **Mechanism:** Add `xtask docgen --check` to generate CLI/MCP references, post capability tables, and gate lists from code/schemas. Strip duplicated rule summaries from skill and agent files so rules live once (in `AGENTS.md` or executable code) and skills hold thin links only.
   - **Expected effect:** Attacks **19% of all review findings** (14% stale docs + 5% restated rules) and eliminates multi-round process-PR ping-pong.
   - **Cost:** 4–5 days cleanup + docgen script; <5s CI; significant token savings.
   - **Risk:** Agents overlooking terse linked rules (offset by #1 enforcing mechanical rules automatically).
   - **Measure:** Combined doc-drift + rule-restatement share of findings (19% → <5%).

6. **Require a 1-page pre-code design/UX checkpoint for `feat`, `effort:high|max`, and UI epics**
   - **Mechanism:** Before opening a worktree on `feat`, `effort:high|max`, or multi-PR UI epics, post a ≤1-page contract (state transitions, invariants, UX flow/wireframe, scope boundaries) reviewed by 1 agent (and maintainer for UI epics/architecture). For UI epics, require a vertical-slice UX review on PR #1 before coding PRs #2–#5.
   - **Expected effect:** Directly addresses the worst follow-up multipliers: `effort:max` (1.6 follow-ups/PR vs 0.16 low), `feat` (0.58 vs 0.18 fix), and UI epics (one 5-PR epic caused **41% of all follow-ups**). Target: cut total follow-ups from 0.30 to ~0.16/PR.
   - **Cost:** 15–30 min upfront review per epic/feat; tiny vs. post-merge rework.
   - **Risk:** Bureaucracy creep (strictly exempt `fix` and `effort:low|medium` issues; hard 1-page cap).
   - **Measure:** Follow-ups per `feat` (0.58 → <0.30) and `effort:max` (1.6 → <0.6); post-merge UI UX issues.

7. **Run Code-KG-scoped `cargo-mutants --in-diff` automatically before safety reviews**
   - **Mechanism:** Query the Code KG call graph to map changed symbols in `motion/pathkernel/sim/post/gcode/cl` to the minimal covering test subset (solving `motion`'s 6.5-min test bottleneck). Trigger a bounded (10–15 min, non-blocking) `cargo-mutants --in-diff` run when a safety PR exits draft, posting the top 10 surviving mutants on the PR *before* reviewers start.
   - **Expected effect:** Cuts the **10% missing/weak pinning test** findings and surfaces gouge/math test holes (seen in 2 of 5 trial PRs) before burning reviewer quota.
   - **Cost:** 3–4 days KG-scoping integration; 5–15 min runner CPU/safety PR; zero LLM tokens.
   - **Risk:** Equivalent-mutant noise (cap at 10 survivors in safety functions; allow 1-line dismissal; fall back to crate unit tests if KG mapping is empty).
   - **Measure:** Missing/weak pin findings (10% → <4%); % of safety PRs adding tests from survivor reports.

8. **Automate save-file, cache, and generator schema-fingerprint checks**
   - **Mechanism:** Add a workspace test that computes a structural hash (fields/types/variants via `schemars`/`serde` metadata + version constant) of persisted structs, cache keys, and generator param structs against a checked-in lockfile. Any layout change without a version bump fails the quick gate immediately.
   - **Expected effect:** Eliminates the **5.2%** forgotten-version-bump review findings and prevents silent save/cache corruption.
   - **Cost:** 2 days implementation; <1s CI runtime.
   - **Risk:** Spurious failures on non-serialized refactors (hash only serialized schema definitions).
   - **Measure:** Version-bump review findings (5.2% → 0%).

9. **Split 2-reviewer roles orthogonally and cap sibling-defect deferrals**
   - **Mechanism:** On 2-reviewer PRs (P1 and safety-path), assign distinct mandates in `coor`: **Reviewer A (Safety/Adversarial)** checks geometry, gouge/collision invariants, edge cases, and surviving mutants; **Reviewer B (Conformance/Siblings)** checks KG/manual compliance, Code-KG sibling sites, and test completeness. Ban deferring same-class safety or sibling defects (when ≤5 small files) into backlog issues.
   - **Expected effect:** Cuts deferred-finding follow-ups (29%) by ~40–50% and increases catch rate on the 32% logic/safety defects without adding reviewers.
   - **Cost:** 1–2 days prompt/`coor` update; zero additional tokens.
   - **Risk:** Bloated PRs if sibling sweep hits 20 files (cap in-PR fixes at 5 files; for larger sweeps, auto-spawn an immediate same-milestone epic issue).
   - **Measure:** Deferred-finding share of follow-ups (29% → <15%); post-merge safety escapes.

10. **Enforce hermetic, cross-platform test hygiene and migrate UI tests off brittle pixel goldens**
    - **Mechanism:** Ban hardcoded/shared temp paths via `clippy::disallowed_methods` (require `tempfile::TempDir`), lint raw `/` path strings, add aarch64/Windows/macOS path & golden checks on nightly + platform-touching PRs, and migrate routine UI tests to headless `egui_kittest` accessibility/state assertions rather than full-window pixel diffs.
    - **Expected effect:** Eliminates most of the **15% process/tooling follow-ups** (temp-file races, aarch64/macOS/Windows faults, stale UI goldens).
    - **Cost:** 1 week cleanup + CI matrix setup; modest runner compute.
    - **Risk:** Visual-only rendering regressions missed by semantic UI tests (keep a small curated set of visual goldens strictly for rendering/shader/viewport PRs).
    - **Measure:** Process/tooling follow-up share (15% → <3%); reviewer-encountered pre-existing test failures.

### What to STOP Doing (or Do Less)
- **Stop routing unlinted/uncompiled PRs to review.** Every mechanical round steals scarce agent tokens from real safety review.
- **Stop enforcing prose rules manually and stop duplicating rules in skill files.** If a rule is checkable, compile it into `xtask`; delete repeated text.
- **Stop requiring `docs/decisions/*.md` for routine implementation choices.** Restrict decision files to architectural, user-visible, or safety/clean-room tradeoffs (eliminates most of the 3.4% ADR churn).
- **Stop failing reviews on an arbitrary 400-line file limit** (at minimum exclude `#[cfg(test)]`). Line caps cause artificial splits and gate churn; prefer function-complexity warnings.
- **Stop merging safety/post PRs while deferring known sibling defects** just to keep PR counts high.

### Honest Disagreements with the Current Process & Planned Items
- **The laws & process governance:** Putting 31% of review energy into prose/body/doc/ADR policing while lacking `cargo fmt` and `clippy::unwrap_used` in the quick gate inverts Priority #1 ("safe and clean"). Encode the Prime Directive in the compiler and CI first, Markdown second.
- **The maintainer gate:** Holding every `sim`/`post`/collision PR at 57 PRs/day guarantees either a permanent queue (already 24 PRs) or rubber-stamping—both *worse* for safety than deep human review of actual floor/invariant changes.
- **The review model:** Reviewing giant `feat`/UI stacks one PR at a time after code is written caused 41% of follow-ups from one epic. Shift design/UX review left before code, and split dual reviewers into orthogonal roles instead of running the same generalist checklist twice.
- **Critique & re-ranking of Section 4 (Already planned):**
  1. **Promote to #1–#2:** *Merge train* (essential at 57 PRs/day) and *Posted-program read-back* (shift left into pre-review CI, not post-merge).
  2. **Re-scope *Catalog audit* and *Catalog images per release*:** Checking catalog images *per release* finds regressions hundreds of PRs too late. Run headless catalog audit + sim safety oracle on PRs/merge-train; render images nightly/on visual PRs.
  3. **Rethink *Auto-refresh*:** Eagerly rebasing and delta-reviewing 24 waiting PRs every time `main` advances 50×/day will burn massive runner and agent capacity. Refresh *just-in-time* at merge-train entry (or on conflict only).
  4. **Don't let *Maintainer digest* mask an over-broad gate:** Shrink the gate triggers (#2) first; otherwise a daily digest of 20+ PRs still induces rubber-stamping.
  5. **Keep *Independent NC review* deterministic-first:** Don't add a third LLM prose reviewer; combine read-back + `camcraft-nc-lint` + external open-source control parsers, escalating only flagged anomalies.

---

## Question 2: Under-Used Assets & High-ROI New Assets

### Under-Used Existing Assets (Ranked)

1. **Control Knowledge Graph (`kg`, 136k facts, 98 controls):** Currently passive lookup; it is your strongest deterministic safety oracle. Compile `verified` `alarm_if`, modal-group, parameter-range, and syntax facts into `camcraft-nc-lint` (with manual+page citations) run on every post PR, and auto-generate cross-control conformance matrices (e.g., G83 across 58 controls) to kill sibling-post gaps. Quarantine the one unverified older batch until verified.
2. **Code Knowledge Graph:** Upgrade from search tool to active CI router: (a) map changed symbols to minimal covering tests so `cargo-mutants` and quick gates bypass `motion`'s 6.5-min suite, (b) auto-list sibling trait impls (`impl PostProcessor`, `impl Command`) in PR templates so authors fix siblings upfront, and (c) detect transitive touches to safety sinks or serialized structs automatically.
3. **Example Catalog (~19 cases) + Headless MCP Server:** Shift from release-time artifact to pre-review safety harness. Run KG-selected catalog cases headlessly via MCP + sim collision/gouge checks on every safety PR (exercising the real command boundary), and standardize bug repros as runnable MCP regression scripts.
4. **Structured PR/Review/Follow-up History:** Mine historical `BLOCKER`s by crate/module to inject a 5-bullet, risk-targeted pre-review checklist per touched crate (replacing generic prose), and automate weekly tracking of which findings still recur so they graduate into `xtask` lints.
5. **Real Machines (Tormach-class VMC et al.) & The private manual library:** Use real machines on a fixed weekly cadence (dry-run controller loads + air/wax/aluminum cuts of rotating catalog jobs) to break the clean-room/self-sim echo chamber; use the private manual library to resolve disputed `camcraft-nc-lint` rules and fill missing `kg` facts before touching posts.

### New Data & Assets to Add (Ranked by Value for Effort)

1. **Cross-Post Conformance & Edge-Case Matrix:** One canonical suite of tricky CAM features (escaped comments, micro-arcs, helical ramps, canned cycles, indexed/5-axis retracts, illegal-param refusals) executed across all ~30 posts + `camcraft-nc-lint`. Low effort, permanently prevents single-post fixes from leaving 29 siblings broken.
2. **Adversarial Geometry & Boundary-Parameter Fuzz Corpus:** Committed corpus of pathological CAD/2D inputs (micro-slivers, T-junctions, self-intersecting contours, open shells, zero-area faces, inverted normals) plus `NaN`/`±Inf`/extreme params run continuously under a panic-, timeout-, and gouge-oracle harness. Every wild bug appends a repro case.
3. **External Open-Source Controller Harness + Real-Machine Dry-Run/Cut Corpus:** Pipe posted `.nc` in CI through independent open-source CNC interpreters (LinuxCNC `rs274`/`sai`, GRBL/FluidNC simulators) and maintain a structured corpus of real-machine load/cut results (controller + firmware + `.nc` + exact alarm code or pass/measurement). Catches shared assumptions where Camcraft's post and Camcraft's own read-back parser are identically wrong—while staying 100% clean-room.
4. **Versioned Serialization & Migration Fixture Corpus:** Checked-in historical save files, tool libraries, caches, and MCP payloads across schema versions, tested on every PR to enforce backward compatibility and catch unbumped versions automatically.
5. **Headless UI Interaction Journey Suite (`egui_kittest`):** Scripted end-to-end user flows (import → setup → toolpath → sim → post) asserting UI state and accessibility semantics rather than fragile pixels, preventing multi-PR UI regressions before merge.
6. **Automated Defect-Escape Telemetry Ledger:** Lightweight weekly pipeline (JSONL/SQLite from GitHub + `coor`) linking every follow-up and red `main` back to originating PR, crate, and missed gate so shift-left investments are continuously validated against hard numbers.
