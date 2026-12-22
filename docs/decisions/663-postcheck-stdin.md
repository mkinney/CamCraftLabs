---
issue: 663
summary: "Post checker CLI reads one UTF-8 standard input stream and supports literal option-like filenames"
---

## CamCraftLabs#663 - Standard input for the post checker CLI

**Decided.** The existing command-line example accepts one `-` program selector
for the complete UTF-8 standard input stream. Files and the stream share the
existing binding, limits, check function, report schema and exit contract.
Text reports identify the stream as `<stdin>`. Repeated stream selectors are a
usage error before any program is read. `--` ends option parsing; subsequent
arguments are filenames or the `-` stream selector. Unknown options before the
terminator are refused. A literal file named `-` is addressed as `./-`.

**Why.** Generated programs can be checked through a pipe without an intermediate
file. Explicit input selection avoids treating a misspelled option as a program
path, and makes option-like filenames usable. Standard input is read completely
before checking, exactly as a file is; read errors and invalid UTF-8 return 2.
No control fact or machine acceptance rule changes. Coverage and unevaluated
blocks still need to be read even when the checker reports no errors.

**Dropped.** Re-reading standard input for each `-` would produce an empty second
program and a misleading report. An implicit read with no program selector would
change the current usage error into a blocking read. Neither behavior is used.
No new stdin token is added to the library or browser report schema.

**Cost to change.** Scripts may depend on `-`, `--`, the unknown-option refusal
and exit status 2 for input errors. Tests exercise input selection and stream
read errors; the example's tests run in the normal Cargo test suite. The command
still reads whole programs into memory and may have printed earlier reports
before a later input fails.

**Fold-in.** Move the CLI input selection and its tests with the existing
`camcraft-postcheck` command-line example into CamCraft's test tooling. No new
dependency. Draft CamCraft issue: "Allow the post checker command-line tool to
read generated programs from standard input, retaining coverage, limits and exit
statuses." Link that issue back to CamCraftLabs#663. Broader control-fact coverage,
external-interpreter/private-part comparisons and tool-table checks remain there.
