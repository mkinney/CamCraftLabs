---
issue: 117
summary: "patch-id-check: git's patch-id and range-diff run as external programs with pinned config (never vendored or linked), the PR's own diff is the non-merge commits between each head's fork point and the head, the label suggestion (clean-head) goes to a file only on unchanged and nothing is posted, and the replay is a pinned case file of public PR metadata recorded here, not a CI job"
---

## CamCraftLabs#117 - patch-id-check: git's own patch-id and range-diff as external programs, the own diff pinned by the fork point, and a shadow-mode label suggestion in a file

Usage and the replay: [`docs/patch-id-check.md`](../patch-id-check.md); the recorded table: [`patch-id-check/replay-table.md`](../../patch-id-check/replay-table.md).

### git runs as an external program, never vendored or linked

**Decided.** The two fingerprints are the user's git's own: `git patch-id --stable` and `git range-diff --no-color`, run as subprocesses from `crates/patch-id-check/src/git.rs` with a pinned config (`core.quotepath=false`, `diff.algorithm=myers`, `diff.renameLimit=1000`) so two runs on the same commits give the same patch text. The crate shells out and parses the output; the fixture tests run git as the oracle (each commit's patch-id is recomputed with git's own diff piped into git's own patch-id). No new dependency beyond serde/serde_json, which the label file already needs.

**Why.** AGENTS.md: GPL tools are called as external programs, never vendored or linked. The issue names git's own commands ("Compare `git patch-id` and `git range-diff` of the PR's own commits") — they are the definition of the fingerprints, and a second implementation would be one more thing to keep correct. The replay showed where the real risk is: not in the hashing but in reading git's output, which carries repo-dependent padding (the counter width, the sha-width dash placeholder) — two bugs the first run found and tests now pin.

**Dropped.** A pure-Rust reimplementation of patch-id and range-diff: the diff and pairing algorithms are git's, a reimplementation would drift from the commands the issue names, and it would add the algorithms' licence question on top. A Rust git library: a new dependency with its own licence and maintenance surface, for what the git on PATH already does.

**Cost to change.** Low. The subprocess layer is one module; swapping the fingerprints for another tool is a module rewrite plus the fixture oracle.

### The PR's own diff: the base anchor, the fork point, and the own commits

**Decided.** `--base` is a commit on the PR's base branch (a merged PR: the merge commit's first parent, main at the merge; an open PR: the head of its base branch). Each head's fork point is `git merge-base(head, base)`; the PR's own commits are the non-merge commits of `fork..head`. A merge whose second parent is on the base branch — a clean refresh of main into the branch — keeps the own-commit list intact (git's range-diff skips merge commits); a merge that brings in commits the base branch does not have (a side branch, a stacked base) is a cannot-tell. A commit's fingerprint is `git patch-id --stable` over `git diff <commit>^ <commit>` with `--binary`, renames on and context 3.

**Why.** The issue's question is whether the PR's own diff still stands — the diff against the base branch the PR forked from, not against a moving main tip (the same reason as pin-check's base choice, CamCraftLabs#115). The merge guard keeps "a linear series of own commits" true: a clean merge of main adds no own commits (the review law's class SAME), but a side-branch merge does, and the check refuses rather than compare something that is not a series — the replay's 4 cannot-tell rows are exactly CamCraft merge-train cases of this kind. `--binary`: without it a binary file's patch reads "Binary files differ" on both sides and a changed binary would pass as unchanged; a fixture test pins the flag.

**Dropped.** The base as the merge commit itself, or the main tip at clone time: the tip moves (CamCraft merges trains) and the fork point would depend on when the check ran. Counting merge commits as own commits: a refresh merge would add "own commits" that are not the PR's work. Refusing every merge, clean refreshes included: the replay's unchanged set is exactly the clean refreshes — the most common carry-over case in CamCraft's flow.

**Cost to change.** Low. The fork-point and own-commit derivation is one function; a different base definition is an argument change (`--base`).

### Three answers, and the label suggestion only on unchanged

**Decided.** unchanged = the patch-id multisets are equal and every range-diff line is `=`; changed = a patch-id differs, or a line is `!`, `>` or `<`; cannot-tell = anything else (a missing commit, a side-branch merge, an empty range, a commit without a diff, a range-diff with no line). The suggestion file carries `clean-head` only on unchanged, with a note that names CamCraft's review law: an unchanged forward transition is class SAME (a clean merge of main keeps its review); an unchanged rewrite names no class in the law, so a person confirms; a changed report defers to the law's classes (MECHANICAL keeps a review, DELTA and NEW CODE do not) and suggests no label. Shadow mode per the issue and the council: the file is the output, nothing is posted on CamCraft PRs, the maintainer decides.

**Why.** Both fingerprints must agree: patch-id alone would call a whitespace-only change unchanged (it ignores whitespace and line numbers) — range-diff's `!` catches it; the multisets alone would miss a correspondence change — range-diff's lines carry it. A range-diff with no line for two non-empty ranges is not a thing git does; an empty parse means the output is not what the check expects, so the check says cannot-tell rather than invent a verdict. `clean-head` only on unchanged: the law keeps a review for SAME and MECHANICAL heads; the check knows SAME (forward, identical own patches) and suggests it, but MECHANICAL needs a judgment the deterministic check does not make — so a changed report suggests nothing rather than a label that could be wrong in either direction, and `needs-rework` would name a blocker that was not found.

**Dropped.** A "probably unchanged" middle answer: the issue names three answers, and a shadow trial needs answers a person can act on. Treating `!` as unchanged (patch-id equal): the diff text changed; the strict answer defers to a person. Suggesting a label on changed: see above — the law's class decides, not this check.

**Cost to change.** Low. The verdict is one match in `check`; the note strings are one function in `label.rs`.

### The replay is a pinned case file of public metadata, recorded here, not a CI job

**Decided.** `patch-id-check/replay-cases.jsonl` holds one JSON object per re-review transition of merged CamCraft PRs — `{pr, merge, old, new}`, PR numbers and commit shas, nothing else — and the recorded table is `patch-id-check/replay-table.md`, with the summary in the doc page. The crate's own tests (fixture repositories, git as the oracle, every answer of the issue) run in CI with the rest of the workspace; the replay itself runs by hand on a CamCraft clone and is recorded, as pin-check's and the mutation check's replays are.

**Why.** The issue's Done means is the table, not a nightly job. The case file is public metadata — PR numbers and commit shas of a public repository, the same kind of data CamCraftLabs#31 committed as TUI fixtures — no CamCraft code, no `testdata/models`, nothing from the maintainer's private files. The shas are pinned because CamCraft rewrites main (a merge commit can leave it — CamCraftLabs#115's finding), so a PR number resolved against a moving main is not reproducible. A CI replay would need a CamCraft clone and every review head on every run; GitHub serves the orphan heads by sha, but the table moves as PRs merge and a moving table is not an audit — the run's `results.json` stays in the gitignored scratch, and the recorded snapshot is the evidence.

**Dropped.** Resolving PR numbers against `upstream/main` at run time: breaks when a merge leaves main. Committing the full `results.json` (every report): the table, the case file and the doc summary carry the evidence; the reports stay in the run's scratch. A nightly replay job: a moving table reports nothing; the job reports the link to what it made.

**Cost to change.** Low. The case file is data; a new window is a new file (or a re-run of the scan) plus a new recorded table.
