# Compare each selected program once

The saved-report comparator processes a repeated literal program path once:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

For this `programs.txt`:

```text
second.nc
part.nc
second.nc
```

The command prints two program summaries and writes two `results` entries in
`out/postcheck/compare.json`, ordered `second.nc`, then `part.nc`. Repeating a
path cannot multiply the same agreement or difference in the saved results.
The list file is left intact. Comments and empty lines are still ignored.

Only identical path strings are combined. Spaces and case remain significant;
`part.nc`, ` part.nc`, `part.nc ` and `PART.nc` are distinct selections. Path
aliases such as `part.nc` and `./part.nc` are not combined, and symlinks are not
resolved to establish identity.

Repeated paths with missing evidence produce one missing-input entry and
status 2. Completed comparisons still return status 0 for differences. Check
the exit status before consuming a saved report. This changes the standalone
saved-report comparator; the shell runner and interpreter lane still receive
their original program selections. This does not establish evidence freshness,
interpreter completion or machine safety.

Run the synthetic regression suite without an interpreter or machine:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py'
```
