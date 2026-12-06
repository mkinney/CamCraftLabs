# Answer: openrouter-google

- Model id: `google/gemini-4-carbon`
- Route: OpenRouter chat completions (requested `google/gemini-4-carbon`)
- Time received: 2026-12-06 15:20 UTC
- Finish: stop; tokens in/out: 3161/6924

---

### Question 1: Top 10 Shift-Left Changes

*(Note: All process, lint, and gate changes below require `Process change: yes` PRs and maintainer confirmation where rules change.)*

**1. Hardened Deterministic Pre-Review Gate (`xtask pre-pr` + Workspace Lints)**
- **Mechanism:** Block `coor` from leasing a review slot unless the head SHA passes an expanded `xtask pre-pr`: workspace `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]` (exempting `#[cfg(test)]`), `cargo fmt --check`, `clippy -D warnings` on touched crates, 400-line/provenance-comment check, PR body/decision-file/process-header schema lint, and an in-memory `git merge-tree` + `cargo check` against `origin/main`.
- **Expected effect:** Eliminates ~27% of all review findings, eliminates the 28% of review rounds (38/134) that had *only* mechanical findings, and prevents most of the 15% post-merge regressions.
- **Cost:** 2–3 days build; +60–90s local compute per PR; saves ~25% of reviewer agent agent tokens.
- **Risk:** Slower local iteration if clippy rebuilds too much (mitigate via shared `sccache`). Zero safety downside.
- **How to measure:** Mechanical findings drop from 27% to <2%; review rounds per PR drop from 3.27 (576/176) toward ~2.1.

**2. Invariant-Based Narrowing of the Maintainer Safety-Floor Gate**
- **Mechanism:** Today, *any* touch to sim, collision, or posted G-code blocks on the maintainer (stranding 24 of 35 `merge-ready` PRs). Split "safety-floor" into two tiers via automated diff classification: PRs that *strictly tighten* safety (add a refusal/diagnostic) or refactor internals with **zero delta** across catalog `.nc` outputs, Posted-Program Read-Back (planned), and sim gouge checks merge on two independent agent reviews. Maintainer sign-off is reserved for *changed* G-code semantics, *relaxed* checks/tolerances, P1s, deps/scripts, and loosened rules.
- **Expected effect:** Cuts the maintainer queue (69% of `merge-ready`) by ~60%, slashing branch staleness and semantic merge conflicts.
- **Cost:** 3 days to wire golden/read-back diff classifiers into `coor`; negative ongoing maintainer time.
- **Risk:** False equivalence if catalog coverage is thin—mitigate by requiring maintainer review whenever touched code lacks catalog coverage.
- **How to measure:** Median wait time in `merge-ready` and % of PRs requiring `ASK:` maintainer unblocking.

**3. Automated Sibling-Sweep via the Code Knowledge Graph**
- **Mechanism:** Before review, `xtask sibling-scan` queries the Code KG for functions/modules sharing call signatures, AST patterns, or trait impls across the ~30 posts and 14 crates. The worker agent must either fix matching siblings in the same PR or record why each flagged sibling is exempt in the PR body.
- **Expected effect:** Halves the #1 follow-up cause (29% deferred/sibling gaps).
- **Cost:** 2–3 days build; ~5s query + modest worker tokens when siblings match.
- **Risk:** Ballooning PR size on 30-post fixes; cap auto-bundling and escalate wide refactors to dedicated mechanical PRs.
- **How to measure:** Follow-up issues tagged `sibling-gap` per 100 PRs.

**4. Pre-Review Narrowed Mutation Runner for Safety Crates**
- **Mechanism:** Move `cargo-mutants --in-diff` *left of agent review* as an automated 10-minute runner job triggered when a draft PR opens on safety crates. Use the Code KG to map changed functions to specific `nextest` filters (solving `motion`’s 6.5m baseline). Surviving viable mutants are posted directly back to the **worker** agent to add pinning tests *before* a reviewer is leased.
- **Expected effect:** Catches ~80% of the 10% "missing/weak pinning test" findings and surfaces silent gouge math bugs (like the T-junction defect) before review.
- **Cost:** 2 days build; ~8 min self-hosted runner CPU per safety PR; saves high-tier reviewer tokens.
- **Risk:** Equivalent mutants wasting worker loops—cap worker retries at 1 and allow documented `mutants::skip` verified by reviewers.
- **How to measure:** Mutation catch rate on safety PRs (baseline 86.9% -> >95%) and reviewer "weak test" BLOCKERs.

**5. Control-KG Static NC Verifier in Quick Gate**
- **Mechanism:** Compile verified `alarm_if`, modal-group conflicts, and unsupported-word predicates from the 136k-fact Control KG into a fast Rust verifier (`camcraft-nc-lint`). Run it in the quick gate against every generated `.nc` test snapshot and catalog output for its target control.
- **Expected effect:** Shifts dialect/post logic bugs (a major slice of the 32% logic/safety findings) to sub-second deterministic failure.
- **Cost:** 4–5 days build; <2s runtime in quick gate.
- **Risk:** False confidence if unverified KG facts slip in—hard-filter to `verified` facts only.
- **How to measure:** Post-processor logic BLOCKERs in review and post-merge dialect bugs.

