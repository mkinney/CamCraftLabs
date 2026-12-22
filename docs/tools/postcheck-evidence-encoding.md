# UTF-8 evidence for post-checker comparisons

Compare saved checker findings with the external interpreter's output:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

Selected programs and interpreter output must be valid UTF-8. Previously the
comparison replaced invalid bytes with the replacement character, so two
different byte sequences could look like the same block and count as agreement.
The comparison now returns status 2 and names the invalid program or rs274
output file. Invalid bytes in a diagnostic message are also refused.

No comparison summary is printed and `compare.json` is neither created nor
replaced when evidence decoding fails. A previous report can therefore remain
on disk: always check the command's exit status before consuming it. Inputs
are never rewritten. A missing report or interpreter output keeps the existing
missing-evidence behavior; no agreement is computed for that program.

Check the named file's origin and encoding, then regenerate consistent program,
checker and interpreter evidence in a fresh run directory. Do not replace or
drop undecodable bytes just to make the comparison pass. The comparator does
not guess legacy encodings or prove that reports are fresh.

Valid Unicode comments, including a literal replacement character, remain
supported. LF and CRLF still delimit source and diagnostic lines. Completed
comparisons still return status 0 on differences; agreement is a comparison
result, not a machine-safety certificate.

The regression suite uses our own synthetic programs, JSON and diagnostics:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py'
```
