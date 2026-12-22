# Recover from a harness program-root error

```sh
sh harness/postcheck-rs274/run.sh programs programs.txt out/new-run linuxcnc -
```

The first argument must name a directory the current user can enter. A missing
path, regular file, inaccessible directory or symlink loop returns status 2 with
`cannot enter program root`, the supplied path and a recovery hint. Check the
path and access permissions, then retry with an accessible program directory.
The harness has not reserved the output directory or started the checker or
interpreter, so the unused output path is available for retry.

This check establishes directory access only. Listed programs can still be
missing or unreadable, and concurrent filesystem changes can still fail later.
It does not validate G-code or establish interpreter acceptance. Physical path
resolution and preservation of trailing line breaks are unchanged.
