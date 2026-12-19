---
issue: 115
summary: "pin-check: the base commit is the PR's fork point (merge base of the merge commit), the PR's test changes include the fixtures under `tests/`, the replay list keeps merge shas because CamCraft rewrites main, a `--lib` test is matched by its full module path, a shared test module runs the whole package, and the core is pinned by real cargo runs"
---

## CamCraftLabs#115 - pin-check: a fix PR's new test must fail on the parent commit

Usage and the replay table: [`docs/pin-check.md`](../pin-check.md).

### The parent is the PR's fork point, not the main tip at merge time

**Decided.** The base commit is the merge base of the merge commit's two parents — where the PR branched from main. The PR's head is the second parent; the test files are taken from the head.

**Why.** The council idea asks that the PR's tests run on the commit the fix was made against. Main can move between the fork point and the merge (CamCraft merges trains), so the main-side parent can carry changes the PR never saw; replaying on it mixes those into the result. Merge base is exactly the PR's diff, the same diff GitHub shows.

**Dropped.** Using the main-side parent as the base: wrong when the branch lags (seen in the data: PR #4544's branch lagged, and its parent diff held the reverse of unrelated main changes). Looking the merge commit up only on `origin/main`: the maintainer's local main can differ from upstream, so the lookup tries `upstream/main` first.

**Cost to change.** Low. One function (`pull::resolve`); `--base` overrides it for a special case.

### The PR's test changes include the fixtures under `tests/`, and a helper-only change runs the whole target

**Decided.** A file is a test change when it sits under a package's `tests/` directory (any file: test code and its fixtures, golden programs included) or is a `src/` test module (`*_tests.rs`, `tests.rs`). Every such changed file takes the PR's version on top of the base commit. The named tests are the `#[test]` functions the PR adds or alters; when a PR changes test code without adding or altering one (a shared helper), every test of the changed targets runs instead.

**Why.** Two replay cases forced it. PR #3221's test includes its golden fixture at compile time and compares output with it: applying only the `.rs` file made the check report "does not compile", and applying the fixture showed the real result (the test fails on the parent). PR #4805 changes only a helper the tests share: with no named test the check would have skipped a PR whose test change does pin (its helper now calls the fix's changed signature). Cargo auto-detects test targets, so an applied new file needs no manifest change; a target's `main.rs` that only declares mods is applied too.

**Dropped.** Applying only `.rs` files: wrong for golden-driven tests. Naming tests only from added functions: misses altered bodies (now compared by span) and helper changes. Requiring an explicit test list per PR: the issue asks for a command, and the diff already names the tests.

**Cost to change.** Medium. The file rules are one predicate each (`rustsrc::is_test_file`, `is_test_data`); widening them to more roots or file kinds is local.

### Three results as the issue names them, plus an honest "needs a human look" for a test that did not run

**Decided.** The report is one of: fails on the parent (good), passes on the parent (does not pin), does not compile on the parent (needs a human look). A fourth reported state, also a human look, covers a named test that did not run (not found or ignored). The PR result is the worst of its targets: a compile failure first (a person must look before any result counts), then a failing test, then an unrun test. Each PR gets one finding in the shared form of CamCraftLabs#34: rule ids PIN-01 to PIN-04 (PIN-05 for a `--no-run` plan), PIN-02 (does not pin) is `costly`, the human-look results are `note` with `unsure` suggestions.

**Why.** "Does not compile" is the issue's own bucket for tests that call an API the fix adds — the tool cannot judge whether that is expected, so it says so and stops. Counting an unrun test as a pass or a fail would invent a result; the shared form's `unsure` confidence exists for exactly this. The worst-of rule keeps a compile failure from hiding behind a sibling that failed.

**Dropped.** Squeezing every case into the three results: it would call an unrun test "passes" or "fails" without evidence. One finding per test: the form describes one problem with one rule id; the per-test results live in `result.json` beside it.

**Cost to change.** Low. The outcome enum and the finding builder are one module each; a new rule id is one match arm.

### The replay list keeps merge shas, because CamCraft rewrites main

**Decided.** `pin-check/replay-prs.txt` holds `PR [MERGE_SHA]` lines (the format `mutation/replay-prs.txt` uses), and `--merge <sha>` takes any merge commit the clone can fetch. Without a sha, the merge commit is looked up on the fetched main ref.

**Why.** CamCraft's history is rewritten (merge trains): PR #5093's merge commit is not an ancestor of `upstream/main` at all. A replay that resolves PR numbers against a moving, rewritten main is not reproducible; the shas pin the set. The committed set is ten merged `fix` PRs over four crates (post, geometry, motion, sim), chosen from thirteen replayed while building the tool.

**Dropped.** Resolving PR numbers only: breaks when a merge leaves main. Fetching PR refs (`refs/pull/N/head`) from GitHub: the merge commit on main is still the cleaner anchor, and the local clone already carries the objects.

**Cost to change.** Low. The list is data; a future set is a new file.

### CamCraft is only read; only metadata is committed

**Decided.** The given CamCraft clone is only ever read (`fetch` from it, `show` from it). All work happens in a throwaway clone under the output directory (a local clone, hardlinked). What the repository commits is metadata: PR numbers, commit shas, test names, results and the table — never CamCraft code or fixtures, and never from CamCraft's `testdata/models`. Nothing is posted on CamCraft PRs.

**Why.** The clean-room rule of this repository and the issue's own line ("Nothing is posted on CamCraft PRs") both point one way: the tool proves a fact about a public PR and keeps the proof here. A local clone with hardlinks keeps the throwaway cheap; a shared `--target-dir` keeps a re-run fast.

**Dropped.** Working in the maintainer's checkout (it would dirty their tree); committing the replayed test files (CamCraft code in this repository); a CI job that replays against CamCraft (needs a CamCraft clone and long builds; the table is recorded here instead, and the crate's own tests run in CI with a fixture repository).

