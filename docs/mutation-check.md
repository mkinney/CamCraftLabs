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
- the crate's tests read `testdata/models`. Those are the maintainer's files: the scratch clone never checks them out (sparse checkout), and the script stops if the directory exists. Today this skips `app`, `ui` and `tools`; no safety crate is affected.

## Replay

REPLAY

## Limits of the check

- A surviving mutant says that no test of *this crate* notices the change. A test in another crate (for example an `app` test that drives `motion`) is not run, so a survivor may be caught elsewhere.
- Equivalent mutants (a change that cannot alter the result) are noise that only a person can judge; the boundary kind is the common one, so it is a note with an unsure suggestion.
- The check does not run in CI: it needs a CamCraft clone and minutes of build box time per PR. CI runs the script's own unit tests and validates its findings against the form.
