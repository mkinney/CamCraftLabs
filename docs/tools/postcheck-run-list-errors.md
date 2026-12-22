# Recover from a harness program-list error

Run the comparison harness with a UTF-8 file containing one relative program path
per line:

```sh
sh harness/postcheck-rs274/run.sh programs programs.txt out/new-run linuxcnc -
```

If the list is missing, is a directory, cannot be read or contains invalid UTF-8,
the harness exits 2 with `cannot read program list` and a recovery hint. Fix the
named file and retry the command. This input check happens before creating the
output directory or running the checker or interpreter, so the same unused output
path remains available for the retry.

This check establishes readability and encoding only. It does not establish that
the listed programs exist or that the G-code is valid. Empty selections are still
refused by the existing selection check. A file changed after validation can still
fail during the later shell read; no concurrent-writer guarantees are made.

The standalone comparator has its own input handling. This guide describes only
the shell harness. No machine execution or new control coverage is implied.
