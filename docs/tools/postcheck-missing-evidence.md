# Missing reports in a post-check comparison

The comparison command refuses to report successful completion when a listed
program lacks either its interpreter `.canon` file or its checker `.json` file:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

Exit status 2 means evidence is missing. The console names the program and absent
paths; `out/postcheck/compare.json` retains its existing `missing` entries, along
with results for programs whose reports are present. Do not treat that partial
report as a completed comparison. Regenerate both reports for the same program
inputs using a fresh output directory, then compare again.

Status 0 still allows differences between completed reports, including unlocated
interpreter errors. It does not approve a program for machine use. An empty
interpreter report is valid evidence of no interpreter errors under the existing
text format; this check cannot detect truncated reports, stale reports supplied
manually, or a missing program in the list itself. Other read or parse failures
remain Python errors with a nonzero exit status.

The shell runner propagates comparison failure through its existing `set -e`.
No interpreter code is imported or linked; this command reads report files only.

See [case matching in saved comparisons](postcheck-evidence-case.md) for how
interpreter blocks are located without merging distinct Unicode text.
