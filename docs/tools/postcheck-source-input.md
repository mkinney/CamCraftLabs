# Repair a harness source input

Run `harness/postcheck-rs274/run.sh` with a readable UTF-8 program for every
selected list entry. Missing files, directories and invalid UTF-8 stop the run
with status 2 before output reservation, Cargo or the interpreter. The message
names the source and gives the OS reason or `expected UTF-8`.

Correct the path in the list, restore file access, or save the program as UTF-8.
Retry with the same output path: this preflight refusal creates no output parent
or run directory. Spaces and tabs in entries remain part of the filename;
comments begin with `#` in the first column.

The checker still reads each source after preflight. A concurrent edit or access
change can fail later, after output reservation. Keep that run for diagnosis and
choose a fresh output path for the next attempt. Preflight checks readability
and encoding only; it does not validate machining safety or execute the program.
