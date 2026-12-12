# mutation-check

[All tools](../../README.md#utilities)

Asks, for each line a CamCraft PR changed, whether a test would fail if the line were wrong. It runs `cargo-mutants` on the diff and reports each survivor in the shared form. Merged, with a replay on 11 merged PRs (CamCraftLabs#55). It needs `cargo install cargo-mutants --locked`. Full steps: [docs/mutation-check.md](../mutation-check.md).

```sh
python3 -I mutation/mutation_check.py --scratch-clone scratch/cc --head <merge sha> --out scratch/out/<pr>
python3 -I -m unittest discover -s mutation -p 'test_*.py'   # its own tests
```
