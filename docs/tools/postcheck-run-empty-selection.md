# Empty program lists in the post-checker harness

Run the comparison harness with a fresh output directory:

```sh
sh harness/postcheck-rs274/run.sh programs programs.txt out/check-1 linuxcnc -
```

The list contains one relative program filename per line. Empty lines and
lines beginning with `#` are ignored. If no programs remain, the runner prints
`postcheck: no programs selected; add a program path to the list; see docs/tools/postcheck-empty-list-retry.md`
and exits 2 before creating the output directory or its parents, and
before building or executing the checker or invoking the interpreter lane.

Add at least one program path, then rerun with the same output path. The early
refusal leaves no output directory or comparison report. The runner checks the
list again after reserving output; a concurrent edit can still leave an output
directory and empty `programs.txt`. Choose a different fresh output path in that
case. See [retry after an empty list](postcheck-empty-list-retry.md).

Whitespace is part of a filename; a line containing spaces is not an empty line.
A final newline is optional.

The comparator also retains its empty-selection check for direct invocation.
Completed comparisons still report disagreements without blocking. See the
[post-checker guide](postcheck.md) for prerequisites and interpretation.

Regression checks use our synthetic reports and subprocess stubs:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py'
```
