# SL-A: Recurring review findings, and which ones a check could catch first

Read-only. Nothing was posted to GitHub and nothing was changed there.
Data date: 2026-12-06.

## Sources and method

- **PRs:** the last 150 merged PRs plus 26 open `needs-rework` PRs, 176 in all.
- **Comments read:** issue comments, PR reviews and inline review comments.
- **Findings:** I kept 524 one-line BLOCKER / SHOULD-FIX / NIT findings. They came from 113 PRs, and only from text written by a reviewer (a review, an inline comment, or a comment with a `pr-reviewer` marker or an `Agent:` line). Within one PR, I removed exact duplicates of the same text.
- **Severity mix:** 236 BLOCKER, 170 SHOULD-FIX, 118 NIT.
- **Clustering:** ordered regex rules in `classify.py`. Anything no rule matched goes into the "logic/safety defect" bucket. The raw data is in `raw/`; `classified.json` has one row per finding.
- **Repeats:** reviewers often restate the same finding three times: in the review body, inline, and again on re-review. The `PRs` column (one count per PR and type) corrects for this.
- **What the gates already run** (upstream/main, read with `git show`):
  - clippy `-D warnings` runs in `gate batch` and `gate release`, and in `pr-test.yml` for the touched crates. It does **not** run in `gate quick`.
  - Present: per-file line budgets for a few files (`tests/source_size.rs`), the gate-map scan, `process_layers.rs` (citations by bold rule name), and `merge_trial`.
  - Absent: `cargo fmt --check`, a check for the 400-line guide, a check for the provenance line, a PR-body lint, a `[workspace.lints]` entry for `unwrap_used`/`expect_used`, and a check for decision files.

## Top 20 finding types

Status values: **already** = an existing check catches it, but too late. **mech** = a mechanical check could catch it. **part** = partly mechanical. **human** = needs a reviewer.

