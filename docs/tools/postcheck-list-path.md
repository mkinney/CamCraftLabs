# Selecting a program list with a newline in its path

Run the comparison harness with a quoted list-file argument:

```sh
harness/postcheck-rs274/run.sh programs "$selection" fresh-output linuxcnc -
```

The harness preserves the selected list's complete path, including trailing
newlines in its directory name or filename. A sibling whose name lacks that
newline cannot silently replace the selection. The normalized program list is
saved as `fresh-output/programs.txt` for inspection.

This handles the path to the list. Entries inside the list remain one program
path per line; program filenames containing newlines cannot be represented.
