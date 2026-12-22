---
issue: 768
summary: "Refuse lone Unicode surrogates in every recognized answer value before applying a translation file"
---

## CamCraftLabs#768 - Translation answer Unicode validation

**Decided.** The answer reader rejects lone Unicode surrogates in `id`,
`text`, and every `other_sense` entry. The error names the answer file,
row and field without printing the invalid value. Valid escaped surrogate
pairs still decode to ordinary Unicode characters and are accepted.

**Why.** JSON can encode lone surrogates that UTF-8 cannot represent.
Only `text` was checked. Invalid IDs and sense entries reached refusal
messages, where strict UTF-8 output can fail, after other rows have been
stored. Rejecting them in the reader makes these fields follow the existing
text validation boundary before that file's rows are applied.

**Dropped.** Replacing invalid characters would alter model responses and
hide malformed input. This change does not make multiple answer files or
languages transactional; earlier files can already have been processed.

**Cost to change.** Supporting such values would require a deliberate
encoding policy for diagnostics and memory, with corresponding tests.
