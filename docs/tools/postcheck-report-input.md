# Refused checker reports in rs274 comparisons

The saved-report comparison command validates checker findings before counting
errors:

```sh
python3 -I harness/postcheck-rs274/compare.py programs programs.txt out/canon out/postcheck
```

Each selected program needs its checker report at
`out/postcheck/<program>.json`. The report must be a JSON object with a
`findings` array. Every finding, including warnings, needs:

- `severity`: exactly `error` or `warning`, matching the checker CLI.
- `line`: an integer from 1 through the program's number of source lines.
- `check`: a nonempty string identifying the check.
- `message`: a string.

Report objects, including extra metadata, must have unique keys, finite JSON
numbers and valid Unicode strings. Duplicate keys, `NaN`, infinities, numeric
overflow and escaped lone surrogates are refused. Source lines follow the Rust
checker: LF and CRLF delimit lines, and a final newline adds no empty line.
Form feeds, lone carriage returns and Unicode separators do not delimit lines.
Interpreter diagnostics use the same boundaries and preserve these characters
inside a block, so a partial block cannot falsely match another source line.
Report values deeper than 128 edges from the root are refused with a nesting
diagnostic; JSON decoder recursion failures receive the same input-error status.

For example, a saved finding with `"severity": "Error"` used to disappear
from the error count. It now refuses comparison rather than printing zero
checker errors. JSON decoding errors, malformed finding records and invalid
line numbers are also refused. Additional report and finding fields remain
accepted; this validates the fields used for comparison, not the complete
Rust report schema. Coverage and citation contents are not validated here.

Present checker reports are validated even when interpreter output is missing.
A missing checker report, or a valid report with missing interpreter output,
retains the missing-input result and returns status 2, following the
[missing-evidence policy](postcheck-missing-evidence.md).

An invalid checker report returns status 2 and names its path and, for finding
errors, its 1-based array position and invalid field. No program comparison
summary is printed and `compare.json` is neither created nor replaced. An
existing `compare.json` therefore still describes the previous run: callers
must check the command's exit status before consuming it.

Regenerate an invalid report using the checker CLI and the same program input,
then retry the comparison. Do not relabel an unknown severity to suppress an
error. Valid warnings remain excluded from the error count; valid error
differences still return status 0 under the harness's existing non-blocking
comparison policy. A successful comparison does not establish machine safety,
report freshness or that both tools diagnosed the same cause.

The regressions use synthetic programs and JSON, without running LinuxCNC:

```sh
python3 -I -m unittest discover -s harness/postcheck-rs274 -p 'test_*.py'
```
