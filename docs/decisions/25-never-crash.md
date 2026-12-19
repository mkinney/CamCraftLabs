---
issue: 25
summary: "never-crash harness: own workspace over a read-only CamCraft clone, one target function for proptest, cargo-fuzz and corpus replay, slow jobs reported not hung"
---

## CamCraftLabs#25 - never-crash harness: property and fuzz tests for CamCraft

Usage and triage: [`docs/never-crash.md`](../never-crash.md).

### The harness is its own Cargo workspace over path dependencies on a read-only clone

**Decided.** `harness/never-crash` has its own `[workspace]`. It depends on CamCraft's crates by path into `scratch/camcraft` (a shallow clone, gitignored). `run.sh clone` and the workflow make the clone.

**Why.** The Labs workspace and its CI (`cargo test --all`) then never need CamCraft. The path dependencies build the real code of CamCraft `main`, so a CamCraft change shows up the next night. Only flecs-free crates are used, so the build takes about a minute and pulls no UI or GPU crate.

**Dropped.** Git dependencies on CamCraft by revision: they pin one commit, and the lane is meant to follow `main`. A member of the Labs workspace: it would break `cargo test --all` for everyone without the clone. Driving the MCP server: it needs `camcraft-app` (flecs, the full tree) and is a later step.

**Cost to change.** Low. The paths are in one `Cargo.toml`.

### One target function runs under proptest, cargo-fuzz and corpus replay

**Decided.** A target is `fn(&[u8]) -> Result<(), String>`, listed in `TARGETS`. `tests/props.rs` (proptest), `fuzz/` (cargo-fuzz) and `tests/corpus.rs` call the same function. A guard runs it in a thread with a 64 MiB stack, catches panics and applies the time limit; fuzz runs it directly (libFuzzer has its own timeout and abort).

**Why.** One property is written once. A fuzz crash becomes a corpus file, and the corpus file is a plain test in the short lane. Bytes as the only input keep the fuzz inputs and the proptest inputs the same thing.

**Dropped.** `arbitrary`: a hand-written 60-line byte reader gives the awkward numbers (NaN, infinity, subnormal, huge) at a rate that we control, and is one dependency fewer. Typed proptest strategies for every target: they would not be shared with the fuzzer.

**Cost to change.** Medium. Moving to typed inputs changes each target's decoder.

### Dependencies

**Decided.** `proptest` (dev-dependency, default features off, MIT or Apache-2.0), `libfuzzer-sys` (fuzz crate only, MIT or Apache-2.0 or NCSA), `serde_json` (to read the machine file; already in CamCraft's tree). `cargo-fuzz` is a tool that the workflow installs, not a dependency. CamCraft's maintainer decides each one at fold-in.

**Why.** The issue names proptest and cargo-fuzz.

**Dropped.** `quickcheck`, `bolero`: no gain over the two named tools.

### Properties

**Decided.** The properties are the issue's list: no panic; no result after the time limit; an error has text (an empty error text fails); a returned mesh and any output path is finite; a path stays inside a stock limit (the region box widened by the tool, leads and stock to leave, and the Z range); the posted program parses back with `camcraft-gcode` inside its numeric range; non-finite parameters are refused at validation. The region booleans and offsets also have area oracles (union not smaller, intersection not larger, grow not smaller, shrink not larger) with a tolerance for the micron lattice.

**Why.** Each one is a mechanical reading of the Prime Directive. The oracles find a silent wrong result without a reference implementation.

**Dropped.** A gouge check of the path against the part (that is `cl-check`, a separate utility). Comparing with another CAM's output (clean room). A stricter "an error names the cause" than non-empty text: the error types hold free text, so only an empty text can be tested by machine.

**Cost to change.** Low. Each property is a few lines of its target.

### Huge jobs are skipped, a slow job is a finding

**Decided.** The generator targets skip a job of more than 500 tool widths across or 500 levels. Other slow jobs are reported (see the triage) and kept in `known/`, with a test that each still fails.

**Why.** A region metres wide cut by a 0.1 mm tool takes minutes by design (CamCraft has a cancel point for it); a hang test must not report it. Without the skip, the first long run found that case as a "hang" and shrinking it took hours.

**Dropped.** A longer time limit for everything: it would hide the 6.5 s job on a small region. Calling the 6.5 s job a crash: it finishes.

**Cost to change.** Low.

### A finding class is allowed in the search target and pinned in a strict twin

**Decided.** When a finding is a class of input (tabs higher than the cut), the search target (`contour_gen`) allows the class, and a twin target (`contour_gen_strict`, not fuzzed or run by proptest) keeps the strict property for the files in `known/`.

**Why.** Otherwise the first fuzz run in CI finds the same input in seconds, every run, and hides new findings behind it. The twin keeps the finding testable, and a CamCraft fix turns its `known/` test red.

**Dropped.** Skipping the whole target until CamCraft fixes it; loosening the property without a record.

**Cost to change.** Low.

### Lanes

**Decided.** Pull request (path filter on the harness): format, clippy, the short lane, and 15 s of fuzzing per target. Nightly and by hand: 20 000 cases per property and 300 s of fuzzing per target, against a chosen CamCraft ref. A found crash fails the job and is listed in the PR or in the run; nothing is filed on CamCraft without the owner's OK.

**Why.** The short lane is minutes. The 15 s fuzz smoke also checks that the fuzz crate builds. The nightly run has the time for the real search.

The fuzz step of a pull request does not fail the pull request on a finding in CamCraft (the build of the fuzz targets does): the findings of the first CI runs (see the triage) would otherwise keep every harness PR red for a reason that is not in the PR. The nightly run fails on a finding.

Fuzz runs without a sanitizer (`--sanitizer none`) and with 2 build jobs: the first CI run with AddressSanitizer was killed while it built the kernel crates (exit 143). Panics, overflow checks and the harness properties still abort the run; only memory errors in `unsafe` code would be missed.

**Dropped.** Fuzzing on every pull request for minutes: the cost does not buy more at that length.

**Cost to change.** Low: two numbers in the workflow.

## Review round (PR #48)

- **Chosen:** a second contour target, `contour_valid`, builds valid parameters from the bytes (rectangles, top at or above bottom, clearance above top, retract between, positive feeds), so that most inputs reach the path oracle. A test (`contour_valid_reaches_paths`) pins the reach rate. `contour_gen` stays as the raw-byte property (refusals and panics) and as the fuzz target that found the findings.
- **Why:** the review fed 20 000 raw inputs to `contour_gen` and only 2 reached a path; a fault in `check_path` did not turn it red.
- **Dropped:** a structured strategy for `pocket_gen` (it reaches paths at 48 cases); a clippy run of the fuzz crate in CI (needs nightly and libFuzzer; fmt only).
