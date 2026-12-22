# Whitespace in saved post-check comparisons

Compare saved evidence from the same program input:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

Block lookup trims the same Unicode whitespace as the Rust checker and ignores
ASCII letter case. Four control characters, U+001C through U+001F, remain part
of the evidence. Python's default whitespace trimming used to remove them,
so different blocks could count as agreement, or identical blocks could
become ambiguous after trimming. For example, a block ending in U+001F no
longer matches an otherwise identical block without that character.

When those blocks differ, the interpreter error stays in `rs274_unlocated`
with reason `block-not-found`, and checker findings stay in `postcheck_only`.
If both inputs contain the same characters, their exact source line can still
be located. Interpreter messages retain these characters too. A diagnostic
containing only one of them is retained as an unlocated error; a line that
resembles canonical output but uses one of them as whitespace is retained
as a diagnostic rather than discarded.

Review the original bytes of the program and interpreter output when this
leaves an error unlocated. Regenerate both sets of evidence from the intended
program in a fresh run directory if they came from different inputs. Do not
remove characters just to force agreement. The comparator leaves input files
unchanged and does not prove evidence freshness or interpreter completion.

Spaces, tabs, CRLF and the checker's other Unicode whitespace remain supported.
The JSON format and exit statuses are unchanged: completed comparisons return
0 even on differences. Agreement establishes an error on the same source line,
not the same cause or permission to run a machine. This matching policy makes
no claim that a particular control accepts these characters.

The synthetic regressions need no interpreter or machine:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_evidence_whitespace.py'
```
