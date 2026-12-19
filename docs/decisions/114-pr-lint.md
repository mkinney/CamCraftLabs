---
issue: 114
summary: "pr-lint: a workspace crate with five pre-review checks (body references, decision file on critical paths and its issue number, 400-line files, forbidden Rust APIs outside tests), warning-only by default with an opt-in gate, no new dependency; replay on the ten latest merged pull requests: 0 findings, 0 false alarms"
---

## CamCraftLabs#114 - pr-lint: mechanical pre-review checks of a pull request

Follows the shift-left council idea 1 (CamCraftLabs#5) and the velocity council
idea 8 (CamCraftLabs#28): the mechanical part of the pre-review gate. The tool
only reads a pull request; it never posts, and nothing is filed on CamCraft.
Usage and the replay: [`docs/pr-lint.md`](../pr-lint.md).

### A new workspace crate, no new dependency

**Decided.** `crates/pr-lint` is a Rust crate of this workspace. It reads a
pull request through the `gh` CLI (`gh api`, `gh pr diff`) and a local unified
diff on its own; `git remote get-url` names the repository of the working
directory. Findings are emitted in the shared form through the `findings`
crate. The only dependencies are `findings` (a path crate), `serde` and
`serde_json` (already workspace dependencies). The CLI is hand-parsed, as
nc-lint's is.

**Why.** The checks are Rust-shaped (diff hunks, Rust test regions, a 400-line
count over source files), and `cargo test --all` in CI then runs the tests with
no new workflow. `gh` runs as a separate program, as the pilot runs rs274, so
there is no HTTP dependency and the user's own read-only login does the
authentication. A hand-parsed CLI keeps the dependency count at zero, the way
every other crate here does it.

**Dropped.** A Python tool like `hygiene/`: the diff and test-region readers
would be rewritten at fold-in, and its CI job would be a second Python lane.
An `xtask` (the council report's name for it): this repo has no xtask, and a
crate matches the other eighteen. `clap` or `reqwest`: dependencies for what
nc-lint does without. Wiring the tool into a CI gate job now: the velocity
council says start warning-only, so the command ships with `--gate` as an
opt-in and no workflow runs it yet.

**Cost to change.** Low. The checks are pure functions of `LintInput`; a
different front end (a CI job, the review TUI) calls `checks::lint` directly.

### Five rules, warning-only by default

**Decided.** The rules are `pr/body-ref` (the body has `Fixes #N` or `Refs
#N`), `pr/decision-file` and `pr/decision-file-issue` (a decision file when
the diff changes a critical area, and its number is one the body names),
`pr/file-size` (no source file over 400 lines) and `pr/forbidden-rust` (no new
unwrap, expect, panic call or lint-suppression attribute outside tests).
Severity: the two rules AGENTS.md states as hard lines (`pr/body-ref`,
`pr/forbidden-rust`) are `will_fail`; the rest are `costly`. The command
prints findings and exits 0 by default; `--gate` exits 1 when a finding fires;
a read or usage error exits 2.

**Why.** AGENTS.md (Work) requires `Fixes #N`/`Refs #N` and forbids the calls
outside tests, so a violation is a line the review will bounce; the other two
are quality rules whose breach costs rework. Warning-only by default follows
the velocity council's "lints that fail closed on false positives; start
warning-only": the replay below is the evidence that makes `--gate` safe to
turn on later. `unwrap_or`-style calls are not flagged: only the forbidden
spellings are.

**Dropped.** `todo!`/`unimplemented!` and `#[expect]`: not in the issue's
list; they can join `pr/forbidden-rust` as one fragment each later. Running
clippy with the `unwrap_used` restriction lints instead of a diff scan: that
is CamCraft's process choice (rule class T), and the issue asks for a ratchet
on the diff only. A severity of `unsafe` for the forbidden calls: they stop a
program, they do not cut a part.

**Cost to change.** Low. One fragment per new token in `forbidden.rs`; one
match arm per new rule in `checks.rs`.

### The decision-file rule follows the critical-path list, not "any code"

**Decided.** `pr/decision-file` fires when the diff touches a path AGENTS.md
names among the critical decisions as far as a path can tell: `schema/`,
`data/ncfacts/`, `data/support/`, `crates/findings/` (data formats and schemas
others depend on, the findings form), `rules/` (the rules of what G-code is
accepted) and `Cargo.toml`/`Cargo.lock` (the dependency and licence surface).
Ordinary code changes do not fire it. `pr/decision-file-issue` fires when a
decision file is in the diff but its number is none the body names (the index
file `docs/decisions/README.md` is excluded from both).

**Why.** AGENTS.md ("Decisions: critical ones only", changed by CamCraftLabs#122)
asks for a file only for the critical decisions and says everything else needs
none. A rule that fired on any code change would flag pull requests like
CamCraftLabs#137, merged without a file under the current rule, and would be a
false alarm by definition. The critical areas that a path cannot show (an owner
decision, a clean-room judgement) are named in the finding's text, and the
suggestion says: if unsure whether it is critical, write the file.

**Dropped.** The old any-code heuristic (a file for every non-docs change): it
matches the pre-#122 rule and would be noise now. Parsing the body for
intent ("this decides X"): bodies are free text; the path list is the part a
program can check without guessing.

**Cost to change.** Low. The list is one function (`is_critical_path`); moving
a path in or out is one line.

### File size: over 400 lines, with a documented exclusion list

**Decided.** `pr/file-size` counts the lines of the new version of every
changed file and flags over 400 (AGENTS.md: "Files stay under 400 lines"; the
issue: "no source file over 400 lines"). Excluded: `docs/`, `data/`,
`.github/`, paths holding `/results/`, `/fixtures/` or `/testdata/`,
`Cargo.lock`, and the `.md`, `.jsonl`, `.nc`, `.canon`, `.csv`, `.tsv`,
`.golden` types. When the new version cannot be read (a PR whose file is gone,
a diff without its tree), the diff's hunk bound is used and the finding says
"at least N lines".

**Why.** The 400-line rule sits under AGENTS.md's "Code" section; the excluded
kinds are machine text and recorded output (claims files, posted programs,
recorded runs, fixtures) that the rule was never meant for, and the repo
itself carries none of them over the limit in source. A file exactly at 400
lines passes: the rule is "under 400", the finding is "over 400".

**Dropped.** Checking every text file including docs and data: the repo's own
`docs/ncfacts-audit.md` (971 lines) and `data/` would fire on every edit, and
the review would learn to ignore the rule. Counting only added lines instead
of the whole file: a 500-line file edited at line 50 would pass, which is not
what the rule says.

**Cost to change.** Low. One function (`size_checked`); the list is data enough
to live in code.

### The forbidden scan reads the file, not only the diff

**Decided.** `pr/forbidden-rust` scans the lines the diff adds, in `.rs` files
that are not test files by path (`tests/`, `*_tests.rs`, `tests.rs`). Whether
an added line is inside test code is decided from the whole new version of the
file: a small scanner blanks comments, strings, char literals and raw strings,
then takes the span of every `#[cfg(test)]` or `#[test]` item by brace
matching. The patterns are stored as two fragments each (`.unwrap` + `(`), so
this crate's own source never holds a full pattern and pr-lint passes its own
check; the finding names are plain words for the same reason. When the file's
content cannot be read, the check is skipped for that file and the count is
reported, not guessed.

**Why.** "Outside tests" cannot be answered from a diff alone: a hunk never
shows whether it sits in a `#[cfg(test)]` module twenty hunks above. Reading
the new version answers it exactly, and PR mode fetches it with one read-only
`gh api` contents call per file that a check needs. The fragment storage keeps
the tool self-consistent: its own source is part of every dogfood run.

**Dropped.** Diff-context heuristics for the test region (look for
`#[cfg(test)]` in the hunk): unreliable across hunks, and a wrong answer is a
false alarm on real code. Fetching every changed file's content always: the
exclusions and the test paths make most files unnecessary, and the replay time
grows with the files fetched. Comment and string false positives: kept for
v1 (a line that holds the pattern anywhere is a hit); the replay measures them
and the fix (blank comments and strings in the scan) is the scanner above,
applied to the added line's file.

**Cost to change.** Low. The scanner is one module (`forbidden.rs`); a new
pattern is one fragment pair.

### The replay: the ten most recent merged pull requests

**Decided.** The replay runs the tool over the ten pull requests merged latest
at `origin/main` `bc4fc6d` (CamCraftLabs#126 to #140), one command each, and
records in `docs/pr-lint.md` the findings, the false-alarm judgement of each
finding (read against the pull request's own files and body) and the wall time.
The raw per-PR JSON stays in the run's temporary directory; the table and the
commands are the record.

**Why.** The issue asks for the counts on merged pull requests, and the latest
ten are the current practice: they show what the gate would say about PRs
written under today's rules. Judging every finding by hand is the only way to
count false alarms honestly; a tool cannot do it for itself.

**Dropped.** Committing the raw JSON of all ten runs: the table plus the
commands reproduce it, and recorded outputs belong in `pilot/` with a driver,
which this does not yet need. A larger sample: the issue names ten, and the
time per PR grows with the files fetched (about 0.4 s per file in PR mode).

**Cost to change.** Low. Re-running is the command in the doc page; a bigger
sample is a longer list.
