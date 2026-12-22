# Choose an accessible harness output parent

Run the comparison harness with a fresh output directory:

```sh
sh harness/postcheck-rs274/run.sh programs programs.txt results/run-1 linuxcnc -
```

If the parent (`results` here) cannot be created or used as a directory, the
harness names it, asks for a writable directory, and exits with status 2 before
reserving the run directory or starting the checker or interpreter. This applies
to both `sh` and `bash`. Existing files and symlinks are kept.

Check whether a parent component is a regular file, a broken symlink or a symlink
loop. Select another location, or repair that component after preserving anything
you need. For access or storage failures, restore directory access or free space,
then retry with a fresh run path. The harness does not repair permissions or links.
Earlier parent components may have been created before a deeper component fails.
An existing parent without write or search access also gets this advice, with the
operating system reason. Restore access and retry the same fresh run path.

A successful parent check does not guarantee later writes: disk space,
permissions and paths can change during a run. The existing refusal to reuse a
run directory still applies. No G-code is validated by this directory check.
