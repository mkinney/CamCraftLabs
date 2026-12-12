# pr-lint

[All tools](../../README.md#utilities)

Five mechanical checks of one pull request, before a review starts: the body names an issue (`Fixes`/`Refs`), a decision file when the diff changes a critical area, no source file over 400 lines, no new unwrap, expect, panic or allow attribute outside tests. Findings come in the shared form; the tool only reads and never posts. New (CamCraftLabs#114). See [docs/pr-lint.md](../pr-lint.md), with a replay on ten merged pull requests.

```sh
target/release/pr-lint pr <N> --repo mkinney/CamCraftLabs   # or: pr-lint diff <patch> --root .
```
