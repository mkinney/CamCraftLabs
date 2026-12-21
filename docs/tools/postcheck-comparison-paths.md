# Program names in post-checker comparisons

The [post-checker](postcheck.md) comparison uses the program paths written in its
list, including leading and trailing spaces or tabs. Previously the comparison
stripped those characters after the checker and interpreter had run. When the
stripped name also existed, it could compare that other program's reports;
a name containing only spaces or tabs was omitted entirely.

Run the existing harness with one relative program path per line:

```sh
sh harness/postcheck-rs274/run.sh programs programs.txt out/check-1 linuxcnc -
```

Use a new output path for each run. Empty lines and lines starting with `#` are
ignored. Spaces are part of the filename, rather than optional list indentation.
A space before `#` makes that line a program path. The final line need not end
with a newline. Do not quote or escape names inside the list: those characters
would be read literally. Keep newline characters out of program names.

The comparison can also read already captured reports:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/check-1/canon out/check-1/postcheck
```

The JSON `program` field retains the selected name. This correction preserves
spaces and tabs; it adds no path validation, report freshness check or proof
that a program is safe to cut. Correct the list if indentation was accidental,
then rerun with fresh output. Existing comparison files are not repaired.

CamCraft fold-in: keep this list behavior with the comparison harness in
CamCraft test tooling. No dependency or control-specific rule is added.
