# Retry after an empty program list

Run the cross-check with `sh harness/postcheck-rs274/run.sh PROGRAMS LIST OUTPUT CONTROL`.
If LIST has only blank lines or lines beginning with `#`, the harness exits with
status 2 before creating OUTPUT or its parent directories and before starting tools.
Add a program path relative to PROGRAMS to LIST, then retry the same command and
output path. A last line without a newline is accepted. Spaces and tabs belong
to filenames; they are not treated as empty lines.

The harness checks the list again after reserving output. Concurrent edits to the
list can still leave a reserved directory; choose a fresh output path in that case.
This check does not validate the selected programs or their G-code.
