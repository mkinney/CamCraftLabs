---
issue: 768
summary: "Translation answers refuse unknown row fields rather than silently discard them"
---

## CamCraftLabs#768 - Refuse unknown translation answer fields

**Decided.** Answer rows accept only `id`, `text`, and optional `other_sense`.
An unknown field refuses that answer file before its rows are stored, with the
filename, row number and unknown names. Field order remains immaterial.

**Why.** A typo such as `other_senses` otherwise disappears silently, so a
translator's declaration is lost while the CLI reports acceptance. The same
problem affects unsupported metadata that a caller expects to be retained.

**Dropped.** Ignoring extra fields for forward compatibility preserves ambiguous
success. Adding arbitrary metadata to memory would change its separate format.

**Cost to change.** Producers with extra fields must remove or correct them.
Future fields need explicit validation and documented storage semantics. This
is per-file validation; applying several files or languages is not transactional.
