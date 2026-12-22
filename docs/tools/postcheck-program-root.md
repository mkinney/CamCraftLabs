# Program-root directory names

The postcheck comparison harness preserves a trailing newline in its
`programs-root` directory argument. Its rs274 lane preserves the same directory
when archiving inputs for the external container. Previously shell path capture
could silently select a sibling directory without that newline.

Use the usual command with quoted path arguments:

```sh
sh harness/postcheck-rs274/run.sh "$programs_root" "$list_file" "$fresh_output" linuxcnc -
```

This corrects program-root selection only. Program list entries remain one path
per line, so an individual program filename cannot contain a newline. Other
path arguments are outside this change. No control facts or findings change.
