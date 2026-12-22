# Compare at least one program

The rs274 comparison command refuses a list containing only empty lines and
comments (lines beginning with `#`). It prints `no programs selected` to stderr
and exits 2 before writing a report or creating the postcheck output directory.
An existing `compare.json` is preserved; it describes an earlier invocation,
not the refused run. Check the command's exit status before using saved results.

Add at least one relative program path to the list, with matching interpreter
and checker reports, then run:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

A completed comparison still exits 0 even when the tools disagree. This check
establishes that a program was selected; it does not establish machine safety,
report freshness or complete control coverage. The shell harness propagates
the comparison failure through `set -e`; its earlier build/interpreter steps
may already have produced files. Retry the harness with a fresh output path.
