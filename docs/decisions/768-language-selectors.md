---
issue: 768
summary: "Validate translation CLI language folder selectors before source access"
---

## CamCraftLabs#768 - Language folder selectors

**Decided.** Parse every CLI `--lang` value as ASCII letter groups separated
by single hyphens, using the syntax already required by feedback. Reject
invalid arguments with status 2 before source access or output writes.
Preserve spelling, case and argument order.

**Why.** Languages select memory, job and output folders. Empty or malformed
selectors previously reached those operations, making folder selection
ambiguous. Validation of all arguments must precede processing the first
language, so a later invalid option cannot leave an earlier language's output.

**Dropped.** Silently stripping whitespace or normalizing case could select
different existing records. A glossary allowlist would prevent new languages.
Full BCP 47 parsing is unnecessary for the current alphabetic language tags.

**Cost to change.** Numeric subtags would require an explicit syntax extension
and corresponding tests, including feedback's existing validation. No memory
schema or dependency changes. Existing misplaced files need manual recovery.

**Fold-in.** Move the CLI parser and its tests with the docs translation tooling
into CamCraft when its documentation pipeline is adopted; no runtime crate or
new dependency is involved. A future CamCraft issue should link CamCraftLabs#768
and describe the language folder validation boundary.