**Cost to change.** Low. The scratch path and the target dir are options; a nightly replay job would be a workflow plus the same command.

### A `--lib` test is matched by its full module path; an ambiguous name is a human look

**Decided.** A named test is matched to its run line by full name, exactly: a `src/` test module carries its module path (`src/verify/reach_tests.rs` → `verify::reach_tests::<name>`), as an integration file already did. The derivation maps a `src/<dir>/mod.rs` to `<dir>` and the crate root files (`src/lib.rs`, `src/main.rs`) to no prefix at all: their tests carry the bare name (review N3). When no line carries that name — a `#[path]` module can make the path the file layout suggests wrong — the unique line ending with the test function's own name is used. A lib run is filtered on the function name alone: the layout's path can be no substring of the real one (`contour_run_side_tests::` is not in `contour_run_side::tests::`), and the function name always is; the extra lines the filter runs are placed by the match, never guessed. A name that matches no line, or more than one, is reported not-found: a human look. The first of several matches is never taken.

**Why.** Review B1 (independent review of this PR): libtest filters by substring, so with two modules holding a test of the same short name, the first run line ending with `::same` can belong to the other module — a pinning test was reported as "passes on the parent (does not pin)", PIN-02, `costly`: the one result the tool must never get wrong. Exact matching is what the test binary itself prints, and an ambiguous or missing name goes to a person instead of guessing. The re-check of #4846 (which the review asked for) showed why the filter and the fallback are both needed: that module is declared `#[path = "contour_run_side_tests.rs"] mod tests;`, so its real module is `machining2d::contour_run_side::tests`. Exact matching alone regressed the row to "needs a human look" — the filter (`contour_run_side_tests::<name>`) is no substring of the real name, so no test ran; the function-name filter plus the unique-suffix match restored the recorded result line for line, and refusing ambiguity keeps the B1 guard.

**Dropped.** Suffix matching as the primary rule: the first of several same-short-name matches was the B1 false PIN-02; it survives only as a fallback for a missing exact name, and only when unique. Deriving the module path from the manifest or the `mod` declarations: the tool does not parse those; a wrong derivation shows up as the unique-suffix match or as not-found.

**Limit (final review B1).** The suffix fallback is used only for a test file that exists on the base commit. A `src/` test file the PR adds is compiled only through a `mod` line in a non-test file, which is not applied; on the base the module is absent, and the only line ending with its function name is another module's test — that gave a false PIN-02. For an added file only the exact name counts, so the missing module is not-found: a human look. A `#[path]` module the PR adds therefore also goes to a human look.

