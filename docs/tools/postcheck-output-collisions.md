# Keep comparison output separate from evidence

The saved-evidence comparator writes its summary to
`<postcheck-dir>/compare.json`. A selected program named `compare` also stores
its checker findings there. Previously a successful comparison overwrote those
findings with the summary, making the evidence unusable for a repeat comparison.

The comparator now refuses any summary path that names a selected program,
the program list, interpreter output or checker report. It checks resolved
paths and existing file identity, including symlinks and hard links. Refusal
returns status 2, names the collision, prints no summary and preserves all
inputs and any existing summary.

Rename a program named `compare` (for example, to `compare.nc`), update the
list and regenerate both kinds of evidence in a fresh run directory. For an
alias between directories or files, use separate evidence directories without
the alias. Do not edit the saved JSON to make it pass. Run the comparator again:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

This guard applies to the comparator, including when called at the end of
`run.sh`; it does not prevent earlier harness writes or concurrent changes to
paths. Check the exit status before consuming a saved summary. Completed
comparisons still return 0 on differences and do not certify machine safety.
