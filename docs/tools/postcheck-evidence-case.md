# Case matching in saved post-check comparisons

Run the existing comparison on reports from the same program inputs:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

Block lookup ignores ASCII letter case and surrounding whitespace. Non-ASCII
characters remain distinct: `G1 X1 (straße)` does not match `G1 X1 (strasse)`.
Identical non-ASCII comments still match when only ASCII code case changes.

If the interpreter text differs this way, the error stays in `rs274_unlocated`
with reason `block-not-found`, and checker findings stay in `postcheck_only`.
Two distinct Unicode blocks no longer become ambiguous merely because Unicode
uppercasing would merge them. Inspect the original program and interpreter
output to resolve uncertainty; do not rewrite evidence to force agreement.

A completed comparison still returns status 0 even when errors are unlocated.
The report is diagnostic evidence, not approval to run a machine. This policy
does not assert that any control accepts Unicode input.
