# patch-id-check

[All tools](../../README.md#utilities)

Does a review still apply after the head moved? A review is for a diff, not a commit hash: patch-id-check takes a PR with its two heads — the head a review was posted on and the current head — and answers unchanged, changed or cannot-tell with git's own `patch-id` and `range-diff` and nothing else, writing a label suggestion to a file. Shadow mode: nothing is posted on CamCraft PRs; the maintainer decides (CamCraftLabs#117). The replay over 220 re-review transitions of merged CamCraft PRs: 1 unchanged (a plain merge of main — class SAME), 114 changed, 105 cannot-tell, and no rebase between re-reviews at all. 101 of the cannot-tell hold a new merge of main that is not the merge git builds by itself (each one sampled is a hand-resolved conflict), which range-diff cannot see, so a person reads it. Full steps, limits, the label file and the replay table: [docs/patch-id-check.md](../patch-id-check.md).

```sh
cargo run -p patch-id-check -- check --repo <camcraft-clone> --old <reviewed-head> --new <current-head> --base <base-branch-commit> --out scratch/patch-id-check/suggestion.json
cargo run -p patch-id-check -- replay --repo <camcraft-clone> --cases patch-id-check/replay-cases.jsonl --out scratch/patch-id-replay
```
