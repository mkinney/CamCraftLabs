# pin-check

A fix PR's new test must fail on the parent commit (CamCraftLabs#115, shift-left council idea 14, [CamCraftLabs#5](council/2026-12-06/council-report.md)). A test that passes before the fix does not pin it. pin-check takes a CamCraft `fix` PR, copies only the PR's test changes onto the PR's base commit in a throwaway clone, runs the named tests there, and reports one of three results. It does not change CamCraft, and it posts nothing on CamCraft PRs: the results stay here until the owner decides.

## Run it

```sh
cargo build -p pin-check
# one PR: the merge commit is looked up on the clone's upstream/main (or give --merge <sha>)
target/debug/pin-check run --camcraft <camcraft-clone> --pr <N> --out scratch/pin-check
# the replay below (the list holds "PR [MERGE_SHA]" lines, as mutation/replay-prs.txt does)
target/debug/pin-check replay --camcraft <camcraft-clone> --list pin-check/replay-prs.txt --out scratch/pin-replay
cargo run -p findings -- markdown scratch/pin-check/<pr>/findings.json   # render the finding
```

The CamCraft clone is only read: pin-check clones it (hardlinked, cheap) into `--scratch` (default `<out>/clone`) and works there, one PR at a time. `--target-dir` (default `<out>/target`) is shared across PRs, so a second run is fast. `--no-run` makes the plan without running cargo. Each cargo run is capped at `--timeout` seconds (default 1800, `0` removes the cap); a run past the cap is stopped with its whole process group on Unix — the test binary cargo started does not survive it — and reported as a human look. Exit 0 when the check ran, 2 on an error.

## What it does

1. **Resolve the PR.** The merge commit on the main ref (default: the first of `upstream/main`, `origin/main`, `heads/main` the clone has; `--merge <sha>` takes any merge commit). CamCraft rewrites main, so a merge commit can leave it; the replay list keeps the shas for a deterministic replay.
2. **Find the parent.** The base commit is the merge base of the merge commit's two parents: the PR's fork point, the commit the tests must fail on. Not the main tip at merge time, which can carry other changes.
3. **Apply the PR's test changes.** Every changed file under a package's `tests/` directory (test files and their fixtures, golden programs included) and every `src/` test module (`*_tests.rs`, `tests.rs`) takes the PR's version in the scratch clone, on top of the base commit. Product source stays at the base: that is the point. Deleted test files are skipped with a note.
4. **Name the tests.** The `#[test]` functions the PR adds or alters in those files (a changed body counts). A PR that changes test code without adding or altering a test function — a shared helper, an assertion inside an existing function — runs every test of the changed targets instead.
5. **Run them.** `cargo test` per target in the scratch, filtered to the named tests. A named test is matched by its full name, exactly — the module path the test binary prints included — so a `--lib` test is never matched to another module's test of the same short name. A lib run is filtered on the function name: a `#[path]` module's layout path can be no substring of the real name, and the function name always is; the extra lines that filter runs are placed by the match, never guessed. When no line carries the full name and the test's file exists on the base commit, the unique line ending with the test's own name is used (a file the PR adds gets no such fallback: its `mod` line is in a non-test file that is not applied, so on the base it is not compiled); a name that matches no line, or more than one, is not found: a human look. A changed file under `tests/<dir>/` whose `<dir>` has no `main.rs` at the head (a shared module, `tests/common/mod.rs`) is no target of its own: every test target of the package runs (`--tests`). The result of the PR is the worst of its targets:

| Result | Rule id | Meaning |
|---|---|---|
| fails on the parent (good) | PIN-01 | at least one named test fails on the base commit: the tests pin the fix |
| passes on the parent (does not pin) | PIN-02 | every named test passes on the base commit: the fix is not pinned |
| does not compile on the parent (needs a human look) | PIN-03 | the test files do not compile on the base commit: the test may call an API the fix adds (expected) or test the wrong layer |
| needs a human look | PIN-04 | a named test did not run (not found or ignored), or cargo failed without compiling the tests |

A test target's `main.rs` that only carries `mod` declarations is applied too, or a new test file would not compile into its target. Per-test results (each named test: ok / FAILED / ignored / not-found) are in `result.json` beside the finding.

## Findings (shared form)

