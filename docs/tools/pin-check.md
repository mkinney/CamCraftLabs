# pin-check

[All tools](../../README.md#utilities)

Asks, for a CamCraft `fix` PR, whether its new tests fail on the PR's base commit: a test that passes before the fix does not pin it. It copies only the PR's test changes onto the base commit in a throwaway clone (the CamCraft clone is only read), runs the named tests there, and reports one of: fails on the parent (good), passes on the parent (does not pin), does not compile on the parent (needs a human look) — each as a finding in the shared form. It posts nothing on CamCraft PRs. Merged (CamCraftLabs#115), with a replay on 10 merged fix PRs. Full steps, limits and the table: [docs/pin-check.md](../pin-check.md).

```sh
cargo run -p pin-check -- run --camcraft <camcraft-clone> --pr <N> --out scratch/pin-check
cargo run -p pin-check -- replay --camcraft <camcraft-clone> --list pin-check/replay-prs.txt --out scratch/pin-replay
```
