---
issue: 663
summary: "Refuse non-UTF-8 program and interpreter evidence before comparing blocks"
---

## CamCraftLabs#663 - Preserve evidence identity during text decoding

**Decided.** Decode program text and external rs274 output as strict UTF-8,
preserving LF/CRLF boundaries. A decoding error returns status 2 with the input
kind and path, before printing summaries or writing `compare.json`. This applies
to interpreter messages as well as the block text. Valid Unicode, including a
literal U+FFFD, stays accepted. Missing-input behavior is unchanged.

**Why.** The previous replacement decoding turns different invalid byte sequences
into the same character. Synthetic source and interpreter blocks containing
different invalid bytes consequently report agreement. An undecodable input
cannot establish block identity and must not hide a checker-only finding.
The checker CLI also requires UTF-8 program text. Tests reproduce the old
false agreement and cover refusal after an earlier valid selected program,
with absent and existing output, unchanged inputs and valid Unicode/CRLF cases.

**Dropped.** Ignoring invalid bytes or replacing them loses evidence identity.
Guessing a legacy encoding adds an unsupported interpretation. Comparing raw
bytes would require a separate text/diagnostic representation and does not
match the checker CLI's accepted program input.

**Cost to change.** Supporting another encoding needs an explicit encoding
contract shared by program loading, checker execution and interpreter evidence,
with tests for block identity and output preservation. This change adds no
dependency or output schema field, and leaves successful differences non-blocking.

**Fold-in.** Move the standalone harness and these regressions into CamCraft's
test tooling with the rest of CamCraftLabs#663. Proposed CamCraft issue:
"Compare only losslessly decoded program and interpreter evidence; refuse
undecodable inputs without publishing a comparison." LinuxCNC remains an
external program in its own container; no GPL code is imported or linked.
