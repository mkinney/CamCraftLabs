---
issue: 663
summary: "Refuse malformed checker findings before comparing saved rs274 evidence"
---

## CamCraftLabs#663 - Validate checker findings before filtering errors

**Decided.** The saved-report comparison requires a report object with a
`findings` array. Every row must be an object with severity `error` or
`warning`, a strictly integer source line in the selected program's 1-based
range, a nonempty string check identifier and a string message. Boolean and
floating-point line numbers are refused. All rows are validated before error
filtering, including warnings. Unknown metadata remains accepted. This is a
boundary for consumed finding fields, not a full report-schema validator.
JSON objects throughout the report must have unique keys; all numbers must be
finite and strings must contain Unicode scalar values. This also applies to
extra metadata. Source locations and block matching use LF/CRLF boundaries,
matching Rust `str::lines`; other separators and a trailing newline add no line.
Interpreter diagnostic parsing follows those same boundaries, with raw reads
preserving lone carriage returns inside blocks. Splitting a diagnostic at form
feeds or Unicode separators can invent an agreement with a partial source block.
JSON values may be at most 128 edges deep from the root (whose depth is zero).
Deeper values and decoder recursion failures are named input errors, not
uncaught exceptions. The bound also keeps later JSON serialization within the
standard Python recursion limit; ordinary nested metadata remains supported.

Malformed JSON, invalid UTF-8 and invalid finding fields produce a named input
error and status 2. All selected comparisons are calculated before summaries
or `compare.json` are written, so a malformed later report does not publish
partial comparisons or replace the previous output. Existing missing-report
handling and valid comparison differences retain their current behavior. A
present checker report is validated before returning missing-input results,
even if its interpreter output is absent; otherwise missing interpreter output
would bypass the refusal guarantee.

**Why.** The previous comparison selected only rows whose severity equaled
`error`. A malformed saved finding with severity `Error` or `fatal` was
silently discarded and could yield zero checker errors. Python also considers
`True`, `1` and `1.0` equal during line matching, which could falsely establish
agreement for malformed locations. Our synthetic CLI regressions cover these
cases, every consumed field, malformed JSON and output preservation after an
invalid final program. Further regressions cover duplicate severity keys,
non-finite metadata, escaped lone surrogates and Python-only line separators:
each could previously hide errors, publish invalid JSON or interrupt printing.
Valid supplementary Unicode characters, LF/CRLF and unterminated final source
lines remain supported. The input contract comes from our own Rust report and
severity types, not a control manual or commercial CAM output.

**Dropped.** Coercing unknown severities or locations, skipping malformed rows,
and letting dictionary/type exceptions escape: none provides a trustworthy
completed comparison. Validating every serialized field would unnecessarily
couple this consumer to fields it does not use. Atomic output replacement and
evidence freshness checks are separate concerns.

**Cost to change.** Producers of saved findings must preserve these fields and
their types. A future severity or source-location scheme needs a deliberate
consumer update and compatibility tests. The output JSON format is unchanged.
There is no new dependency, G-code acceptance rule or external-program
boundary change. LinuxCNC remains an external executable in its own container.

**Fold-in.** Carry the Python harness and its CLI regressions into CamCraft
integration-test tooling alongside `camcraft-postcheck`; no Rust dependency
is added. Draft CamCraft issue: "Validate saved checker findings before rs274
comparison; unknown severities and malformed locations must return an input
error without publishing a new comparison." Broader control coverage, external
interpreter/private-part comparisons and tool-table checks remain on
CamCraftLabs#663.
