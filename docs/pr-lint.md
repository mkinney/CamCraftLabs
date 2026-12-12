# pr-lint: mechanical pre-review checks of a pull request

`pr-lint` reads one pull request before a review starts and reports the
findings a program can check, in the shared findings form
([CamCraftLabs#34](https://github.com/mkinney/CamCraftLabs/issues/34)): the
body names an issue, a decision file when the change is critical, no source
file over 400 lines, no new forbidden Rust API outside tests. It comes from
the shift-left council idea 1 ([CamCraftLabs#5](https://github.com/mkinney/CamCraftLabs/issues/5))
and the velocity council idea 8
([CamCraftLabs#28](https://github.com/mkinney/CamCraftLabs/issues/28));
the tool is [CamCraftLabs#114](https://github.com/mkinney/CamCraftLabs/issues/114).
It only reads: every call it makes is a GET, it never posts, and nothing is
filed on CamCraft. Decisions:
[`docs/decisions/114-pr-lint.md`](decisions/114-pr-lint.md).

## The rules

| Rule | Severity | Checks | Source |
|---|---|---|---|
| `pr/body-ref` | will fail | The body has a `Fixes #N` or `Refs #N` line | AGENTS.md (Work) |
| `pr/decision-file` | costly | The diff touches a critical path (`schema/`, `data/ncfacts/`, `data/support/`, `crates/findings/`, `rules/`, `Cargo.toml`, `Cargo.lock`) and adds no `docs/decisions/` file | AGENTS.md (Decisions: critical ones only) |
| `pr/decision-file-issue` | costly | A `docs/decisions/` file is in the diff but its number is none the body names (the index `docs/decisions/README.md` does not count) | docs/decisions/README.md |
| `pr/file-size` | costly | A changed source file is over 400 lines | AGENTS.md (Code) |
| `pr/forbidden-rust` | will fail | A new line outside tests holds an unwrap, expect or panic call, or an allow attribute | AGENTS.md (Code); council idea 1 for the allow attribute |

The size rule skips docs, data, `.github/`, recorded results, fixtures and the
machine-text types (`.md`, `.jsonl`, `.nc`, `.canon`, `.csv`, `.tsv`,
`.golden`, `Cargo.lock`); a file exactly at 400 lines passes. The forbidden
rule skips test files by path (`tests/`, `*_tests.rs`, `tests.rs`) and reads
the whole new version of each other `.rs` file to tell test code from code
(`#[cfg(test)]` and `#[test]` items, with comments, strings and raw strings
blanked); `unwrap_or`-style calls are not flagged. When a file's new version
cannot be read, the checks that need it skip the file and the command counts
the skips.

## Use

Build it, then lint a pull request (the number; `--repo` defaults to the
`origin` remote of the working directory) or a local unified diff:

```sh
cargo build --release -p pr-lint

# a pull request, read through the gh CLI (read-only):
target/release/pr-lint pr 114 --repo mkinney/CamCraftLabs

# a local diff, with the new file versions read from this tree:
git diff origin/main > /tmp/pr.diff
target/release/pr-lint diff /tmp/pr.diff --root . --body-file /tmp/pr-body.txt

# or pipe a diff on stdin (no body: the body check is skipped, not failed):
git diff origin/main | target/release/pr-lint diff - --root .
```

In diff mode only files inside `--root` are read: a patch path that is
absolute, has a `..` component, or is a link that leads out of the root gets a
warning on stderr and counts as not readable (CamCraftLabs#379).

`--format brief|text|markdown|json` chooses the output (brief is one line per
finding; json is the shared-form report, `schema_version` 1); `--json <out>`
also writes the report to a file. The findings go to stdout, the summary (file
counts, skipped files, the issue numbers the body names) to stderr.

The command exits 0 when the checks ran — findings are warnings, as the
velocity council asks for a new lint — exits 1 with `--gate` when a finding
fires, and exits 2 on a usage or read error. The gate is opt-in until the
false-alarm rate stays low; see the replay.

## Replay on ten merged pull requests

The ten pull requests merged latest at `origin/main` `bc4fc6d` (2026-12-08),
each run with `target/release/pr-lint pr <N> --repo mkinney/CamCraftLabs`
(debug build; wall-clock seconds on one laptop, the time growing with the
files whose content the run fetches, about 0.4 s per file):

| PR | Files | Findings | False alarms | Time (s) |
|---|---|---|---|---|
| #140 | 11 | 0 | 0 | 5.6 |
| #137 | 15 | 0 | 0 | 6.3 |
| #136 | 27 | 0 | 0 | 11.3 |
| #133 | 12 | 0 | 0 | 7.3 |
| #132 | 14 | 0 | 0 | 8.5 |
| #131 | 7 | 0 | 0 | 3.7 |
| #130 | 52 | 0 | 0 | 26.2 |
| #128 | 25 | 0 | 0 | 11.7 |
| #127 | 10 | 0 | 0 | 4.9 |
| #126 | 12 | 0 | 0 | 4.9 |
| **all** | **185** | **0** | **0** | **90.4** |

Every finding was read against the pull request's own files and body to count
false alarms; there were none to count. The ten pull requests are clean on all
five rules, which is the current practice: all ten bodies name issues, the
critical-path change (#126, generated rule sets) carries its decision file
with the matching number, no source file is over 400 lines, and no forbidden
API was added outside tests. The rule that fires is proven by the seeded case
of each rule in `cargo test -p pr-lint` (27 tests).

One observation from an earlier, broader run of the decision-file rule (a file
for any code change, the pre-CamCraftLabs#122 rule): it flagged #137, a code
pull request merged without a decision file. Under the current rule that is
not a finding — #137 decides nothing critical — and the rule now follows the
critical-path list instead.

## Limits

- A line that holds a forbidden pattern anywhere is a hit, including in a
  comment or a string; the replay found none of those in the ten pull
  requests, and a hit in a comment is cheap to fix or to argue away.
- PR mode makes one read-only API call per changed file that a check needs;
  a very large pull request takes proportionally longer (52 files: 26 s).
- The decision-file rule sees paths, not intent: a critical judgement that no
  path shows (an owner decision, a clean-room question) is named in the
  finding's text, and the suggestion says to write the file when unsure.
- The diff reader takes the paths git prints; a path with a quote or a tab in
  its name (git prints those quoted) is not decoded.