**6. Pre-Code Spec & UI Snapshot Gate for `feat` / `effort:max` Work**
- **Mechanism:** `feat` PRs create 3.2x more follow-ups than `fix` PRs (0.58 vs 0.18), `effort:max` creates 1.6/PR, and *one* UI epic reviewed post-merge caused 41% of all follow-ups. Require `effort:max` and multi-PR UI epics to merge a 1-page spec + MCP command schema + ASCII/egui layout mockup (reviewed once) *before* implementation leases issue, and require headless `egui_kittest` screenshot diffs on every UI PR.
- **Expected effect:** Cuts overall repo follow-up issues by 25–35%.
- **Cost:** 2 days for headless egui harness; shifts 1 review round earlier with net-negative rework tokens.
- **Risk:** Over-specifying exploratory UI; keep specs under 100 lines.
- **How to measure:** Follow-ups per `feat` PR (<0.25) and per UI epic.

**7. Constructor Property-Testing (`proptest`) for Command Validation**
- **Mechanism:** Enforce the Prime Directive rule ("Validate parameters when the command is created, not in the generator") mechanically. Auto-run a `proptest` harness over every registered MCP/UI command struct injecting `NaN`, `Inf`, `0.0`, negative dimensions, and inverted bounds: assert either clean `Err` at creation or panic-free/error-free generator execution.
- **Expected effect:** Eliminates the 2.5% param-validation review findings and cuts the 12% post-merge edge-case issues by half.
- **Cost:** 3 days to add trait-driven fuzzing across commands; +15s in quick gate.
- **Risk:** Over-zealous bounds rejecting valid exotic tooling (e.g., negative stock-to-leave for spark gaps unless explicitly typed).
- **How to measure:** Generator-stage panics/diagnostics vs creation-stage rejections; edge-case follow-up share.

**8. Structural Hash Sentinel for Save-File/Cache/Generator Versions**
- **Mechanism:** Derive a structural schema/AST hash test (via `schemars` or `insta`) on all persisted structs and generator signatures. Fail `cargo test` if a field/type changes without bumping the paired `VERSION` constant and adding a migration test.
- **Expected effect:** Eliminates the 5.2% "version not bumped" review findings completely.
- **Cost:** 1 day build; <1s test time.
- **Risk:** Noise during multi-commit drafts (fine—only blocks `pre-pr`).
- **How to measure:** Version-bump review findings drop to 0%.

**9. Doc-Symbol & Rule-Deduplication Linter**
- **Mechanism:** Add an `xtask doc-lint` checking that backticked Rust paths, CLI flags, and MCP tool names in `.md` files resolve in the Code KG / MCP schema, and flagging high n-gram overlap against `AGENTS.md` to stop skill/process files from restating laws.
- **Expected effect:** Cuts the 14% stale-docs and 5% rule-restatement findings (~19% combined) by more than half.
- **Cost:** 1–2 days build; <2s runtime.
- **Risk:** False positives on prose code snippets (use fenced/annotated opt-outs).
- **How to measure:** Share of review findings on stale docs/process text (<7%).

**10. Hermetic Test Lint & Runner Platform Matrix in Merge Train**
- **Mechanism:** 15% of follow-ups are reviewers hitting pre-existing macOS/aarch64/Windows/temp-file faults. Ban `std::env::temp_dir` and string path concatenation via clippy `disallowed_methods` (require `tempfile::TempDir` and `PathBuf`), and run cross-target (`wasm32`, Windows/macOS check) inside the planned Merge Train so reviewers work against a verified multi-platform baseline.
- **Expected effect:** Cuts the 15% tooling/platform follow-up bucket by ~70%.
- **Cost:** 2 days lint + CI wiring; +3–5 min on Merge Train runners.
- **Risk:** Longer Merge Train latency if runners saturate.
- **How to measure:** Process/tooling follow-up share (<5%) and post-merge gate red rate (<1%).

---

### What to STOP Doing & Honest Disagreements

**STOP doing:**
1. **Stop "defer to a new issue and merge anyway" for SHOULD-FIX and local sibling bugs (29% of follow-ups).** Context is already loaded in the worker's prompt; filing an issue pays full scout + lease + review + merge overhead a second time. Fix in-PR unless touching >5 files outside scope.
2. **Stop leasing reviewer agents on un-linted, un-merged-with-main branches.** Burning scarce token budgets on `rustfmt`, missing PR headers, and non-compiling branches is pure waste.
3. **Stop merging blind 4-PR batches (`xtask merge-plan`) against post-merge testing.** Semantic conflicts between green PRs caused 7 of 9 regressions and a 6% red `main` rate (23m lockouts). Ship the **Merge Train** immediately.

