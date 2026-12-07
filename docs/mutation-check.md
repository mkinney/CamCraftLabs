# Mutation check

A review aid for one CamCraft PR (CamCraftLabs#55). It asks, for each line the PR changed: would a test fail if this line were wrong? [`cargo-mutants`](https://mutants.rs) (MIT/Apache, run as a separate program) makes a small change (a mutant) to a changed function and runs the tests of that crate. A mutant that survives is a changed line that no test checks. The check reports each survivor in the shared findings form (CamCraftLabs#34). It posts nothing on CamCraft PRs: the results stay here until the owner decides.

## Run it

```sh
cargo install cargo-mutants --locked        # once; tested with 27.1.0
git init scratch/cc                          # a scratch clone; never the maintainer's checkout
git -C scratch/cc fetch <camcraft clone or URL> main:upstream-main
python3 -I mutation/mutation_check.py --scratch-clone scratch/cc --head <merge sha> --out scratch/out/<pr>
python3 -I mutation/mutation_check.py ... --list-only     # count the mutants, run no tests
cargo run -p findings -- markdown scratch/out/<pr>/findings.json   # render the findings
python3 -I mutation/replay.py --scratch-clone scratch/cc --out scratch/out   # the replay below
```

`--base` defaults to the first parent of `--head`, which is the PR's diff for a merge commit. The script checks the head out in the scratch clone (cargo-mutants edits files there in place), and puts back the head after each crate.

## What it does

1. The crates the PR touched: every `crates/<crate>/src/**.rs` in the diff, test files left out (`tests/`, `tests.rs`, `*_tests.rs`).
2. Safety crates first, in the issue's order: `motion`, `pathkernel`, `sim`, `post`, `gcode`, `cl`. Then the others by name.
3. For each crate: `cargo mutants --in-diff <the crate's diff> -p <package> --in-place --timeout-multiplier 2 --minimum-test-timeout 20`, under `nice -n 10`. Only that crate's tests run.
4. Each surviving (missed) mutant becomes one finding: the file, line and function, what was changed, why it matters, and the kind of test that would catch it.

| Kind | Example | Severity (safety crate / other) | Suggestion |
|---|---|---|---|
| comparison | `==` to `!=` | costly / note | a value on each side of the limit |
| boundary | `>` to `>=` | note / note, unsure (often equivalent) | a value exactly at the limit, or `#[mutants::skip]` with the reason |
| arithmetic | `*` to `/` | costly / note | a hand-worked expected value |
| logic | `||` to `&&` | costly / note | one test per condition |
| return value | body replaced by `true` | costly / note | check the result in a case where it is not that value |
| negation | `delete !` | costly / note | a case that differs with and without it |
| match guard | guard always true | costly / note | a case the guard accepts and one it rejects |
| match arm | arm deleted | costly / note | a test that takes the arm |
| other | anything else | note / note, unsure | a test whose result depends on the line |

### Skip rules

A skipped crate shows its reason in the table; it is not a pass.

- more than 60 mutants in one crate (`--max-mutants`): the cost is about mutants × the crate's test time;
- a source diff of more than 1500 lines in one crate (`--max-diff-lines`);
- the PR's time box (20 min, `--pr-seconds`) is used up; a crate that is cut off shows how many mutants it tested;
- the crate's tests read `testdata/models`. Those are the maintainer's files: the scratch clone never checks them out (sparse checkout), and the script stops if the directory exists. Today this skips `app`, `ui`, `geometry` and `tools`; no safety crate is affected.

## Replay

Eleven merged CamCraft PRs (`mutation/replay-prs.txt`), run on 2026-12-06 with cargo-mutants 27.1.0 on one Apple-silicon build box (macOS, `CARGO_BUILD_JOBS=4`, `nice -n 10`, other agents building at the same time). The first five are the PRs of the earlier hand-run trial. The trial's review found missing tests (the "test-mutation blockers") in two of them, #5825 and #5679. The other six were chosen to cover each safety crate that recent merges touched, a huge diff (#5267), a non-safety crate (#5668) and PRs that also touch `app`/`ui`. The raw table is [`mutation/replay/replay.md`](../mutation/replay/replay.md); the findings of each PR are in `mutation/replay/<pr>/findings.json`, in the shared form (a Rust test validates all 27).

| PR | Crates run (skipped) | Mutants | Caught | Missed | Unviable | Trial blocker found | Missed that matter | Equivalent (noise) | Caught in another crate | Wall |
|---|---|---|---|---|---|---|---|---|---|---|
| #5825 segment gap | pathkernel | 44 | 37 | 7 | 0 | **yes**: `touches_segment` maths, `first_crossing` `||` | 5 | 2 | 0 | 11.7 min |
| #5743 upright after tilt | post | 5 | 4 | 0 | 1 | - | 0 | 0 | 0 | 3.4 min |
| #5679 finite timeline | sim (ui) | 31 | 26 | 4 | 1 | **yes**: `move_dwells` dwell guard `||` | 1 (+3 low value) | 0 | 0 | 12.4 min |
| #5647 ring link warns | motion | 1 | 1 | 0 | 0 | - | 0 | 0 | 0 | 8.4 min |
| #5593 off-grid centre | motion | 5 | 5 | 0 | 0 | - | 0 | 0 | 0 | 11.6 min |
| #5748 avoid list | sim (app) | 11 | 6 | 3 | 2 | - | 3 | 0 | 0 | 7.0 min |
| #5267 thread bore | (sim: 238 mutants; app) | 238 | - | - | - | - | - | - | - | 1 s |
| #5816 stroke check | post (app) | 31 | 28 | 3 | 0 | - | 2 | 1 | 0 | 6.4 min |
| #5383 changer clearance | post (app) | 11 | 1 | 10 | 0 | - | 0 | 0 | 10 | 9.4 min |
| #5668 short segments | (app, geometry) | 0 | - | - | - | - | - | - | - | 0 s |
| #5513 cl path | cl (ui) | 4 | 4 | 0 | 0 | - | 0 | 0 | 0 | 0.5 min |
| **Total** | | **143 run** | **112** | **27** | **4** | **2 of 2** | **11 (+3)** | **3** | **10** | **71 min** |

**Blockers.** The check finds both trial blockers on its own, with the same 7 and 4 survivors that the hand-run trial listed: the untested T-junction maths of `touches_segment` and the `||` of `first_crossing` (#5825), and the negative/NaN dwell guard of `move_dwells` (#5679). Each comes out as a `costly` finding on a safety path, with the kind of test to write.

**New gaps in the six other PRs.** #5748 (`sim/verify/avoid.rs`): no test changes the clearance margin `req + grow` of an arc move (a smaller margin would miss a fixture hit), no test reads the 1-based item number of an avoid warning, and no test has two atoms so that the worst shortfall must win. #5816 (`post/machine`): no test gives a rotary axis a `stroke` (the refusal is untested), and no test sits inside the `SPAN_SLACK` tolerance.

**Noise.** 3 of 27 survivors are equivalent or nearly so: the `>`/`>=` and `<`/`<=` changes on floating-point limits (#5825 line 167, #5816 `span > stroke + SPAN_SLACK`). All three are boundary findings, so they come out as `note` with an `unsure` suggestion, as designed. The larger false-positive source is different: the 10 survivors of #5383 are all in `post::changer_length`, whose test lives in `crates/app/tests/machine/tool_change_clearance.rs`. The check runs only the touched crate's tests, and `app` cannot run here (it reads the models), so a function tested from another crate looks untested. A finding that says "no test of *this crate*" is still true. But a reviewer should check the callers' crates before asking for a test. Counting those, 13 of 27 survivors (48%) need no new test; 11 point at a real gap in a safety path, and 3 more at low-value gaps in replay-timeline display.

**Cost.** 71 minutes for 11 PRs; the two PRs with nothing to run took a second each. The median PR that ran took 8.4 minutes, and the longest took 12.4 minutes (#5679). No PR reached the 20-minute box. The first PR includes the cold build of the scratch clone. `motion` PRs cost the crate's full test time once per viable mutant (5 mutants, 11.6 min). A `motion` PR with about 30 viable mutants would hit the box, and its table row then says how many were tested. The 60-mutant limit skipped #5267 (238 mutants: a new 404-line file) in one second; such a PR needs a person to pick the functions.

**Skips in practice.** The tests of `app`, `ui`, `geometry` and `tools` read `testdata/models`, so 8 crate rows were skipped for that reason and 1 (#5267 `sim`) for its mutant count. No safety crate reads the models.

**What would cut the noise next** (not done here): running the tests of the crates that call the changed function too (cargo-mutants `--test-package`), once those crates can run without the models. That would have caught #5383's ten survivors in `app`.

## Limits of the check

- A surviving mutant says that no test of *this crate* notices the change. A test in another crate (for example an `app` test that drives `motion`) is not run, so a survivor may be caught elsewhere.
- Equivalent mutants (a change that cannot alter the result) are noise that only a person can judge; the boundary kind is the common one, so it is a note with an unsure suggestion.
- The check does not run in CI: it needs a CamCraft clone and minutes of build box time per PR. CI runs the script's own unit tests and validates its findings against the form.
