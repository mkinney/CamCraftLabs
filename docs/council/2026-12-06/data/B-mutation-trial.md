# SL-B: Diff-limited mutation trial

Question: do the tests added by recent safety PRs catch a break of the changed code?

Method: cargo-mutants 25.x, `--in-place --in-diff <PR src diff> -p <crate>`. The diff is `git diff <merge>^1 <merge> -- crates/<crate>/src`. Only the touched crate's tests ran. One build at a time, `nice -n 10`, `CARGO_BUILD_JOBS=6`, own worktree, 45-minute box per PR (no PR reached it). Raw output is in `mut/<pr>/mutants.out/` and `mut/<pr>.console.txt`.

## Per-PR results

| PR | Crate | Mutants | Caught | Missed | Timeout | Unviable | Baseline (build + test) | Wall time |
|---|---|---|---|---|---|---|---|---|
| #5825 segment gap (selection.rs) | pathkernel | 44 | 37 | 7 | 0 | 0 | 88 s + 11 s | 10.3 min |
| #5743 uprightReturn scan | post | 5 | 4 | 0 | 0 | 1 | 94 s + 32 s | 2.4 min |
| #5679 finite replay timeline | sim | 31 | 26 | 4 | 0 | 1 | 7 s + 66 s | 10.3 min |
| #5647 Circular ring link warns | motion | 1 | 1 | 0 | 0 | 0 | 12 s + 374 s | 7.0 min |
| #5593 off-grid Circular centre | motion | 5 | 5 | 0 | 0 | 0 | 7 s + 394 s | 10.9 min |
| **Total** | | **86** | **73** | **11** | **0** | **2** | | **~41 min** |

Caught rate is 73 of 84 viable mutants, 86.9%.

## Missed mutants

### Missed mutants that matter (could hide wrong output, or let a bad input through)

- **#5825 `crates/pathkernel/src/selection.rs:164-167`, `touches_segment`.** Six mutants survive:
  - 164:36 `-`→`+`
  - 165:23 `-`→`/`
  - 165:30 `*`→`/`
  - 166:30 `*`→`/`
  - 167:12 `>`→`>=`
  - 167:28 `<`→`<=`

  Breaking the projection maths does not fail any test, so the T-junction case (a vertex touching the interior of a different segment) is not pinned. If this case breaks, a selection that touches itself or another chain is accepted silently. The gap and offset then run on invalid input. This is the closest any finding comes to a gouge risk. Add a law test: a T-touch inside a segment must be reported, and a near miss just outside the tolerance must not be.
- **#5825 `selection.rs:212:17`, `||`→`&&` in `first_crossing`** (`neighbours(s,t) || neighbours(t,s)`). With `&&`, the shared vertex of two neighbour segments should be reported as a crossing. No test fails, so no test asserts "a clean multi-segment chain has no crossing" through this path. The failure would be a false refusal (visible, not a gouge), but it shows that the negative case is untested.
- **#5679 `crates/sim/src/sim.rs:635:27`, `||`→`&&` in `move_dwells`** (`c.dwell <= 0.0 || !c.dwell.is_finite()`). This guard is part of the PR's own subject (finite timeline). With `&&`, a negative dwell, or a NaN dwell, can get into the timeline. The downstream `finite_sum` may still stop the NaN case, but a negative dwell would shorten the replay time silently. Add a test with a negative dwell and a NaN dwell.

### Missed mutants that are harmless or low value

- **#5679 `sim.rs:651:47`, `&&`→`||`** (anchor = a non-rapid move at the bottom Z). The dwell could ride the wrong move of its cycle group. This is a replay-timeline order detail; no NC output and no collision check depends on it.
- **#5679 `sim.rs:654:24`, `-`→`+` and `-`→`/`** (fallback anchor `g1 - 1`). The fallback (no move reaches the cycle bottom) is untested. The `+` mutant drops the dwell through `get_mut` returning `None`. The `/` mutant moves it to the next group's first move. Both affect timeline display only. A cheap test would pin them.
- #5825 167:12 and 167:28 (`>`/`>=`, `<`/`<=`) on their own are close to equivalent, because `near()` already catches the endpoints. They are listed above only as part of the untested `touches_segment` block.

## Run time and cost

- Total wall time was about 41 minutes for 5 PRs (median 10 minutes). The cost is dominated by the crate's test time × the number of mutants, plus one baseline.
- pathkernel and sim: about 11 to 66 s per mutant. Cheap.
- motion: the baseline alone is about 6.5 minutes (374 to 394 s). These PRs had only 1 to 5 mutants, and a broken mutant fails fast, so they finished. A motion PR with about 30 mutants that survive the whole suite would cost 30 × 6.5 min, about 3 hours. That does not fit the box without narrowing the tests (`-- --test <binary>`).
- post: 32 s test baseline. Cheap.
- Each run needs its own copy of the build (or `--in-place` in a worktree that nothing else uses). With an existing target directory, the first build is 7 to 94 s.

## Practicality: does it fit the worker's quick gate or review?

- **Worker quick gate: no, not as a default step.** It adds 2 to 11 minutes per PR here, and it is unbounded for motion. It also needs `--in-place`, which mutates the worktree under the gate. It would roughly double the quick gate.
- **Review: yes, as an optional and bounded step for safety-floor PRs.** It is worth it for pathkernel, sim and post changes, or for any diff with 40 mutants or fewer, with the crate's tests narrowed to the PR's own test binaries. In 2 of 5 PRs it found real test gaps in the code that the PR changed (the `touches_segment` T-junction case, and the dwell guard of the finite-timeline fix). Both take a test of a few lines to close. The reviewer gets a concrete "write this test" finding, which is high value for 10 minutes on a runner.
- Suggested bound (a finding, not a rule):
  - mutants with `--in-diff` only;
  - tests narrowed with `-- --test <the PR's test binaries>`;
  - `--timeout-multiplier 2`;
  - a 15-minute cap;
  - report MISSED lines as review findings, and do not block on them.
- Run it on a self-hosted runner, not on a worker host. For motion, narrowing the test binary is mandatory.