**Where I disagree with current laws & planned items:**
1. **Disagree with the planned Daily Maintainer Digest.** At ~57 PRs/day, batching approvals into a 24-hour bottleneck stalls dependent work, explodes merge-conflict surface, and induces human rubber-stamp fatigue on a wall of 25 diffs. Fix *what* needs human review (#2 above), and deliver a tiny stream (3–5 truly high-risk decisions/day) async.
2. **Disagree with eager "Auto-refresh" whenever `main` moves.** Merging `main` and re-running gates across 35 open PRs 50 times a day will melt your runners and burn tokens classifying diffs. Only refresh a branch if `git merge-tree` detects an actual conflict, and let the **Merge Train** test the combined tree right before merge. (Likewise, standalone **Auto-bisect** of `main` drops sharply in priority once the Merge Train bisects *pre-merge*.)
3. **Disagree with checklist-style second reviews on safety PRs.** Two LLMs reading the same diff with the same checklist share blind spots. Make the second review on safety PRs an **adversarial MCP red-team**: give the second agent *only* the issue description, Prime Directive, and headless MCP server—tasked solely with crafting geometry/parameters that break or gouge the branch.
4. **Disagree with enforcing Law #1 via prose.** "No `unwrap/expect/panic`" in `AGENTS.md` without workspace `clippy` denies is asking stochastic models to play compiler.

---

### Question 2: Under-Used Assets & Highest-Value New Assets

#### Under-Used Existing Assets (Ranked)
1. **Control Knowledge Graph (136k facts) + the private manual library:** Having 98 controls mapped with `alarm_if` predicates—yet still catching post bugs in human/agent review—is a massive missed opportunity. First, run your dual-model verifier against the PDFs in the private manual library to **clean or quarantine the one unverified legacy batch**. Then turn the KG from passive lookup into active test generation and the static NC linter (#5 above).
2. **Code Knowledge Graph:** Currently under-leveraged for CI speed and completeness. Use its call/symbol graph for **impact-based test narrowing** (unlocking fast `motion` gates and `--in-diff` mutation runs) and automated **sibling-defect detection** across the 30 posts.
3. **Structured PR & Review History (524 tagged findings):** Mine the 236 historical `BLOCKER`s by crate (`pathkernel`, `sim`, `post`) to extract recurring bug archetypes into **crate-specific 10-line reviewer prompts** and custom `ast-grep` rules—far sharper than generic global instructions.
4. **Example Catalog (19 cases) + Headless MCP:** 19 cases tested against single default posts leaves most of your 30 posts unexercised. Run a **19 cases × compatible posts matrix** headlessly in the Merge Train, paired with your planned Posted-Program Read-Back and voxel gouge check.
5. **Real CNC Machines:** Use them systematically as a **release-candidate hardware gate** on standard multi-feature aluminum/wax test coupons rather than ad-hoc cuts.

#### New Data & Assets to Add (Ranked by Value / Effort)
1. **Degenerate & Adversarial Geometry Corpus (Very High Value / Low Effort):** A versioned fixture suite of CAM nightmares—non-manifold STL/STEP meshes, zero-area sliver faces, self-intersecting 2D contours, T-junction islands, micro-steps below `f64` tolerance, and tool diameter == slot width. Run every generator against it asserting the Prime Directive: zero panics, zero gouges in `sim`, clean diagnostic refusals.
2. **KG-Derived Control Dialect State-Machine Suite (High Value / Medium Effort):** Synthesize lightweight modal state-machine emulators per control family from your verified Control KG (tracking modal groups, `G83` peck/retract `G98/G99` rules, `G41/G42` cutter-comp lead-in laws, rotary wrap signs) plus open-source `LinuxCNC`/`grbl` parsers. *(Clean-room safe: derived strictly from public control manuals in the private manual library, never commercial CAM posts.)*
3. **"Near-Miss & Gouge" Regression Vault (High Value / Low Effort):** Convert every historical safety BLOCKER, surviving mutant (like the T-junction projection bug and NaN dwell), and failed real cut into a permanent, minimal headless MCP reproduction script that every `pathkernel`/`motion`/`sim` PR must pass.
4. **Machine-Verified Quirk Ledger Feeding the Control KG (Medium-High Value / Medium Effort):** Real CNC firmware frequently contradicts its own manual. When hardware owners run physical test cuts, log controller alarms, arc-tolerance chokes, and Canned Cycle quirks into a structured ledger tagged `verified: hardware_cut` that overrides manual-derived facts in the Control KG.
5. **Deterministic ECS/UI Command Flight Recorder & Shrinker (Medium Value / Medium Effort):** Record UI and MCP sessions as serializable Flecs command logs. When a UI test fails or an agent hits a bug, replay and delta-debug (shrink) the log automatically into a 5-line pinning test—eliminating manual repro effort.