| # | Type | n | % | PRs | B/S/N | Status | How to automate | Examples |
|---|---|---|---|---|---|---|---|---|
| 1 | Logic or safety defect in toolpath, sim, post or a check (gouge, plunge, a bypassed refusal, a wrong pass) | 169 | 32.3 | 58 | 93/49/27 | human | None before review. Property and fuzz tests help only afterwards | [5712](https://github.com/NeoTech/Camcraft/pull/5712#discussion_r4812971660) [5552](https://github.com/NeoTech/Camcraft/pull/5552#discussion_r4805212973) |
| 2 | Guide, site, doc comment or process text that is stale or wrong against the code | 72 | 13.7 | 39 | 13/31/28 | part | Check MCP kind names and key chords in `site/` against the command table; the rest is human | [5708](https://github.com/NeoTech/Camcraft/pull/5708#pullrequestreview-6205400851) [5712](https://github.com/NeoTech/Camcraft/pull/5712#pullrequestreview-6206424950) |
| 3 | Missing pinning test, a test gap, or a pin that does not hold (the mutation survives) | 52 | 9.9 | 39 | 6/31/15 | part | `cargo mutants --in-diff` on the safety crates, plus a pin template; choosing the pin stays human | [5529](https://github.com/NeoTech/Camcraft/pull/5529#discussion_r4806733341) [5456](https://github.com/NeoTech/Camcraft/pull/5456#discussion_r4795497702) |
| 4 | PR body record: `Agent:` or `Changelog:` line missing, closer line not last, "Not exercised" missing, commit format | 29 | 5.5 | 18 | 10/11/8 | **mech** | PR-body lint (`xtask pr-lint` or an Action): required lines present, last line is `Fixes|Refs #N`, the Agent value is an id and not a role | [5677](https://github.com/NeoTech/Camcraft/pull/5677#pullrequestreview-6202689853) [5343](https://github.com/NeoTech/Camcraft/pull/5343#issuecomment-7372261562) |
| 5 | Save-file, cache or generator version not bumped (older readers, stale stamps) | 27 | 5.2 | 12 | 17/7/3 | part | Golden hash of the schema and DTO shapes and of the generator output: a change without a version bump fails | [5552](https://github.com/NeoTech/Camcraft/pull/5552#discussion_r4805212966) [5477](https://github.com/NeoTech/Camcraft/pull/5477#issuecomment-7414584207) |
| 6 | Process or skill text: a skill restates a rule or cites it by place, a wrong path, a workflow guard | 26 | 5.0 | 16 | 8/12/6 | part | Extend `process_layers.rs` with heuristics for restated rules; workflow logic stays human | [5483](https://github.com/NeoTech/Camcraft/pull/5483#issuecomment-7410789352) [5552](https://github.com/NeoTech/Camcraft/pull/5552#pullrequestreview-6195870797) |
| 7 | Decision file missing or malformed (literal `\n`, headings, index row, stale text, a real agent id) | 18 | 3.4 | 15 | 0/5/13 | **mech** | xtask check: `docs/decisions/<issue>-*.md` exists, has Decided/Why/Dropped, has no literal `\n` and no agent-id pattern | [5483](https://github.com/NeoTech/Camcraft/pull/5483#issuecomment-7410789352) [5601](https://github.com/NeoTech/Camcraft/pull/5601#discussion_r4808719357) |
| 8 | Process PR without `Process change: yes` or `Loosened rules:` | 18 | 3.4 | 9 | 16/2/0 | **mech** (presence) | xtask check: the diff touches a process file, so the body must have both lines. Whether the list is complete stays human | [5483](https://github.com/NeoTech/Camcraft/pull/5483#pullrequestreview-6188431158) [5343](https://github.com/NeoTech/Camcraft/pull/5343#issuecomment-7372261562) |
| 9 | Trial merge with current main does not compile or goes red (semantic conflict, shadowed binding, array length) | 16 | 3.1 | 9 | 16/0/0 | **already**, late | `merge_trial` exists. The gap is timing: a bot should build the trial merge when a PR opens and after each move of main | [5529](https://github.com/NeoTech/Camcraft/pull/5529#pullrequestreview-6207511636) [5524](https://github.com/NeoTech/Camcraft/pull/5524#pullrequestreview-6198486319) |
| 10 | clippy `-D warnings` fails (mostly unused imports) | 15 | 2.9 | 2 | 14/1/0 | **already**, late | Add clippy of the touched crates to `gate quick`, which workers run before they push | [5524](https://github.com/NeoTech/Camcraft/pull/5524#pullrequestreview-6198486319) [5558](https://github.com/NeoTech/Camcraft/pull/5558#pullrequestreview-6197489651) |
| 11 | Parameter not validated when the command is created | 13 | 2.5 | 5 | 9/4/0 | part | Test template: a field registry plus a property test that each param is refused at `commands::validate` | [5512](https://github.com/NeoTech/Camcraft/pull/5512#discussion_r4805410018) [5702](https://github.com/NeoTech/Camcraft/pull/5702#pullrequestreview-6206859087) |
| 12 | PR body or Gates table stale for the current head | 12 | 2.3 | 9 | 1/9/2 | **mech** (sha) | Check that the Gates table names the head sha; the rest of the content stays human | [5343](https://github.com/NeoTech/Camcraft/pull/5343#issuecomment-7376279220) [5524](https://github.com/NeoTech/Camcraft/pull/5524#pullrequestreview-6198193684) |
| 13 | UI PR without before/after screenshots or a waiver | 9 | 1.7 | 3 | 7/2/0 | **mech** | Body lint: if the diff touches non-test files in `crates/ui/src/`, the body needs an image link or a waiver line | [4600](https://github.com/NeoTech/Camcraft/pull/4600#pullrequestreview-6188398360) [5573](https://github.com/NeoTech/Camcraft/pull/5573#pullrequestreview-6197100093) |
| 14 | File over the 400-line guide, or over a `source_size` budget | 8 | 1.5 | 7 | 2/1/5 | **mech** | xtask check: a touched `.rs` file crosses 400 lines, or grows while above 400 (warn); `source_size` budgets checked in `gate quick` | [5513](https://github.com/NeoTech/Camcraft/pull/5513#discussion_r4802711792) [5524](https://github.com/NeoTech/Camcraft/pull/5524#pullrequestreview-6198610649) |
| 15 | New top-level test binary without a placement reason (`ISOLATED` / `SLOW_BINARIES`) | 7 | 1.3 | 3 | 7/0/0 | **mech** | xtask check: a new top-level `crates/*/tests/*.rs` file needs a list entry or a `New test binary:` body line | [5529](https://github.com/NeoTech/Camcraft/pull/5529#pullrequestreview-6198450058) [5676](https://github.com/NeoTech/Camcraft/pull/5676#pullrequestreview-6204864644) |
| 16 | Required heavy or catalog lane red or not run; catalog NC stale | 7 | 1.3 | 5 | 6/1/0 | part | `select.rs` already maps the heavy steps; a bot should run them on the head. Add a check that catalog NC is current | [5702](https://github.com/NeoTech/Camcraft/pull/5702#issuecomment-7452367930) [5807](https://github.com/NeoTech/Camcraft/pull/5807#discussion_r4817100910) |
| 17 | UI cost per frame (a scan, clone or hash on each frame without a cache) | 6 | 1.1 | 6 | 0/3/3 | part | A `frame_cost` counter-test template; otherwise human | [5513](https://github.com/NeoTech/Camcraft/pull/5513#discussion_r4802711763) [5729](https://github.com/NeoTech/Camcraft/pull/5729#discussion_r4813497455) |
| 18 | rustfmt or ordering drift | 6 | 1.1 | 4 | 0/0/6 | **mech** | `cargo fmt --check` on the touched files in `gate quick` and `pr-test.yml` (no gate runs it today) | [5461](https://github.com/NeoTech/Camcraft/pull/5461#discussion_r4802273813) [5542](https://github.com/NeoTech/Camcraft/pull/5542#discussion_r4805531471) |
| 19 | Issue "Wanted" or "Done means" not met | 6 | 1.1 | 1 | 6/0/0 | human | Partly: if "Done means" names a test, check that the test exists | [5558](https://github.com/NeoTech/Camcraft/pull/5558#pullrequestreview-6197489651) |
| 20 | Code placement (a schema component outside `schema.rs`, pure logic in `app`, `pub` test hooks) | 4 | 0.8 | 3 | 2/1/1 | part | xtask check: `#[derive(Component)]` outside `schema.rs` fails | [5714](https://github.com/NeoTech/Camcraft/pull/5714#discussion_r4813041078) [5526](https://github.com/NeoTech/Camcraft/pull/5526#pullrequestreview-6206779176) |

Two types fall below the top 20:

- **Panic path** (`expect`, or `f32::clamp` with crossed bounds): 3 findings, all BLOCKER. Setting `clippy::expect_used`/`unwrap_used` to deny in `[workspace.lints]`, tests excepted, catches most of them.
- **Missing provenance line:** 1 NIT. A header check on each new `.rs` file catches it.

## Estimate

- **Findings a mechanical check could catch:** I counted types 4, 7, 8, 9, 10, 12, 13, 14, 15 and 18, plus the panic and provenance types.
  - All severities: 142 of 524 findings (**27%**).
  - BLOCKER and SHOULD-FIX only: 107 of 406 (26%).
  - One count per PR and type: 82 of 266 (31%).
- **Review rounds:**
  - There were 576 review rounds in total. 134 of them had at least one BLOCKER or SHOULD-FIX.
  - In 38 of those 134 (**28%**), every BLOCKER and SHOULD-FIX was mechanical, so automating these types would have removed the round. That is 6.6% of all rounds.
  - Another 19 rounds have a mechanical finding mixed with human ones. Those rounds would get shorter, but they would still happen.
- **Rounds removed as checks are added** (cumulative, as a share of the 134 finding rounds):

  | After adding | Rounds removed |
  |---|---|
  | Body lint | 6% |
  | + decision-file check | 7.5% |
  | + `Loosened rules` / `Process change` check | 12% |
  | + early trial-merge build | 16% |
  | + clippy in `gate quick` | 17% |
  | + Gates-table sha check | 22% |
  | + screenshot check | 24% |
  | + size, test-binary, fmt and panic checks | 28% |

- **Biggest lever:** one PR-body / process lint covering types 4, 7, 8, 12 and 13, which is about 86 findings. After that, building the trial merge early and adding clippy to `gate quick` (31 findings, all BLOCKER).
- **The partial types** (pins through `cargo mutants`, a version-bump hash, a docs-name check) could add about 5–10 more points. I did not count them above.
- **What stays human:** about 50% of findings (logic and safety defects, docs that disagree with the code, unmet requirements). These are the review's real value.

## Caveats

- **Regex clustering:**
  - The catch-all logic/safety bucket also holds some misfiled docs and process items.
  - Some merge-compile findings are filed under "safety", for example "literal has no `stock_footprint`". So the mechanical count is a lower bound.
- **Clippy count:** its 15 findings come from only 2 PRs that were re-reviewed many times.
- **Round definition:** a round is one review or marker comment from a reviewer. A few label-change notes may be counted as rounds.