One finding per PR in the shared form (CamCraftLabs#34), in `<out>/<pr>/findings.json`; `result.json` holds the whole run (commits, files, per-test results, seconds). The finding validates against the shared form's checks (`Finding::validate`), and the `findings` command renders it:

```text
- **note** `PIN-01` CamCraft fix PR #4544: 1 of 2 named tests fail on the base commit 9947a70be: the tests pin the fix.
  - where: `crates/post/tests/script_cycles/bore_cycle.rs`, CamCraft PR #4544 (merge 7a5a65154), targets: crates/post --test script_cycles
  - why: pin-check copied the PR's test files onto the base commit (the merge base of the PR and main at merge commit 7a5a65154) and ran the named tests there; CamCraft itself was not changed.
  - measured 1 passed, 1 failed, 0 did not run, of 2 named tests, limit at least one named test fails on the base commit
  - source: NeoTech/Camcraft PR #4544 (merge 7a5a65154)
  - suggestion: Keep this test: it fails without the fix, so it pins it. (trade-off: Assert the behaviour, not the exact wording, so a later refactor does not break it.)
```

PIN-02 (does not pin) is `costly`; the human-look results are `note` and say so in their suggestion.

## Limits

- Only the PR's test changes are applied. A test that needs a product change outside `tests/` and the test modules (a helper in `src/` that is not a test module, a data file elsewhere) does not compile on the parent: it is reported for a human look, not judged.
- A control test (one that asserts behaviour the fix keeps) passes on the parent by design; it is counted with its siblings, and the per-test results show which failed.
- Golden fixtures under `tests/` take the PR's version. Without them a golden test would compare against the pre-fix golden and can pass for the wrong reason (PR #3221 is exactly this case).
- The check runs CamCraft's own tests in the scratch clone; CamCraft's `testdata/models` are the maintainer's files and are never checked out or used here.
- A "fails on the parent" result is not checked against the head: a test that also fails on the head (a broken environment, a flaky test) reads as pinning. A control run of the named tests on the head would make PIN-01 sure; the tool does not do it (it would double the work), so compare the per-test results by hand when it matters.

## Replay on 10 merged fix PRs

The set ([`pin-check/replay-prs.txt`](../pin-check/replay-prs.txt)): ten merged `fix` PRs of NeoTech/Camcraft, chosen from thirteen replayed while building the tool, spread over four crates (post ×4, geometry ×2, motion ×3, sim ×1). Run 2026-12-08 against `upstream/main` (then at `3248e2430`; it moves, and the set is sha-pinned, so a re-run does not depend on the ref). Re-run with the `replay` command above.

| PR | Result | Crate | Target | Named tests | Note |
|---|---|---|---|---|---|
| #4544 | fails on the parent (good) | crates/post | --test script_cycles | mazak_refuses_g86_with_a_reverse_spindle FAILED; mazak_posts_g86_with_a_forward_spindle ok |  |
| #4551 | fails on the parent (good) | crates/post | --test script_dialects | every_mazak_section_states_g94_before_its_first_feed FAILED; every_recorded_mazak_program_feeds_per_minute ok |  |
| #3731 | fails on the parent (good) | crates/post | --test mach4_feed_decimals | mach4_g84_keeps_two_and_three_mm_feed_decimals FAILED; mach4_g84_keeps_four_inch_feed_decimals FAILED; mach4_refuses_tap_feed_rounding_that_changes_pitch FAILED; mach4_refuses_tap_speed_rounding_that_changes_pitch FAILED |  |
| #3221 | fails on the parent (good) | crates/post | --test sodick_comment_escape | sodick_comment_escape_golden FAILED |  |
| #4777 | fails on the parent (good) | crates/geometry | --test svg | svg_physical_units_accept_ascii_case_variations FAILED |  |
| #4805 | does not compile on the parent (needs a human look) | crates/geometry | --test nesting_raster |  | error[E0599]: no method named `expect` found for tuple `(i64, i64, i64, i64)` in the current scope \| error: could not compile `camcraft-geometry` (test "nesting_raster") due to 1 previous error |
| #5361 | fails on the parent (good) | crates/motion | --test contour2d | whole_model_unreadable_section_refuses_without_solid_below_note ok; whole_model_inside_and_part_contour_unreadable_section_refuses FAILED; whole_model_avoid_inside_unreadable_section_refuses FAILED; picked_contour_over_thin_empty_hull_with_unreadable_section_refuses FAILED |  |
| #4875 | fails on the parent (good) | crates/motion | --test turning | an_inset_chamfer_window_rides_the_modeled_face FAILED |  |
| #4846 | fails on the parent (good) | crates/motion | --lib | a_run_without_material_beside_it_that_ends_at_a_wall_is_refused FAILED; a_run_clear_of_nonempty_part_sections_rides_its_line ok |  |
| #5808 | does not compile on the parent (needs a human look) | crates/sim | --lib | a_long_path_of_holder_discs_is_stored_once_per_disc not-run; every_sample_reads_the_discs_and_order_of_the_copy_per_cell_index not-run; a_bad_cell_width_asks_every_disc_of_every_sample not-run; each_sample_grid_holds_one_plane_of_a_many_plane_ramp not-run | error[E0609]: no field `max_raw` on type `ReachStats` \| error[E0609]: no field `raw_sum` on type `ReachStats` \| error[E0609]: no field `max_raw` on type `ReachStats` \| error: could not compile `camcraft-sim` (lib test) due to 3 previous errors |

## Summary

- fails on the parent (good) — 8 PR(s)
- passes on the parent (does not pin) — 0 PR(s)
- does not compile on the parent (needs a human look) — 2 PR(s)
- needs a human look — 0 PR(s)

**What the replay shows.** Eight of the ten pin their fix: the new tests fail on the base commit. None of the ten passes on the parent — no fix PR in the sample ships a test that does not pin, which matches CamCraft's red-main discipline (a fix lands with its failing test). The two human-look results are honest cases of the third kind: in PR #4805 the test change touches a shared helper whose new form calls the fix's changed `cell_rect` signature, and in PR #5808 the new tests read `ReachStats` fields (`max_raw`, `raw_sum`) the fix adds; a person confirms both test the right layer. PR #3221 needed its golden fixture applied with the test file: on the base golden alone the test would have compared against pre-fix output.
