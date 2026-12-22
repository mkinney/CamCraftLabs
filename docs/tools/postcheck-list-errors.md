# Recovering from an unreadable comparison list

The standalone comparator reads a UTF-8 list of program paths:

```sh
python3 -I harness/postcheck-rs274/compare.py PROGRAM_ROOT LIST CANON_DIR POSTCHECK_DIR
```

If `LIST` is missing, names a directory, cannot be opened, or contains invalid
UTF-8, the command returns status 2 and prints `cannot read program list` with
the list path and reason. It prints no comparison summaries and leaves any
existing `compare.json` untouched; it creates no output directory.

Check the list path and read permissions, or save the list as UTF-8, then rerun
the command. List entries retain the boundaries described in
[Program list boundaries](postcheck-list-boundaries.md). This error handling is
for the standalone comparator; the shell runner has its own input setup.
