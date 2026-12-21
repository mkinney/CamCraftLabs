---
issue: 663
summary: "Warn when Haas M98 omits its P program selector"
---

## CamCraftLabs#663 - Haas M98 program selector presence

**Decided.** Bind the existing word-presence check to Haas M98 P with warning
severity. Word rules explicitly targeting a present call code run before the call
boundary discards modal state; generic word limits still exclude call arguments; calls remain reported as not followed and their effects stay unknown.
Expression blocks still exit before word checks. The library, CLI and browser share this binding. No new dependency.

**Why.** The stored page-checked Haas Mill Programming Workbook (2015) fact at
PDF p. 133 requires P in the M98 block to identify the called program. This is
our own description of the stored fact; no manual text or extraction is added.
The fact establishes no alarm, so the check warns.

**Dropped.** Reusing an earlier P, interpreting a subprogram, checking that its
file exists, or validating program numbers and repetition counts. Any numeric P
counts as present, including zero, negatives and fractions. Expression blocks
remain explicitly skipped. Presence does not establish safe execution.

**Cost to change.** Value or destination validation needs separately supported
facts and tests. Fold-in targets CamCraft test tooling through the existing
postcheck binding loader; no new dependencies. Draft CamCraft issue: integrate
Haas M98 same-block P presence with its cited regression tests. The maintainer
decides fold-in. External interpreter and private-part comparisons and broader
control-fact coverage remain on CamCraftLabs#663.
