# patch-id-check

A review is for a diff, not for a commit hash (CamCraftLabs#117, velocity council idea 2, [CamCraftLabs#28](velocity/2026-12-06/council-report.md)). When a PR is rebased, or the base branch is merged into it, and the PR's own diff does not change, an old clean review may still hold. patch-id-check takes a PR with its two heads — the head a review was posted on and the current head — and answers **unchanged**, **changed** or **cannot-tell** with git's own `patch-id` and `range-diff` and nothing else. It is the shadow trial the council asked for: the answer is a label suggestion written to a file, nothing is posted on CamCraft PRs, and the maintainer decides.

## Run it

```sh
cargo build -p patch-id-check
# one PR: the head a review was posted on, the current head, and a base-branch anchor
target/debug/patch-id-check check --repo <camcraft-clone> --old <reviewed-head> --new <current-head> --base <base-branch-commit> --out scratch/patch-id-check/suggestion.json
# the replay below (the case file holds one {pr, merge, old, new} JSON object per line)
target/debug/patch-id-check replay --repo <camcraft-clone> --cases patch-id-check/replay-cases.jsonl --out scratch/patch-id-replay
```

The clone is only read: the check runs git plumbing (`rev-parse`, `merge-base`, `rev-list`, `log`, `diff`, `patch-id`, `range-diff`) against it and writes nothing into it. `--base` is a commit on the PR's base branch: for a merged PR, the merge commit's first parent (main at the merge); for an open PR, the head of its base branch. Exit 0 when the check ran, 2 on an error.

## What it does

1. **Resolve the three commits.** The old head, the new head and the base anchor. A head or the base the clone does not have is a cannot-tell, not a stop.
2. **Find each head's fork point.** `git merge-base` of the head and the base anchor: where the branch forked from the base branch. The PR's own commits are the non-merge commits between the fork point and the head.
3. **Refuse what it cannot compare.** A merge in either range that brings in commits the base branch does not have (a side branch, a stacked base) is a cannot-tell: the check compares a linear series of own commits, and so is a merge of more than two parents. A merge of the base branch itself — a refresh of main into the branch — keeps the own commits intact, but git's range-diff and the patch-ids skip merge commits, so they never see what a merge changes on its own. A merge that is new since the reviewed head must therefore be exactly the merge git builds by itself: `git show --remerge-diff <merge>` re-does the merge of its two parents and must print nothing. An amended merge or a resolved conflict prints a diff and is a cannot-tell. A merge the reviewed head already has was part of what the review read, and is the same commit on the new head. An empty range or a commit without a diff (on either side) is a cannot-tell too.
4. **Fingerprint every own commit.** `git diff <commit>^ <commit>` with pinned settings (myers, renames on, `--binary` so a changed binary file changes the fingerprint) piped into `git patch-id --stable`: one fingerprint per commit, and the multiset of fingerprints on each side.
5. **Correspond the two sides.** `git range-diff --no-color <fork-old>..<old> <fork-new>..<new>`: git pairs the commits by patch-id and prints one line per pair — `=` equal, `!` paired but different, `>` added, `<` dropped.
6. **Answer.**

| Verdict | Rule | Meaning |
|---|---|---|
| unchanged | the patch-id multisets are equal and every range-diff line is `=` | the PR's own diff did not change between the two heads |
| changed | a patch-id differs, or a range-diff line is `!`, `>` or `<` | the PR's own diff changed |
| cannot-tell | anything else: a missing commit, a side-branch or octopus merge, a new merge that is not git's own (amended, or a resolved conflict), an empty range, a commit without a diff, a range-diff with no line | a person must judge |

The report also names the transition: **forward** (the new head is a descendant of the old one: commits added or the base branch merged in) or **rewrite** (the history was rewritten: a rebase or a force-push).

## The label file

`check --out` writes the suggestion as JSON (schema 1; the `schema` field grows with a breaking change to these fields): the verdict, one suggested label, the note, and the whole report — the two heads, the base, the two fork points, the transition, one sha, subject and patch-id per own commit on each side, one line per range-diff pair, and the two fingerprint flags. `clean-head` — CamCraft's own label — is suggested only on unchanged; a changed or cannot-tell report suggests no label.

```json
{
  "tool": "patch-id-check",
  "schema": 1,
  "verdict": "unchanged",
  "suggested_label": "clean-head",
  "note": "The PR's own diff is unchanged between the two heads and the head only moved forward: a clean review of the old head counts on the new head (class SAME in CamCraft's review law, a clean merge of main keeps its review). Shadow mode: nothing is posted, the maintainer decides.",
  "report": { "...": "the whole report: verdict, reason, old_head, new_head, base, fork_old, fork_new, transition, commits_old, commits_new, range_diff, patch_ids_equal, range_diff_all_equal" }
}
```

What the suggestion means under CamCraft's review law (`docs/process/review.md`, read through its own words): a review counts when the reviewed head is the current head, "or the commits after it are class SAME or MECHANICAL (**a clean merge of main keeps its review**)". An unchanged forward transition is exactly class SAME: the head only merged the base branch in, its own patches are the same, and a clean review of the old head counts on the new head. An unchanged rewrite — a pure rebase — names no class in the law, and the note says so: a person confirms the carry-over. A changed report defers to the law's classes (a head that follows in class MECHANICAL keeps the review; class DELTA or NEW CODE does not); the check does not classify, so it suggests no label — and no CamCraft label means "stale review", while `needs-rework` would name a blocker that was not found. An open change request wins over every suggestion; the tool never posts and never labels.

## Limits

- The check runs the git it finds on PATH and needs `range-diff`, `patch-id --stable` and `show --remerge-diff` (git 2.36 or later; all documented; the recorded run used git 2.54.0). git runs as an external program; its code is never vendored or linked (AGENTS.md).
- `!` is strict: patch-id ignores whitespace and hunk line numbers, so a change patch-id cannot see — a trailing space inside a hunk — still makes range-diff mark the pair `!` and the verdict changed. The check does not judge whether such a change is mechanical; a person does.
- A merge that brings in commits the base branch does not have (a side branch, a stacked base) is a cannot-tell, not a comparison. CamCraft's merge trains produce these (PR #5702 and #5726 in the replay below).
- The check answers one question: did the PR's own diff change. It does not run tests, read the diff's meaning, or decide the class of a change; those are CamCraft's review law's job.
- Binary files: the fingerprint covers binary payloads (`--binary`), so a changed binary file changes the verdict; a fixture test pins this (without the flag, both sides read "Binary files differ" and a changed binary would pass as unchanged).

## Replay

The question the council asked: on merged PRs that had a re-review after the head moved, how often was the PR's own diff unchanged? The cases ([`patch-id-check/replay-cases.jsonl`](../patch-id-check/replay-cases.jsonl)) and the recorded table ([`patch-id-check/replay-table.md`](../patch-id-check/replay-table.md)).

The window: the 299 most recently created merged PRs of NeoTech/Camcraft at 2026-12-09 (numbers 5477–6257, `gh pr list --state merged`); the reviews of each PR from GitHub's review records; a re-review transition is two consecutive reviews of one PR on different heads. 110 of the 299 PRs had at least one transition: 220 transitions, run against a throwaway clone of CamCraft (read-only source; the merge commits came with a fresh clone of main and every review head was already in it).

**220 cases: 1 unchanged, 114 changed, 105 cannot-tell. 115 forward, 0 rewrite** (a cannot-tell stops before the transition is named, so the 105 carry none).

- **No rebase between re-reviews.** No transition is a rewrite: CamCraft's flow merges the base branch into the PR branch rather than rebasing it — the review law's own "a clean merge of main keeps its review" makes the rebase rare. The strict rebase path (rewrite, same patches, unchanged) is pinned by the crate's fixture tests, not by the replay.
- **Most merge refreshes are not clean.** An earlier run, without the merge guard, counted 69 unchanged merge refreshes. With the guard, 101 transitions hold a new merge of main that is not the merge git builds by itself; every one sampled (6 merges) is a hand-resolved conflict (`remerge CONFLICT` in `git show --remerge-diff`). Range-diff cannot see a conflict resolution, so those 69 were not safe to carry over, and a person must read the resolution. 1 transition (PR #5871) is a plain merge refresh with the same own patches: class SAME, and the tool suggests `clean-head`.
- **The 114 changed**: the own patches differ — mostly commits gained after the review (the diff grew; a new review is needed, or the law's classes decide). The merge guard runs before the comparison, so a transition with both new commits and a non-plain merge is a cannot-tell.
- **The other 4 cannot-tell** are PR #5702 (3 transitions) and PR #5726 (1): in both, the review heads sit after the PR's own merge commit — the branch kept moving after the merge — so the range holds the PR's merge commit, and the check refuses rather than compare a non-linear series.
- **The replay found two parser bugs the fixture tests could not**: git pads the range-diff counter to the width of the larger range (a 23-commit range prints ` 1:` with a leading space) and pads the `-------` placeholder to the sha width (CamCraft's nine-character shas print nine dashes). Both are pinned by tests now; before the fixes, the changed rows of the table mis-read their range-diff.

The same scan over CamCraftLabs' own merged PRs: 86 PRs, exactly one head force-push (PR #12, which had no review at all), and no re-review after a rebase — the case the check answers does not arise in either repository's current flow; the fixture tests carry it.

Re-run with the `replay` command above; it writes `results.json` (every report) and `table.md` under `--out`. The case file pins the shas because CamCraft rewrites main (a merge commit can leave it, as CamCraftLabs#115 found), so a PR number resolved against a moving main is not reproducible; the clone must carry every sha the cases name, and GitHub serves the orphan heads by sha.