**Cost to change.** Low. `rustsrc::module_path` and `cargo::outcomes` are one function each; a layout that breaks the derivation reports not-found, never a wrong verdict.

### A shared test module runs the whole package; a cargo error that is not a compile error is a human look

**Decided.** A changed file under `tests/<dir>/` whose `<dir>` has no `main.rs` at the head commit (the `tests/common/mod.rs` layout) is not a target: every test target of the package runs (`cargo test --tests`) instead. In a PR that names no test, the package's single-target groups are dropped: the `--tests` run already runs their tests, and keeping them would run and count the same tests twice (review N4). A cargo failure that is not a compilation error of the test code — "no test target named X", a manifest error, a run killed at the timeout (`--timeout <secs>`, default 1800, `0` removes the cap) — is reported as needs-a-human-look with the cargo error as the note, not as "does not compile" (PIN-03).

**Why.** Review S1: `tests/common/mod.rs` mapped to `--test common`, a target that does not exist; cargo's own error was then reported as "does not compile", hiding the real answer (the tests fail on the parent). The decision above already says a helper-only change runs the whole target; `--tests` is the cargo that runs every test target of the package. Only a compilation error of the test code deserves PIN-03.

**Dropped.** Reporting NeedsLook for every shared module: it would hide the result the tool can compute (the whole package ran; the verdict is in the run). Enumerating the integration targets from `cargo metadata`: one more moving part for the same run.

**Cost to change.** Low. `cargo::run_target` is one function; the compile-error classification is one predicate (`cargo::run::looks_compiled`).

### The core is pinned by real cargo runs on a fixture repository

**Decided.** The end-to-end tests run the check for real (no `--no-run`) on small fixture repositories: a changed test that fails on the base (PIN-01), a new test the base passes (PIN-02), a test that calls an API the fix adds and does not compile on the base (PIN-03), two `src/` test modules sharing a test name (B1), a shared helper under `tests/common/` (S1), a shared module and a target file in one PR that must run the package once (N4), and timed-out runs whose whole process group is stopped, the hung child checked dead (SF2). The S1 fixture is a coherent fix: the head passes, so a failure reads as the base's (review N2), and the test runs the head to pin it.

**Why.** Review S2: every earlier CLI test used `--no-run` on a fixture crate with no `src/`, so no test ran cargo; two seeded faults (the base checkout swapped for the head, the compile-failure detection inverted) left all 25 tests green. Review SF1 then found the second fault still unpinned at the earlier head: no fixture failed to compile on the base, so the real compile-failure path — `build_error`, `looks_compiled`, `DoesNotCompile` — was never run end to end; the PIN-03 fixture is it. A real run on a crate with no dependencies is cheap (seconds).

**Dropped.** Testing the timeout with a hanging Rust test: a real hang is slow to set up, and the fake `cargo` keeps the test fast; the group stop the timeout needs is pinned by its own fixture — a fake `cargo` that leaves a child behind, checked dead after the run.

**Cost to change.** Low. The fixtures are one function each in `tests/common/mod.rs`; a new result kind is one fixture plus its assertions.

### A timed-out run is stopped with its whole process group

**Decided.** On Unix every cargo run leads its own process group (`CommandExt::process_group(0)`) and is stopped with the whole group at `--timeout` — the shell's own `kill` builtin, no new dependency; other platforms kill the cargo process alone.

**Why.** Review SF2: killing the cargo process left the test binary it started running. A real hang does not end, so every hung PR of a replay left one more process in the scratch clone, using CPU, and the pipes it held open cost the full grace on every timeout.

**Dropped.** A `libc` dependency for `kill(2)`: the shell builtin does the same with none. Documenting the leftover instead of stopping it (the review's other option): a leftover that uses CPU is worse than a note; the group stop fixes it where CI runs, and the platform split is written down here and in the usage text.

**Cost to change.** Low. One call at spawn and one helper (`cargo::run::stop`); the group stop is Unix-only, the single-process kill is the fallback everywhere.
